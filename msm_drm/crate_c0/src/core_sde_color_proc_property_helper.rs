// ===========================================================================
// LAYER 1: Module Core Logic — sde_color_proc_property_helper
// Source: qcom/opensource/display-drivers/msm/sde/sde_color_proc_property_helper.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 11
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_cp_crtc_attach_property(mut prop_attach: *mut sde_cp_prop_attach) {
    let mut sde_crtc: *mut sde_crtc = { {
}
((((((((*(prop_attach)).crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    drm_object_attach_property((((&raw mut (*((*(prop_attach)).crtc)).base)) as *mut drm_mode_object), (*(prop_attach)).prop, (*(prop_attach)).val);
    INIT_LIST_HEAD((((&raw mut (*((*(prop_attach)).prop_node)).cp_active_list)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*((*(prop_attach)).prop_node)).cp_dirty_list)) as *mut list_head));
    (*((*(prop_attach)).prop_node)).property_id = ((*((*(prop_attach)).prop)).base).id;
    (*((*(prop_attach)).prop_node)).prop_flags = (*((*(prop_attach)).prop)).flags;
    (*((*(prop_attach)).prop_node)).feature = (*(prop_attach)).feature;
    if (((*(prop_attach)).feature) < ((((49 as i32)) as u32))) {
        (*((*(prop_attach)).prop_node)).is_dspp_feature = ((1 as i32)) != 0;
    } else {
        (*((*(prop_attach)).prop_node)).is_dspp_feature = ((0 as i32)) != 0;
    }
    list_add((((&raw mut (*((*(prop_attach)).prop_node)).cp_feature_list)) as *mut list_head), (((&raw mut (*(sde_crtc)).cp_feature_list)) as *mut list_head));
}

// source line 36
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_cp_crtc_install_immutable_property(mut crtc: *mut drm_crtc, mut name: *mut u8, mut feature: u32) {
    let mut prop: *mut drm_property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_property);
    let mut prop_node: *mut sde_cp_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cp_node);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut prop_attach: sde_cp_prop_attach = core::mem::zeroed::<sde_cp_prop_attach>();
    let mut val: u64 = (0 as u64);
    if ((feature) >= ((((51 as i32)) as u32))) {
        __drm_err(((b"invalid feature %d max %d\n\0".as_ptr()) as *const u8), feature, (51 as i32));
        return;
    }
    prop_node = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((104u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((104u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_cp_node);
    if (!(!(prop_node).is_null())) {
        return;
    }
    r#priv = (((*((*(crtc)).dev)).dev_private) as *mut msm_drm_private);
    prop = (*((*(r#priv)).cp_property).wrapping_offset((feature) as isize));
    if (!(!(prop).is_null())) {
        prop = drm_property_create_range((*(crtc)).dev, (((4 as i32)) as u32), ((name) as *const u8), (0 as u64), (((1 as i32)) as u64));
        if (!(!(prop).is_null())) {
            __drm_err(((b"property create failed: %s\n\0".as_ptr()) as *const u8), name);
            kfree(((prop_node) as *const core::ffi::c_void));
            return;
        }
        (*((*(r#priv)).cp_property).wrapping_offset((feature) as isize)) = prop;
    }
    {
        (*((((&raw mut (prop_attach))) as *mut sde_cp_prop_attach))).crtc = crtc;
        (*((((&raw mut (prop_attach))) as *mut sde_cp_prop_attach))).prop = prop;
        (*((((&raw mut (prop_attach))) as *mut sde_cp_prop_attach))).prop_node = prop_node;
        (*((((&raw mut (prop_attach))) as *mut sde_cp_prop_attach))).feature = feature;
        (*((((&raw mut (prop_attach))) as *mut sde_cp_prop_attach))).val = val;
    }
    _sde_cp_crtc_attach_property((((&raw mut (prop_attach))) as *mut sde_cp_prop_attach));
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_cp_crtc_install_range_property(mut crtc: *mut drm_crtc, mut name: *mut u8, mut feature: u32, mut min: u64, mut max: u64, mut val: u64) {
    let mut prop: *mut drm_property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_property);
    let mut prop_node: *mut sde_cp_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cp_node);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut prop_attach: sde_cp_prop_attach = core::mem::zeroed::<sde_cp_prop_attach>();
    if ((feature) >= ((((51 as i32)) as u32))) {
        __drm_err(((b"invalid feature %d max %d\n\0".as_ptr()) as *const u8), feature, (51 as i32));
        return;
    }
    prop_node = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((104u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((104u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_cp_node);
    if (!(!(prop_node).is_null())) {
        return;
    }
    r#priv = (((*((*(crtc)).dev)).dev_private) as *mut msm_drm_private);
    prop = (*((*(r#priv)).cp_property).wrapping_offset((feature) as isize));
    if (!(!(prop).is_null())) {
        prop = drm_property_create_range((*(crtc)).dev, (0 as u32), ((name) as *const u8), min, max);
        if (!(!(prop).is_null())) {
            __drm_err(((b"property create failed: %s\n\0".as_ptr()) as *const u8), name);
            kfree(((prop_node) as *const core::ffi::c_void));
            return;
        }
        (*((*(r#priv)).cp_property).wrapping_offset((feature) as isize)) = prop;
    }
    {
        (*((((&raw mut (prop_attach))) as *mut sde_cp_prop_attach))).crtc = crtc;
        (*((((&raw mut (prop_attach))) as *mut sde_cp_prop_attach))).prop = prop;
        (*((((&raw mut (prop_attach))) as *mut sde_cp_prop_attach))).prop_node = prop_node;
        (*((((&raw mut (prop_attach))) as *mut sde_cp_prop_attach))).feature = feature;
        (*((((&raw mut (prop_attach))) as *mut sde_cp_prop_attach))).val = val;
    }
    _sde_cp_crtc_attach_property((((&raw mut (prop_attach))) as *mut sde_cp_prop_attach));
}

// source line 111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_cp_crtc_install_bitmask_property(mut crtc: *mut drm_crtc, mut name: *mut u8, mut feature: u32, mut immutable: bool, mut list: *const drm_prop_enum_list, mut enum_sz: u32, mut supported_bits: u64) {
    let mut prop: *mut drm_property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_property);
    let mut prop_node: *mut sde_cp_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cp_node);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut prop_attach: sde_cp_prop_attach = core::mem::zeroed::<sde_cp_prop_attach>();
    let mut flags: i32 = (if (((immutable) as i32)) != 0 { (4 as i32) } else { (0 as i32) });
    let mut val: u64 = (0 as u64);
    if ((feature) >= ((((51 as i32)) as u32))) {
        __drm_err(((b"invalid feature %d max %d\n\0".as_ptr()) as *const u8), feature, (51 as i32));
        return;
    }
    prop_node = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((104u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((104u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_cp_node);
    if (!(!(prop_node).is_null())) {
        return;
    }
    r#priv = (((*((*(crtc)).dev)).dev_private) as *mut msm_drm_private);
    prop = (*((*(r#priv)).cp_property).wrapping_offset((feature) as isize));
    if (!(!(prop).is_null())) {
        prop = drm_property_create_bitmask((*(crtc)).dev, ((flags) as u32), ((name) as *const u8), list, ((enum_sz) as i32), supported_bits);
        if (!(!(prop).is_null())) {
            __drm_err(((b"property create failed: %s\n\0".as_ptr()) as *const u8), name);
            kfree(((prop_node) as *const core::ffi::c_void));
            return;
        }
        (*((*(r#priv)).cp_property).wrapping_offset((feature) as isize)) = prop;
    }
    {
        (*((((&raw mut (prop_attach))) as *mut sde_cp_prop_attach))).crtc = crtc;
        (*((((&raw mut (prop_attach))) as *mut sde_cp_prop_attach))).prop = prop;
        (*((((&raw mut (prop_attach))) as *mut sde_cp_prop_attach))).prop_node = prop_node;
        (*((((&raw mut (prop_attach))) as *mut sde_cp_prop_attach))).feature = feature;
        (*((((&raw mut (prop_attach))) as *mut sde_cp_prop_attach))).val = val;
    }
    _sde_cp_crtc_attach_property((((&raw mut (prop_attach))) as *mut sde_cp_prop_attach));
}

// source line 151
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_cp_crtc_install_blob_property(mut crtc: *mut drm_crtc, mut name: *mut u8, mut feature: u32, mut blob_sz: u32) {
    let mut prop: *mut drm_property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_property);
    let mut prop_node: *mut sde_cp_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cp_node);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut val: u64 = (0 as u64);
    let mut prop_attach: sde_cp_prop_attach = core::mem::zeroed::<sde_cp_prop_attach>();
    if ((feature) >= ((((51 as i32)) as u32))) {
        __drm_err(((b"invalid feature %d max %d\n\0".as_ptr()) as *const u8), feature, (51 as i32));
        return;
    }
    prop_node = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((104u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((104u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_cp_node);
    if (!(!(prop_node).is_null())) {
        return;
    }
    r#priv = (((*((*(crtc)).dev)).dev_private) as *mut msm_drm_private);
    prop = (*((*(r#priv)).cp_property).wrapping_offset((feature) as isize));
    if (!(!(prop).is_null())) {
        prop = drm_property_create((*(crtc)).dev, (((16 as i32)) as u32), ((name) as *const u8), (0 as i32));
        if (!(!(prop).is_null())) {
            __drm_err(((b"property create failed: %s\n\0".as_ptr()) as *const u8), name);
            kfree(((prop_node) as *const core::ffi::c_void));
            return;
        }
        (*((*(r#priv)).cp_property).wrapping_offset((feature) as isize)) = prop;
    }
    {
        (*((((&raw mut (prop_attach))) as *mut sde_cp_prop_attach))).crtc = crtc;
        (*((((&raw mut (prop_attach))) as *mut sde_cp_prop_attach))).prop = prop;
        (*((((&raw mut (prop_attach))) as *mut sde_cp_prop_attach))).prop_node = prop_node;
        (*((((&raw mut (prop_attach))) as *mut sde_cp_prop_attach))).feature = feature;
        (*((((&raw mut (prop_attach))) as *mut sde_cp_prop_attach))).val = val;
    }
    (*(prop_node)).prop_blob_sz = blob_sz;
    _sde_cp_crtc_attach_property((((&raw mut (prop_attach))) as *mut sde_cp_prop_attach));
}

// source line 191
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_cp_crtc_install_enum_property(mut crtc: *mut drm_crtc, mut feature: u32, mut list: *const drm_prop_enum_list, mut enum_sz: u32, mut name: *mut u8) {
    let mut prop: *mut drm_property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_property);
    let mut prop_node: *mut sde_cp_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cp_node);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut val: u64 = (0 as u64);
    let mut prop_attach: sde_cp_prop_attach = core::mem::zeroed::<sde_cp_prop_attach>();
    if ((feature) >= ((((51 as i32)) as u32))) {
        __drm_err(((b"invalid feature %d max %d\n\0".as_ptr()) as *const u8), feature, (51 as i32));
        return;
    }
    prop_node = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((104u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((104u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_cp_node);
    if (!(!(prop_node).is_null())) {
        return;
    }
    r#priv = (((*((*(crtc)).dev)).dev_private) as *mut msm_drm_private);
    prop = (*((*(r#priv)).cp_property).wrapping_offset((feature) as isize));
    if (!(!(prop).is_null())) {
        prop = drm_property_create_enum((*(crtc)).dev, (0 as u32), ((name) as *const u8), list, ((enum_sz) as i32));
        if (!(!(prop).is_null())) {
            __drm_err(((b"property create failed: %s\n\0".as_ptr()) as *const u8), name);
            kfree(((prop_node) as *const core::ffi::c_void));
            return;
        }
        (*((*(r#priv)).cp_property).wrapping_offset((feature) as isize)) = prop;
    }
    {
        (*((((&raw mut (prop_attach))) as *mut sde_cp_prop_attach))).crtc = crtc;
        (*((((&raw mut (prop_attach))) as *mut sde_cp_prop_attach))).prop = prop;
        (*((((&raw mut (prop_attach))) as *mut sde_cp_prop_attach))).prop_node = prop_node;
        (*((((&raw mut (prop_attach))) as *mut sde_cp_prop_attach))).feature = feature;
        (*((((&raw mut (prop_attach))) as *mut sde_cp_prop_attach))).val = val;
    }
    _sde_cp_crtc_attach_property((((&raw mut (prop_attach))) as *mut sde_cp_prop_attach));
}

// source line 231
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_cp_create_local_blob(mut crtc: *mut drm_crtc, mut feature: u32, mut len: i32) -> i32 {
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    let mut found: bool = ((0 as i32)) != 0;
    let mut prop_node: *mut sde_cp_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cp_node);
    let mut blob_ptr: *mut drm_property_blob = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_property_blob);
    let mut sde_crtc: *mut sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    {
        prop_node = { {
}
((((((((*((((&raw mut (*(sde_crtc)).cp_feature_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cp_node) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_cp_node = { {
}
(((((((((*(prop_node)).cp_feature_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cp_node) }; prop_node = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(prop_node)).cp_feature_list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(sde_crtc)).cp_feature_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(prop_node)).feature) == (feature)) {
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (((!(found))) || ((!(((((*(prop_node)).prop_flags) & ((((2 as i32)) as u32)))) != 0)))) {
        __drm_err(((b"local blob create failed prop found %d flags %d\n\0".as_ptr()) as *const u8), ((found) as i32), (*(prop_node)).prop_flags);
        return ret;
    }
    blob_ptr = drm_property_create_blob((*(crtc)).dev, ((len) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void));
    ret = (((if (((IS_ERR_OR_NULL(((blob_ptr) as *const core::ffi::c_void))) as i32)) != 0 { __kforge_ptr_err(((blob_ptr) as *const core::ffi::c_void)) } else { (0 as i64) })) as i32);
    if (!((ret) != 0)) {
        (*(prop_node)).blob_ptr = ((blob_ptr) as *mut core::ffi::c_void);
    }
    return ret;
}

