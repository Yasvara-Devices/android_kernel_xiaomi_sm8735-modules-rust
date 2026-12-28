// ===========================================================================
// LAYER 1: Module Core Logic — sde_kms_utils
// Source: qcom/opensource/display-drivers/msm/sde/sde_kms_utils.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 11
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_kms_info_reset(mut info: *mut sde_kms_info) {
    if !(info).is_null() {
        (*(info)).len = (0 as u32);
        (*(info)).staged_len = (0 as u32);
    }
}

// source line 19
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_kms_info_add_keyint(mut info: *mut sde_kms_info, mut key: *const u8, mut value: i64) {
    let mut len: u32 = 0 as u32;
    if ((!(info).is_null()) && (!(key).is_null())) {
        len = ((snprintf(((((&raw mut (*(info)).data)) as *mut u8)).wrapping_offset(((*(info)).len) as isize), (((((((16384 as i32)) as u32)).wrapping_sub((*(info)).len))) as u64), ((b"%s=%lld\n\0".as_ptr()) as *const u8), key, value)) as u32);
        if (((((*(info)).len).wrapping_add(len))) < ((((16384 as i32)) as u32))) {
            { let __lp = ((&raw mut (*(info)).len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(len); *__lp = __nv; __nv };
        }
    }
}

// source line 38
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_kms_info_add_keystr(mut info: *mut sde_kms_info, mut key: *const u8, mut value: *const u8) {
    let mut len: u32 = 0 as u32;
    if ((((!(info).is_null()) && (!(key).is_null()))) && (!(value).is_null())) {
        len = ((snprintf(((((&raw mut (*(info)).data)) as *mut u8)).wrapping_offset(((*(info)).len) as isize), (((((((16384 as i32)) as u32)).wrapping_sub((*(info)).len))) as u64), ((b"%s=%s\n\0".as_ptr()) as *const u8), key, value)) as u32);
        if (((((*(info)).len).wrapping_add(len))) < ((((16384 as i32)) as u32))) {
            { let __lp = ((&raw mut (*(info)).len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(len); *__lp = __nv; __nv };
        }
    }
}

// source line 57
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_kms_info_start(mut info: *mut sde_kms_info, mut key: *const u8) {
    let mut len: u32 = 0 as u32;
    if ((!(info).is_null()) && (!(key).is_null())) {
        len = ((snprintf(((((&raw mut (*(info)).data)) as *mut u8)).wrapping_offset(((*(info)).len) as isize), (((((((16384 as i32)) as u32)).wrapping_sub((*(info)).len))) as u64), ((b"%s=\0".as_ptr()) as *const u8), key)) as u32);
        (*(info)).start = ((1 as i32)) != 0;
        if (((((*(info)).len).wrapping_add(len))) < ((((16384 as i32)) as u32))) {
            (*(info)).staged_len = (((*(info)).len).wrapping_add(len));
        }
    }
}

// source line 76
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_kms_info_append(mut info: *mut sde_kms_info, mut str: *const u8) {
    let mut len: u32 = 0 as u32;
    if !(info).is_null() {
        len = ((snprintf(((((&raw mut (*(info)).data)) as *mut u8)).wrapping_offset(((*(info)).staged_len) as isize), (((((((16384 as i32)) as u32)).wrapping_sub((*(info)).staged_len))) as u64), ((b"%s\0".as_ptr()) as *const u8), str)) as u32);
        if (((((*(info)).staged_len).wrapping_add(len))) < ((((16384 as i32)) as u32))) {
            { let __lp = ((&raw mut (*(info)).staged_len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(len); *__lp = __nv; __nv };
            (*(info)).start = ((0 as i32)) != 0;
        }
    }
}

// source line 95
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_kms_info_add_list(mut info: *mut sde_kms_info, mut key: *const u8, mut value: *mut u32, mut size: u64) {
    let mut i: u32 = 0 as u32;
    let mut len: u32 = 0 as u32;
    if (((((((!(!(info).is_null()))) || ((!(!(key).is_null()))))) || ((!(!(value).is_null()))))) || ((!((size) != 0)))) {
        return;
    }
    sde_kms_info_start(info, key);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < (size))) { break '__kf_loop_1; }
            len = ((scnprintf(((((&raw mut (*(info)).data)) as *mut u8)).wrapping_offset(((*(info)).staged_len) as isize), (((((((16384 as i32)) as u32)).wrapping_sub((*(info)).len))) as u64), ((b"%d \0".as_ptr()) as *const u8), (*(value).wrapping_offset((i) as isize)))) as u32);
            if (((((*(info)).staged_len).wrapping_add(len))) < ((((16384 as i32)) as u32))) {
                { let __lp = ((&raw mut (*(info)).staged_len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(len); *__lp = __nv; __nv };
                (*(info)).start = ((0 as i32)) != 0;
            }
        }
    }
    sde_kms_info_stop(info);
}

// source line 117
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_kms_info_append_format(mut info: *mut sde_kms_info, mut pixel_format: u32, mut modifier: u64) {
    let mut len: u32 = 0 as u32;
    if (!(!(info).is_null())) {
        return;
    }
    if (modifier) != 0 {
        len = ((snprintf(((((&raw mut (*(info)).data)) as *mut u8)).wrapping_offset(((*(info)).staged_len) as isize), (((((((16384 as i32)) as u32)).wrapping_sub((*(info)).staged_len))) as u64), (((if ((((*(info)).start) as i32)) != 0 { ((b"%c%c%c%c/%llX/%llX\0".as_ptr()) as *mut u8) } else { ((b" %c%c%c%c/%llX/%llX\0".as_ptr()) as *mut u8) })) as *const u8), ((pixel_format) & ((((255 as i32)) as u32))), ((((pixel_format) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32))), ((((pixel_format) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32))), ((((pixel_format) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32))), ((((modifier) >> (((56 as i32)) as u32))) & ((((255 as i32)) as u64))), ((modifier) & ((72057594037927935 as u64))))) as u32);
    } else {
        len = ((snprintf(((((&raw mut (*(info)).data)) as *mut u8)).wrapping_offset(((*(info)).staged_len) as isize), (((((((16384 as i32)) as u32)).wrapping_sub((*(info)).staged_len))) as u64), (((if ((((*(info)).start) as i32)) != 0 { ((b"%c%c%c%c\0".as_ptr()) as *mut u8) } else { ((b" %c%c%c%c\0".as_ptr()) as *mut u8) })) as *const u8), ((pixel_format) & ((((255 as i32)) as u32))), ((((pixel_format) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32))), ((((pixel_format) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32))), ((((pixel_format) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32))))) as u32);
    }
    if (((((*(info)).staged_len).wrapping_add(len))) < ((((16384 as i32)) as u32))) {
        { let __lp = ((&raw mut (*(info)).staged_len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(len); *__lp = __nv; __nv };
        (*(info)).start = ((0 as i32)) != 0;
    }
}

// source line 155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_kms_info_stop(mut info: *mut sde_kms_info) {
    let mut len: u32 = 0 as u32;
    if !(info).is_null() {
        len = ((snprintf(((((&raw mut (*(info)).data)) as *mut u8)).wrapping_offset(((*(info)).staged_len) as isize), (((((((16384 as i32)) as u32)).wrapping_sub((*(info)).staged_len))) as u64), ((b"\n\0".as_ptr()) as *const u8))) as u32);
        if (((((*(info)).staged_len).wrapping_add(len))) < ((((16384 as i32)) as u32))) {
            (*(info)).len = (((*(info)).staged_len).wrapping_add(len));
        }
    }
}

// source line 171
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_kms_info_append_dnsc_blur_filter_info(mut info: *mut sde_kms_info, mut filter_info: *mut sde_dnsc_blur_filter_info) {
    let mut i: i32 = 0 as i32;
    let mut len: u32 = 0 as u32;
    let mut cur_len: u32 = 0 as u32;
    if (!(!(info).is_null())) {
        return;
    }
    len = ((snprintf(((((&raw mut (*(info)).data)) as *mut u8)).wrapping_offset(((*(info)).staged_len) as isize), (((((((16384 as i32)) as u32)).wrapping_sub((*(info)).staged_len))) as u64), (((if ((((*(info)).start) as i32)) != 0 { ((b"%c/%c/%c/%c/%c/%c/%c/%c/%c/\0".as_ptr()) as *mut u8) } else { ((b" %c/%c/%c/%c/%c/%c/%c/%c/%c/\0".as_ptr()) as *mut u8) })) as *const u8), (((*(filter_info)).filter) & ((((255 as i32)) as u32))), (((*(filter_info)).src_min) & ((((255 as i32)) as u32))), (((*(filter_info)).src_max) & ((((255 as i32)) as u32))), (((*(filter_info)).dst_min) & ((((255 as i32)) as u32))), (((*(filter_info)).dst_max) & ((((255 as i32)) as u32))), (((*(filter_info)).min_ratio) & ((((255 as i32)) as u32))), (((*(filter_info)).max_ratio) & ((((255 as i32)) as u32))), (((((*(filter_info)).fraction_support) as i32)) & ((255 as i32))), (((*(filter_info)).ratio_count) & ((((255 as i32)) as u32))))) as u32);
    cur_len = len;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(filter_info)).ratio_count))) { break '__kf_loop_1; }
            len = ((snprintf(((((&raw mut (*(info)).data)) as *mut u8)).wrapping_offset(((((*(info)).staged_len).wrapping_add(cur_len))) as isize), (((((((16384 as i32)) as u32)).wrapping_sub((((*(info)).staged_len).wrapping_add(cur_len))))) as u64), (((if ((((i) as u32)) == ((((*(filter_info)).ratio_count).wrapping_sub((((1 as i32)) as u32))))) { ((b"%c\0".as_ptr()) as *mut u8) } else { ((b"%c,\0".as_ptr()) as *mut u8) })) as *const u8), (*((((&raw mut (*(filter_info)).ratio)) as *mut u32)).wrapping_offset((i) as isize)))) as u32);
            { let __old = cur_len; let __nv = __old.wrapping_add(len); cur_len = __nv; __nv };
        }
    }
    if (((((*(info)).staged_len).wrapping_add(cur_len))) < ((((16384 as i32)) as u32))) {
        { let __lp = ((&raw mut (*(info)).staged_len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(cur_len); *__lp = __nv; __nv };
        (*(info)).start = ((0 as i32)) != 0;
    }
}

// source line 205
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_kms_rect_intersect(mut r1: *const sde_rect, mut r2: *const sde_rect, mut result: *mut sde_rect) {
    let mut l: i32 = 0 as i32;
    let mut t: i32 = 0 as i32;
    let mut r: i32 = 0 as i32;
    let mut b: i32 = 0 as i32;
    if (((((!(!(r1).is_null()))) || ((!(!(r2).is_null()))))) || ((!(!(result).is_null())))) {
        return;
    }
    l = { let mut __UNIQUE_ID_x__719: u16 = (*(r1)).x;
let mut __UNIQUE_ID_y__720: u16 = (*(r2)).x;
{
    {
    }
}
(if ((((__UNIQUE_ID_x__719) as i32)) > (((__UNIQUE_ID_y__720) as i32))) { ((__UNIQUE_ID_x__719) as i32) } else { ((__UNIQUE_ID_y__720) as i32) }) };
    t = { let mut __UNIQUE_ID_x__722: u16 = (*(r1)).y;
let mut __UNIQUE_ID_y__723: u16 = (*(r2)).y;
{
    {
    }
}
(if ((((__UNIQUE_ID_x__722) as i32)) > (((__UNIQUE_ID_y__723) as i32))) { ((__UNIQUE_ID_x__722) as i32) } else { ((__UNIQUE_ID_y__723) as i32) }) };
    r = { let mut __UNIQUE_ID_x__725: i32 = (((((*(r1)).x) as i32)).wrapping_add((((*(r1)).w) as i32)));
let mut __UNIQUE_ID_y__726: i32 = (((((*(r2)).x) as i32)).wrapping_add((((*(r2)).w) as i32)));
{
    {
    }
}
(if ((__UNIQUE_ID_x__725) < (__UNIQUE_ID_y__726)) { __UNIQUE_ID_x__725 } else { __UNIQUE_ID_y__726 }) };
    b = { let mut __UNIQUE_ID_x__728: i32 = (((((*(r1)).y) as i32)).wrapping_add((((*(r1)).h) as i32)));
let mut __UNIQUE_ID_y__729: i32 = (((((*(r2)).y) as i32)).wrapping_add((((*(r2)).h) as i32)));
{
    {
    }
}
(if ((__UNIQUE_ID_x__728) < (__UNIQUE_ID_y__729)) { __UNIQUE_ID_x__728 } else { __UNIQUE_ID_y__729 }) };
    if ((((r) <= (l))) || (((b) <= (t)))) {
        memset(((result) as *mut core::ffi::c_void), (0 as i32), (8u64));
    } else {
        (*(result)).x = ((l) as u16);
        (*(result)).y = ((t) as u16);
        (*(result)).w = ((((r).wrapping_sub(l))) as u16);
        (*(result)).h = ((((b).wrapping_sub(t))) as u16);
    }
}

// source line 229
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_kms_rect_merge_rectangles(mut rois: *const msm_roi_list, mut result: *mut sde_rect) {
    let mut clip: drm_clip_rect = core::mem::zeroed::<drm_clip_rect>();
    let mut roi_rect: *const drm_clip_rect = (core::ptr::null_mut::<core::ffi::c_void>() as *const drm_clip_rect);
    let mut i: i32 = 0 as i32;
    if (((!(!(rois).is_null()))) || ((!(!(result).is_null())))) {
        return;
    }
    memset(((result) as *mut core::ffi::c_void), (0 as i32), (8u64));
    (clip).x1 = (((!((0 as i32)))) as u16);
    (clip).y1 = (((!((0 as i32)))) as u16);
    (clip).x2 = (0 as u16);
    (clip).y2 = (0 as u16);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(rois)).num_rects))) { break '__kf_loop_1; }
            roi_rect = (((((((&raw const (*(rois)).roi)) as *const drm_clip_rect)).wrapping_offset((i) as isize))) as *const drm_clip_rect);
            (clip).x1 = (({ let mut __UNIQUE_ID_x__731: u16 = (clip).x1;
let mut __UNIQUE_ID_y__732: u16 = (*(roi_rect)).x1;
{
    {
    }
}
(if ((((__UNIQUE_ID_x__731) as i32)) < (((__UNIQUE_ID_y__732) as i32))) { ((__UNIQUE_ID_x__731) as i32) } else { ((__UNIQUE_ID_y__732) as i32) }) }) as u16);
            (clip).y1 = (({ let mut __UNIQUE_ID_x__734: u16 = (clip).y1;
let mut __UNIQUE_ID_y__735: u16 = (*(roi_rect)).y1;
{
    {
    }
}
(if ((((__UNIQUE_ID_x__734) as i32)) < (((__UNIQUE_ID_y__735) as i32))) { ((__UNIQUE_ID_x__734) as i32) } else { ((__UNIQUE_ID_y__735) as i32) }) }) as u16);
            (clip).x2 = (({ let mut __UNIQUE_ID_x__737: u16 = (clip).x2;
let mut __UNIQUE_ID_y__738: u16 = (*(roi_rect)).x2;
{
    {
    }
}
(if ((((__UNIQUE_ID_x__737) as i32)) > (((__UNIQUE_ID_y__738) as i32))) { ((__UNIQUE_ID_x__737) as i32) } else { ((__UNIQUE_ID_y__738) as i32) }) }) as u16);
            (clip).y2 = (({ let mut __UNIQUE_ID_x__740: u16 = (clip).y2;
let mut __UNIQUE_ID_y__741: u16 = (*(roi_rect)).y2;
{
    {
    }
}
(if ((((__UNIQUE_ID_x__740) as i32)) > (((__UNIQUE_ID_y__741) as i32))) { ((__UNIQUE_ID_x__740) as i32) } else { ((__UNIQUE_ID_y__741) as i32) }) }) as u16);
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"roi%d (%d,%d),(%d,%d) -> crtc (%d,%d),(%d,%d)\n\0".as_ptr()) as *const u8), i, (((*(roi_rect)).x1) as i32), (((*(roi_rect)).y1) as i32), (((*(roi_rect)).x2) as i32), (((*(roi_rect)).y2) as i32), (((clip).x1) as i32), (((clip).y1) as i32), (((clip).x2) as i32), (((clip).y2) as i32));
                } else {
                    (0 as i32);
                }
            }
        }
    }
    if ((((((clip).x2) as i32)) != 0) && (((((clip).y2) as i32)) != 0)) {
        (*(result)).x = (clip).x1;
        (*(result)).y = (clip).y1;
        (*(result)).w = (((((((clip).x2) as i32)).wrapping_sub((((clip).x1) as i32)))) as u16);
        (*(result)).h = (((((((clip).y2) as i32)).wrapping_sub((((clip).y1) as i32)))) as u16);
    }
}

