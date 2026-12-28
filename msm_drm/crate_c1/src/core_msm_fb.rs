// ===========================================================================
// LAYER 1: Module Core Logic — msm_fb
// Source: qcom/opensource/display-drivers/msm/msm_fb.c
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
    pub static msm_framebuffer_funcs: drm_framebuffer_funcs = unsafe { { let mut __init: drm_framebuffer_funcs = core::mem::zeroed();
__init.create_handle = Some(drm_gem_fb_create_handle);
__init.destroy = Some(drm_gem_fb_destroy);
__init.dirty = Some(drm_atomic_helper_dirtyfb);
__init } };
}
use __globals::msm_framebuffer_funcs;

// source line 50
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_framebuffer_prepare(mut fb: *mut drm_framebuffer, mut aspace: *mut msm_gem_address_space) -> i32 {
    let mut msm_fb: *mut msm_framebuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_framebuffer);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut n: i32 = 0 as i32;
    let mut iova: u64 = 0 as u64;
    if (!(!(fb).is_null())) {
        __drm_err(((b"from:%pS null fb\n\0".as_ptr()) as *const u8), core::ptr::null_mut::<core::ffi::c_void>());
        return ((22 as i32)).wrapping_neg();
    }
    msm_fb = { {
}
(((((((fb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_framebuffer) };
    n = (((*((*(fb)).format)).num_planes) as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (n))) { break '__kf_loop_1; }
            ret = msm_gem_get_iova((*((((&raw mut (*(fb)).obj)) as *mut *mut drm_gem_object)).wrapping_offset((i) as isize)), aspace, (((&raw mut (iova))) as *mut u64));
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"FB[%u]: iova[%d]: %08llx (%d)\n\0".as_ptr()) as *const u8), ((*(fb)).base).id, i, iova, ret);
            if (ret) != 0 {
                return ret;
            }
        }
    }
    return (0 as i32);
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_framebuffer_cleanup(mut fb: *mut drm_framebuffer, mut aspace: *mut msm_gem_address_space) {
    let mut msm_fb: *mut msm_framebuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_framebuffer);
    let mut i: i32 = 0 as i32;
    let mut n: i32 = 0 as i32;
    if ((fb) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer))) {
        __drm_err(((b"from:%pS null fb\n\0".as_ptr()) as *const u8), core::ptr::null_mut::<core::ffi::c_void>());
        return;
    }
    msm_fb = { {
}
(((((((fb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_framebuffer) };
    n = (((*((*(fb)).format)).num_planes) as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (n))) { break '__kf_loop_1; }
            msm_gem_put_iova((*((((&raw mut (*(fb)).obj)) as *mut *mut drm_gem_object)).wrapping_offset((i) as isize)), aspace);
        }
    }
}

// source line 92
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_framebuffer_iova(mut fb: *mut drm_framebuffer, mut aspace: *mut msm_gem_address_space, mut plane: i32) -> u32 {
    if (!(!(fb).is_null())) {
        __drm_err(((b"from:%pS null fb\n\0".as_ptr()) as *const u8), core::ptr::null_mut::<core::ffi::c_void>());
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    if (!(!((*((((&raw mut (*(fb)).obj)) as *mut *mut drm_gem_object)).wrapping_offset((plane) as isize))).is_null())) {
        return (0 as u32);
    }
    return ((((msm_gem_iova((*((((&raw mut (*(fb)).obj)) as *mut *mut drm_gem_object)).wrapping_offset((plane) as isize)), aspace)).wrapping_add((((*((((&raw mut (*(fb)).offsets)) as *mut u32)).wrapping_offset((plane) as isize))) as u64)))) as u32);
}

// source line 107
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_framebuffer_phys(mut fb: *mut drm_framebuffer, mut plane: i32) -> u32 {
    let mut msm_fb: *mut msm_framebuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_framebuffer);
    let mut phys_addr: u64 = 0 as u64;
    if (!(!(fb).is_null())) {
        __drm_err(((b"from:%pS null fb\n\0".as_ptr()) as *const u8), core::ptr::null_mut::<core::ffi::c_void>());
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    msm_fb = { {
}
(((((((fb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_framebuffer) };
    if (!(!((*((((&raw mut ((*(msm_fb)).base).obj)) as *mut *mut drm_gem_object)).wrapping_offset((plane) as isize))).is_null())) {
        return (0 as u32);
    }
    phys_addr = msm_gem_get_dma_addr((*((((&raw mut ((*(msm_fb)).base).obj)) as *mut *mut drm_gem_object)).wrapping_offset((plane) as isize)));
    if (!((phys_addr) != 0)) {
        return (0 as u32);
    }
    return ((((phys_addr).wrapping_add((((*((((&raw mut (*(fb)).offsets)) as *mut u32)).wrapping_offset((plane) as isize))) as u64)))) as u32);
}

// source line 130
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_framebuffer_bo(mut fb: *mut drm_framebuffer, mut plane: i32) -> *mut drm_gem_object {
    if (!(!(fb).is_null())) {
        __drm_err(((b"from:%pS null fb\n\0".as_ptr()) as *const u8), core::ptr::null_mut::<core::ffi::c_void>());
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut drm_gem_object);
    }
    return drm_gem_fb_get_obj(fb, ((plane) as u32));
}

// source line 140
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_framebuffer_format(mut fb: *mut drm_framebuffer) -> *const msm_format {
    return (if !(fb).is_null() { (*({ {
}
(((((((fb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_framebuffer) })).format } else { (core::ptr::null_mut::<core::ffi::c_void>() as *const msm_format) });
}

// source line 145
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_framebuffer_create(mut dev: *mut drm_device, mut file: *mut drm_file, mut info: *const drm_format_info, mut mode_cmd: *const drm_mode_fb_cmd2) -> *mut drm_framebuffer {
    let mut bos: [*mut drm_gem_object; 4] = core::mem::zeroed::<[*mut drm_gem_object; 4]>();
    let mut fb: *mut drm_framebuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut n: i32 = 0 as i32;
    '__lbl_out_unref: {
        bos = { let mut __init: [*mut drm_gem_object; 4] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_gem_object);
__init };
        n = (((*(info)).num_planes) as i32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (n))) { break '__kf_loop_1; }
                (*((((&raw mut (bos))) as *mut *mut drm_gem_object)).wrapping_offset((i) as isize)) = drm_gem_object_lookup(file, (*((((&raw const (*(mode_cmd)).handles)) as *const u32)).wrapping_offset((i) as isize)));
                if (!(!((*((((&raw mut (bos))) as *mut *mut drm_gem_object)).wrapping_offset((i) as isize))).is_null())) {
                    ret = ((6 as i32)).wrapping_neg();
                    break '__lbl_out_unref;
                }
            }
        }
        fb = msm_framebuffer_init(dev, mode_cmd, (((&raw mut (bos))) as *mut *mut drm_gem_object));
        if __kforge_is_err(((fb) as *const core::ffi::c_void)) {
            ret = ((__kforge_ptr_err(((fb) as *const core::ffi::c_void))) as i32);
            break '__lbl_out_unref;
        }
        return fb;
    } // label: out_unref
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (n))) { break '__kf_loop_2; }
            drm_gem_object_put((*((((&raw mut (bos))) as *mut *mut drm_gem_object)).wrapping_offset((i) as isize)));
        }
    }
    return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut drm_framebuffer);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer)
}

// source line 175
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_framebuffer_init(mut dev: *mut drm_device, mut mode_cmd: *const drm_mode_fb_cmd2, mut bos: *mut *mut drm_gem_object) -> *mut drm_framebuffer {
    let mut info: *const drm_format_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const drm_format_info);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut kms: *mut msm_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_kms);
    let mut msm_fb: *mut msm_framebuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_framebuffer);
    let mut fb: *mut drm_framebuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer);
    let mut format: *const msm_format = (core::ptr::null_mut::<core::ffi::c_void>() as *const msm_format);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut num_planes: i32 = 0 as i32;
    let mut is_modified: bool = false;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut info__1: *const drm_format_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const drm_format_info);
    let mut width: u32 = 0 as u32;
    let mut height: u32 = 0 as u32;
    let mut min_size: u32 = 0 as u32;
    '__lbl_fail: {
        info = drm_get_format_info(dev, (*(mode_cmd)).pixel_format, (*((((&raw const (*(mode_cmd)).modifier)) as *const u64)).wrapping_offset(((0 as i32)) as isize)));
        r#priv = (((*(dev)).dev_private) as *mut msm_drm_private);
        kms = (*(r#priv)).kms;
        msm_fb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_framebuffer);
        is_modified = ((0 as i32)) != 0;
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"create framebuffer: dev=%pK, mode_cmd=%pK (%dx%d@%4.4s)\n\0".as_ptr()) as *const u8), dev, mode_cmd, (*(mode_cmd)).width, (*(mode_cmd)).height, (((((&raw const (*(mode_cmd)).pixel_format)) as *const u32)) as *mut u8));
        num_planes = (((*(info)).num_planes) as i32);
        format = (((*((*(kms)).funcs)).get_format).unwrap_unchecked())(kms, (*(mode_cmd)).pixel_format, (*((((&raw const (*(mode_cmd)).modifier)) as *const u64)).wrapping_offset(((0 as i32)) as isize)));
        if (!(!(format).is_null())) {
            { {
}
_dev_err((((*(dev)).dev) as *const device), ((b"[%s:%d] unsupported pixel format: %4.4s\n\0".as_ptr()) as *const u8), ((b"msm_framebuffer_init\0".as_ptr()) as *const u8), (200 as i32), (((((&raw const (*(mode_cmd)).pixel_format)) as *const u32)) as *mut u8));
 };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        msm_fb = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((216u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((216u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut msm_framebuffer);
        if (!(!(msm_fb).is_null())) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        fb = (((&raw mut (*(msm_fb)).base)) as *mut drm_framebuffer);
        (*(msm_fb)).format = format;
        if ((((*(mode_cmd)).flags) & ((((2 as i32)) as u32)))) != 0 {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u64)) < ((4 as u64)))) { break '__kf_loop_1; }
                    if ((*((((&raw const (*(mode_cmd)).modifier)) as *const u64)).wrapping_offset((i) as isize))) != 0 {
                        is_modified = ((1 as i32)) != 0;
                        break '__kf_loop_1;
                    }
                }
            }
        }
        if ((((num_planes) as u64)) > ((4 as u64))) {
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        if is_modified {
            if (!(((*((*(kms)).funcs)).check_modified_format).is_some())) {
                { {
}
_dev_err((((*(dev)).dev) as *const device), ((b"[%s:%d] can't check modified fb format\n\0".as_ptr()) as *const u8), ((b"msm_framebuffer_init\0".as_ptr()) as *const u8), (231 as i32));
 };
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_fail;
            } else {
                ret = (((*((*(kms)).funcs)).check_modified_format).unwrap_unchecked())(((kms) as *const msm_kms), (*(msm_fb)).format, mode_cmd, bos);
                if (ret) != 0 {
                    break '__lbl_fail;
                }
            }
        } else {
            info__1 = drm_format_info((*(mode_cmd)).pixel_format);
            if (((!(!(info__1).is_null()))) || (((((num_planes) as u64)) > ((4 as u64))))) {
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (num_planes))) { break '__kf_loop_2; }
                    width = { let __a: u32 = (*(mode_cmd)).width; let __b: u32 = (((if (i) != 0 { (((*(info__1)).hsub) as i32) } else { (1 as i32) })) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                    height = { let __a: u32 = (*(mode_cmd)).height; let __b: u32 = (((if (i) != 0 { (((*(info__1)).vsub) as i32) } else { (1 as i32) })) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                    min_size = ((((((((height).wrapping_sub((((1 as i32)) as u32)))).wrapping_mul((*((((&raw const (*(mode_cmd)).pitches)) as *const u32)).wrapping_offset((i) as isize))))).wrapping_add(((width).wrapping_mul((((*((((&raw const (*(info__1)).cpp)) as *const u8)).wrapping_offset((i) as isize))) as u32)))))).wrapping_add((*((((&raw const (*(mode_cmd)).offsets)) as *const u32)).wrapping_offset((i) as isize))));
                    if (((!(!((*(bos).wrapping_offset((i) as isize))).is_null()))) || ((((*((*(bos).wrapping_offset((i) as isize)))).size) < (((min_size) as u64))))) {
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_fail;
                    }
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_planes))) { break '__kf_loop_3; }
                (*((((&raw mut ((*(msm_fb)).base).obj)) as *mut *mut drm_gem_object)).wrapping_offset((i) as isize)) = (*(bos).wrapping_offset((i) as isize));
            }
        }
        drm_helper_mode_fill_fb_struct(dev, fb, info, mode_cmd);
        ret = drm_framebuffer_init(dev, fb, (((&raw const (msm_framebuffer_funcs))) as *const drm_framebuffer_funcs));
        if (ret) != 0 {
            { {
}
_dev_err((((*(dev)).dev) as *const device), ((b"[%s:%d] framebuffer init failed: %d\n\0".as_ptr()) as *const u8), ((b"msm_framebuffer_init\0".as_ptr()) as *const u8), (274 as i32), ret);
 };
            break '__lbl_fail;
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"create: FB ID: %d (%pK)\n\0".as_ptr()) as *const u8), ((*(fb)).base).id, fb);
        return fb;
    } // label: fail
    kfree(((msm_fb) as *const core::ffi::c_void));
    return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut drm_framebuffer);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer)
}

// source line 288
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_framebuffer_set_cache_hint(mut fb: *mut drm_framebuffer, mut flags: u32, mut rd_type: u32, mut wr_type: u32) -> i32 {
    let mut msm_fb: *mut msm_framebuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_framebuffer);
    if (!(!(fb).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    msm_fb = { {
}
(((((((fb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_framebuffer) };
    (*(msm_fb)).cache_flags = flags;
    (*(msm_fb)).cache_rd_type = rd_type;
    (*(msm_fb)).cache_wr_type = wr_type;
    return (0 as i32);
}

// source line 304
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_framebuffer_get_cache_hint(mut fb: *mut drm_framebuffer, mut flags: *mut u32, mut rd_type: *mut u32, mut wr_type: *mut u32) -> i32 {
    let mut msm_fb: *mut msm_framebuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_framebuffer);
    if (!(!(fb).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    msm_fb = { {
}
(((((((fb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_framebuffer) };
    (*(flags)) = (*(msm_fb)).cache_flags;
    (*(rd_type)) = (*(msm_fb)).cache_rd_type;
    (*(wr_type)) = (*(msm_fb)).cache_wr_type;
    return (0 as i32);
}

