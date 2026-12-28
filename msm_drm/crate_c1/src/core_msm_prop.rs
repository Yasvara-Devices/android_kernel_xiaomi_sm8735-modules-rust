// ===========================================================================
// LAYER 1: Module Core Logic — msm_prop
// Source: qcom/opensource/display-drivers/msm/msm_prop.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 9
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_property_init(mut info: *mut msm_property_info, mut base: *mut drm_mode_object, mut dev: *mut drm_device, mut property_array: *mut *mut drm_property, mut property_data: *mut msm_property_data, mut property_count: u32, mut blob_count: u32, mut state_size: u32) {
    if (((((((!(!(base).is_null()))) || ((!(!(dev).is_null()))))) || ((!(!(property_array).is_null()))))) || ((!(!(property_data).is_null())))) {
        property_count = (0 as u32);
        blob_count = (0 as u32);
        __drm_err(((b"invalid arguments, forcing zero properties\n\0".as_ptr()) as *const u8));
        return;
    }
    if ((blob_count) > (property_count)) {
        blob_count = property_count;
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"Capping number of blob properties to %d\n\0".as_ptr()) as *const u8), blob_count);
    }
    if (!(!(info).is_null())) {
        __drm_err(((b"info pointer is NULL\n\0".as_ptr()) as *const u8));
    } else {
        (*(info)).base = base;
        (*(info)).dev = dev;
        (*(info)).property_array = property_array;
        (*(info)).property_data = property_data;
        (*(info)).property_count = property_count;
        (*(info)).blob_count = blob_count;
        (*(info)).install_request = (0 as u32);
        (*(info)).install_count = (0 as u32);
        (*(info)).recent_idx = (0 as i32);
        (*(info)).is_active = ((0 as i32)) != 0;
        (*(info)).state_size = state_size;
        (*(info)).state_cache_size = (0 as i32);
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            __mutex_init((((&raw mut (*(info)).property_lock)) as *mut mutex), ((b"&info->property_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        memset(((property_data) as *mut core::ffi::c_void), (0 as i32), (((16u64)).wrapping_mul(((property_count) as u64))));
    }
}

// source line 58
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_property_destroy(mut info: *mut msm_property_info) {
    if (!(!(info).is_null())) {
        return;
    }
    '__kf_loop_1: while (((*(info)).state_cache_size) > ((0 as i32))) {
        kfree((((*((((&raw mut (*(info)).state_cache)) as *mut *mut core::ffi::c_void)).wrapping_offset(({ let __lp = ((&raw mut (*(info)).state_cache_size)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) as isize))) as *const core::ffi::c_void));
    }
    mutex_destroy((((&raw mut (*(info)).property_lock)) as *mut mutex));
}

// source line 70
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_property_pop_dirty(mut info: *mut msm_property_info, mut property_state: *mut msm_property_state) -> i32 {
    let mut item: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut rc: i32 = (0 as i32);
    if (((((!(!(info).is_null()))) || ((!(!(property_state).is_null()))))) || ((!(!((*(property_state)).values).is_null())))) {
        __drm_err(((b"invalid argument(s)\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    { let mut __ret_warn_on: i32 = (((!((!((!(mutex_is_locked((((&raw mut (*(info)).property_lock)) as *mut mutex))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c1_msm_prop_27();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    if (list_empty((((((&raw mut (*(property_state)).dirty_list)) as *mut list_head)) as *const list_head))) != 0 {
        rc = ((11 as i32)).wrapping_neg();
    } else {
        item = ((*(property_state)).dirty_list).next;
        list_del_init(item);
        rc = (((((((({ {
}
(((((((item) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_property_value) }) as usize as isize).wrapping_sub(((*(property_state)).values) as usize as isize)) / (core::mem::size_of::<msm_property_value>().max(1) as isize))) as i64)) as i32);
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((2 as i32)) as u32), ((b"property %d dirty\n\0".as_ptr()) as *const u8), rc);
    }
    return rc;
}

// source line 104
unsafe extern "C" fn _msm_property_set_dirty_no_lock(mut info: *mut msm_property_info, mut property_state: *mut msm_property_state, mut property_idx: u32) {
    if (((((((!(!(info).is_null()))) || ((!(!(property_state).is_null()))))) || ((!(!((*(property_state)).values).is_null()))))) || (((property_idx) >= ((*(info)).property_count)))) {
        __drm_err(((b"invalid argument(s), idx %u\n\0".as_ptr()) as *const u8), property_idx);
        return;
    }
    if (!((list_empty((((((&raw mut ((*((*(property_state)).values).wrapping_offset((property_idx) as isize))).dirty_node)) as *mut list_head)) as *const list_head))) != 0)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((2 as i32)) as u32), ((b"property %u already dirty\n\0".as_ptr()) as *const u8), property_idx);
        return;
    }
    list_add_tail((((&raw mut ((*((*(property_state)).values).wrapping_offset((property_idx) as isize))).dirty_node)) as *mut list_head), (((&raw mut (*(property_state)).dirty_list)) as *mut list_head));
}

// source line 125
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_property_is_dirty(mut info: *mut msm_property_info, mut property_state: *mut msm_property_state, mut property_idx: u32) -> bool {
    if (((((((!(!(info).is_null()))) || ((!(!(property_state).is_null()))))) || ((!(!((*(property_state)).values).is_null()))))) || (((property_idx) >= ((*(info)).property_count)))) {
        __drm_err(((b"invalid argument(s), idx %u\n\0".as_ptr()) as *const u8), property_idx);
        return ((0 as i32)) != 0;
    }
    return (!((list_empty((((((&raw mut ((*((*(property_state)).values).wrapping_offset((property_idx) as isize))).dirty_node)) as *mut list_head)) as *const list_head))) != 0));
}

// source line 150
unsafe extern "C" fn _msm_property_install_integer(mut info: *mut msm_property_info, mut name: *const u8, mut flags: i32, mut min: u64, mut max: u64, mut init: u64, mut property_idx: u32, mut force_dirty: bool) {
    let mut prop: *mut *mut drm_property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut drm_property);
    if (!(!(info).is_null())) {
        return;
    }
    { let __lp = ((&raw mut (*(info)).install_request)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    if (((!(!(name).is_null()))) || (((property_idx) >= ((*(info)).property_count)))) {
        __drm_err(((b"invalid argument(s), %s\n\0".as_ptr()) as *const u8), (if !(name).is_null() { name } else { ((b"null\0".as_ptr()) as *const u8) }));
    } else {
        prop = (((((*(info)).property_array).wrapping_offset((property_idx) as isize))) as *mut *mut drm_property);
        if (!(!((*(prop))).is_null())) {
            (*(prop)) = drm_property_create_range((*(info)).dev, ((flags) as u32), name, min, max);
            if (!(!((*(prop))).is_null())) {
                __drm_err(((b"create %s property failed\n\0".as_ptr()) as *const u8), name);
            }
        }
        ((*((*(info)).property_data).wrapping_offset((property_idx) as isize))).default_value = init;
        ((*((*(info)).property_data).wrapping_offset((property_idx) as isize))).force_dirty = force_dirty;
        if !((*(prop))).is_null() {
            drm_object_attach_property((*(info)).base, (*(prop)), init);
            { let __lp = ((&raw mut (*(info)).install_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
        }
    }
}

// source line 188
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_property_install_range(mut info: *mut msm_property_info, mut name: *const u8, mut flags: i32, mut min: u64, mut max: u64, mut init: u64, mut property_idx: u32) {
    _msm_property_install_integer(info, name, flags, min, max, init, property_idx, ((0 as i32)) != 0);
}

// source line 196
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_property_install_volatile_range(mut info: *mut msm_property_info, mut name: *const u8, mut flags: i32, mut min: u64, mut max: u64, mut init: u64, mut property_idx: u32) {
    _msm_property_install_integer(info, name, flags, min, max, init, property_idx, ((1 as i32)) != 0);
}

// source line 220
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_property_install_enum_helper(mut info: *mut msm_property_info, mut name: *const u8, mut flags: i32, mut is_bitmask: i32, mut values: *const drm_prop_enum_list, mut num_values: i32, mut init_idx: u32, mut property_idx: u32, mut force_dirty: bool) {
    let mut prop: *mut *mut drm_property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut drm_property);
    if (!(!(info).is_null())) {
        return;
    }
    { let __lp = ((&raw mut (*(info)).install_request)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    if (((((((!(!(name).is_null()))) || ((!(!(values).is_null()))))) || ((!((num_values) != 0))))) || (((property_idx) >= ((*(info)).property_count)))) {
        __drm_err(((b"invalid argument(s), %s\n\0".as_ptr()) as *const u8), (if !(name).is_null() { name } else { ((b"null\0".as_ptr()) as *const u8) }));
    } else {
        prop = (((((*(info)).property_array).wrapping_offset((property_idx) as isize))) as *mut *mut drm_property);
        if (!(!((*(prop))).is_null())) {
            if (is_bitmask) != 0 {
                (*(prop)) = drm_property_create_bitmask((*(info)).dev, (((((32 as i32)) | (flags))) as u32), name, values, num_values, ((((1 as i32)).wrapping_neg()) as u64));
            } else {
                (*(prop)) = drm_property_create_enum((*(info)).dev, (((((8 as i32)) | (flags))) as u32), name, values, num_values);
            }
            if (!(!((*(prop))).is_null())) {
                __drm_err(((b"create %s property failed\n\0".as_ptr()) as *const u8), name);
            }
        }
        ((*((*(info)).property_data).wrapping_offset((property_idx) as isize))).default_value = (0 as u64);
        ((*((*(info)).property_data).wrapping_offset((property_idx) as isize))).force_dirty = force_dirty;
        if (((((!((is_bitmask) != 0))) && ((init_idx) != 0))) && (((init_idx) < (((num_values) as u32))))) {
            ((*((*(info)).property_data).wrapping_offset((property_idx) as isize))).default_value = ((((*(values).wrapping_offset((init_idx) as isize))).r#type) as u64);
        }
        if !((*(prop))).is_null() {
            drm_object_attach_property((*(info)).base, (*(prop)), ((*((*(info)).property_data).wrapping_offset((property_idx) as isize))).default_value);
            { let __lp = ((&raw mut (*(info)).install_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
        }
    }
}

// source line 274
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_property_install_volatile_enum(mut info: *mut msm_property_info, mut name: *const u8, mut flags: i32, mut is_bitmask: i32, mut values: *const drm_prop_enum_list, mut num_values: i32, mut init_idx: u32, mut property_idx: u32) {
    msm_property_install_enum_helper(info, name, flags, is_bitmask, values, num_values, init_idx, property_idx, ((1 as i32)) != 0);
}

// source line 283
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_property_install_enum(mut info: *mut msm_property_info, mut name: *const u8, mut flags: i32, mut is_bitmask: i32, mut values: *const drm_prop_enum_list, mut num_values: i32, mut init_idx: u32, mut property_idx: u32) {
    msm_property_install_enum_helper(info, name, flags, is_bitmask, values, num_values, init_idx, property_idx, ((0 as i32)) != 0);
}

// source line 292
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_property_install_blob(mut info: *mut msm_property_info, mut name: *const u8, mut flags: i32, mut property_idx: u32) {
    let mut prop: *mut *mut drm_property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut drm_property);
    if (!(!(info).is_null())) {
        return;
    }
    { let __lp = ((&raw mut (*(info)).install_request)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    if (((!(!(name).is_null()))) || (((property_idx) >= ((*(info)).blob_count)))) {
        __drm_err(((b"invalid argument(s), %s\n\0".as_ptr()) as *const u8), (if !(name).is_null() { name } else { ((b"null\0".as_ptr()) as *const u8) }));
    } else {
        prop = (((((*(info)).property_array).wrapping_offset((property_idx) as isize))) as *mut *mut drm_property);
        if (!(!((*(prop))).is_null())) {
            (*(prop)) = drm_property_create((*(info)).dev, (((((16 as i32)) | (flags))) as u32), name, (0 as i32));
            if (!(!((*(prop))).is_null())) {
                __drm_err(((b"create %s property failed\n\0".as_ptr()) as *const u8), name);
            }
        }
        ((*((*(info)).property_data).wrapping_offset((property_idx) as isize))).default_value = (0 as u64);
        ((*((*(info)).property_data).wrapping_offset((property_idx) as isize))).force_dirty = ((1 as i32)) != 0;
        if !((*(prop))).is_null() {
            drm_object_attach_property((*(info)).base, (*(prop)), ((((1 as i32)).wrapping_neg()) as u64));
            { let __lp = ((&raw mut (*(info)).install_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
        }
    }
}

// source line 330
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_property_install_get_status(mut info: *mut msm_property_info) -> i32 {
    let mut rc: i32 = ((12 as i32)).wrapping_neg();
    if ((!(info).is_null()) && ((((*(info)).install_request) == ((*(info)).install_count)))) {
        rc = (0 as i32);
    }
    return rc;
}

// source line 340
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_property_index(mut info: *mut msm_property_info, mut property: *mut drm_property) -> i32 {
    let mut count: u32 = 0 as u32;
    let mut idx: i32 = 0 as i32;
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    if (((!(!(info).is_null()))) || ((!(!(property).is_null())))) {
        __drm_err(((b"invalid argument(s)\n\0".as_ptr()) as *const u8));
    } else {
        mutex_lock((((&raw mut (*(info)).property_lock)) as *mut mutex));
        idx = (*(info)).recent_idx;
        count = (*(info)).property_count;
        '__kf_loop_1: while (count) != 0 {
            { let __old = count; let __nv = (__old).wrapping_sub(1); count = __nv; __nv };
            if (((*((*(info)).property_array).wrapping_offset((idx) as isize))) == (property)) {
                (*(info)).recent_idx = idx;
                rc = idx;
                break '__kf_loop_1;
            }
            if (({ let __old = idx; let __nv = (__old).wrapping_sub(1); idx = __nv; __nv }) < ((0 as i32))) {
                idx = (((((*(info)).property_count).wrapping_sub((((1 as i32)) as u32)))) as i32);
            }
        }
        mutex_unlock((((&raw mut (*(info)).property_lock)) as *mut mutex));
    }
    return rc;
}

// source line 380
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_property_set_dirty(mut info: *mut msm_property_info, mut property_state: *mut msm_property_state, mut property_idx: i32) -> i32 {
    if (((((!(!(info).is_null()))) || ((!(!(property_state).is_null()))))) || ((!(!((*(property_state)).values).is_null())))) {
        __drm_err(((b"invalid argument(s)\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(info)).property_lock)) as *mut mutex));
    _msm_property_set_dirty_no_lock(info, property_state, ((property_idx) as u32));
    mutex_unlock((((&raw mut (*(info)).property_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 394
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_property_atomic_set(mut info: *mut msm_property_info, mut property_state: *mut msm_property_state, mut property: *mut drm_property, mut val: u64) -> i32 {
    let mut blob: *mut drm_property_blob = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_property_blob);
    let mut property_idx: i32 = 0 as i32;
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    if (((!(!(info).is_null()))) || ((!(!(property_state).is_null())))) {
        __drm_err(((b"invalid argument(s)\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    property_idx = msm_property_index(info, property);
    if ((((property_idx) == (((22 as i32)).wrapping_neg()))) || ((!(!((*(property_state)).values).is_null())))) {
        __drm_err(((b"invalid argument(s)\n\0".as_ptr()) as *const u8));
    } else {
        mutex_lock((((&raw mut (*(info)).property_lock)) as *mut mutex));
        if ((((((*(property)).flags) & ((((16 as i32)) as u32)))) != 0) && (((((property_idx) as u32)) < ((*(info)).blob_count)))) {
            if !(((*((*(property_state)).values).wrapping_offset((property_idx) as isize))).blob).is_null() {
                drm_property_blob_put(((*((*(property_state)).values).wrapping_offset((property_idx) as isize))).blob);
            }
            blob = drm_property_lookup_blob((*(info)).dev, ((val) as u32));
            if (((val) != 0) && ((!(!(blob).is_null())))) {
                __drm_err(((b"prop %d blob id 0x%llx not found\n\0".as_ptr()) as *const u8), property_idx, val);
                val = (0 as u64);
            } else {
                if !(blob).is_null() {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"Blob %u saved\n\0".as_ptr()) as *const u8), ((*(blob)).base).id);
                    val = ((((*(blob)).base).id) as u64);
                }
                ((*((*(property_state)).values).wrapping_offset((property_idx) as isize))).blob = blob;
            }
        }
        if ((((((*((*(property_state)).values).wrapping_offset((property_idx) as isize))).value) != (val))) || ((((((*((*(info)).property_data).wrapping_offset((property_idx) as isize))).force_dirty) as i32)) != 0)) {
            ((*((*(property_state)).values).wrapping_offset((property_idx) as isize))).value = val;
            _msm_property_set_dirty_no_lock(info, property_state, ((property_idx) as u32));
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"%s - %lld\n\0".as_ptr()) as *const u8), (((&raw mut (*(property)).name)) as *mut u8), val);
        }
        mutex_unlock((((&raw mut (*(info)).property_lock)) as *mut mutex));
        rc = (0 as i32);
    }
    return rc;
}

// source line 456
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_property_atomic_get(mut info: *mut msm_property_info, mut property_state: *mut msm_property_state, mut property: *mut drm_property, mut val: *mut u64) -> i32 {
    let mut property_idx: i32 = 0 as i32;
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    property_idx = msm_property_index(info, property);
    if (((((((!(!(info).is_null()))) || (((property_idx) == (((22 as i32)).wrapping_neg()))))) || ((!(!((*(property_state)).values).is_null()))))) || ((!(!(val).is_null())))) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"Invalid argument(s)\n\0".as_ptr()) as *const u8));
    } else {
        mutex_lock((((&raw mut (*(info)).property_lock)) as *mut mutex));
        (*(val)) = ((*((*(property_state)).values).wrapping_offset((property_idx) as isize))).value;
        mutex_unlock((((&raw mut (*(info)).property_lock)) as *mut mutex));
        rc = (0 as i32);
    }
    return rc;
}

// source line 476
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_property_alloc_state(mut info: *mut msm_property_info) -> *mut core::ffi::c_void {
    let mut state: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(info).is_null())) {
        __drm_err(((b"invalid property info\n\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    mutex_lock((((&raw mut (*(info)).property_lock)) as *mut mutex));
    if ((*(info)).state_cache_size) != 0 {
        state = (*((((&raw mut (*(info)).state_cache)) as *mut *mut core::ffi::c_void)).wrapping_offset(({ let __lp = ((&raw mut (*(info)).state_cache_size)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) as isize));
    }
    mutex_unlock((((&raw mut (*(info)).property_lock)) as *mut mutex));
    if (((!(!(state).is_null()))) && (((*(info)).state_size) != 0)) {
        state = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((*(info)).state_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((*(info)).state_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } };
    }
    if (!(!(state).is_null())) {
        __drm_err(((b"failed to allocate state\n\0".as_ptr()) as *const u8));
    }
    return state;
}

// source line 504
unsafe extern "C" fn _msm_property_free_state(mut info: *mut msm_property_info, mut st: *mut core::ffi::c_void) {
    if (((!(!(info).is_null()))) || ((!(!(st).is_null())))) {
        return;
    }
    mutex_lock((((&raw mut (*(info)).property_lock)) as *mut mutex));
    if (((*(info)).state_cache_size) < ((2 as i32))) {
        (*((((&raw mut (*(info)).state_cache)) as *mut *mut core::ffi::c_void)).wrapping_offset(({ let __lp = ((&raw mut (*(info)).state_cache_size)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = st;
    } else {
        kfree(((st) as *const core::ffi::c_void));
    }
    mutex_unlock((((&raw mut (*(info)).property_lock)) as *mut mutex));
}

// source line 517
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_property_reset_state(mut info: *mut msm_property_info, mut state: *mut core::ffi::c_void, mut property_state: *mut msm_property_state, mut property_values: *mut msm_property_value) {
    let mut i: u32 = 0 as u32;
    if (!(!(info).is_null())) {
        __drm_err(((b"invalid property info\n\0".as_ptr()) as *const u8));
        return;
    }
    if !(state).is_null() {
        memset(state, (0 as i32), (((*(info)).state_size) as u64));
    }
    if !(property_state).is_null() {
        (*(property_state)).property_count = (*(info)).property_count;
        (*(property_state)).values = property_values;
        INIT_LIST_HEAD((((&raw mut (*(property_state)).dirty_list)) as *mut list_head));
    }
    if !(property_values).is_null() {
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                if !(((i) < ((*(info)).property_count))) { break '__kf_loop_1; }
                ((*(property_values).wrapping_offset((i) as isize))).value = ((*((*(info)).property_data).wrapping_offset((i) as isize))).default_value;
                ((*(property_values).wrapping_offset((i) as isize))).blob = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_property_blob);
                INIT_LIST_HEAD((((&raw mut ((*(property_values).wrapping_offset((i) as isize))).dirty_node)) as *mut list_head));
            }
        }
    }
}

// source line 550
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_property_duplicate_state(mut info: *mut msm_property_info, mut old_state: *mut core::ffi::c_void, mut state: *mut core::ffi::c_void, mut property_state: *mut msm_property_state, mut property_values: *mut msm_property_value) {
    let mut i: u32 = 0 as u32;
    if (((((!(!(info).is_null()))) || ((!(!(old_state).is_null()))))) || ((!(!(state).is_null())))) {
        __drm_err(((b"invalid argument(s)\n\0".as_ptr()) as *const u8));
        return;
    }
    memcpy(state, ((old_state) as *const core::ffi::c_void), (((*(info)).state_size) as u64));
    if (!(!(property_state).is_null())) {
        return;
    }
    INIT_LIST_HEAD((((&raw mut (*(property_state)).dirty_list)) as *mut list_head));
    (*(property_state)).values = property_values;
    if !((*(property_state)).values).is_null() {
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                if !(((i) < ((*(info)).property_count))) { break '__kf_loop_1; }
                if !(((*((*(property_state)).values).wrapping_offset((i) as isize))).blob).is_null() {
                    drm_property_blob_get(((*((*(property_state)).values).wrapping_offset((i) as isize))).blob);
                }
                INIT_LIST_HEAD((((&raw mut ((*((*(property_state)).values).wrapping_offset((i) as isize))).dirty_node)) as *mut list_head));
            }
        }
    }
}

// source line 580
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_property_destroy_state(mut info: *mut msm_property_info, mut state: *mut core::ffi::c_void, mut property_state: *mut msm_property_state) {
    let mut i: u32 = 0 as u32;
    if (((!(!(info).is_null()))) || ((!(!(state).is_null())))) {
        __drm_err(((b"invalid argument(s)\n\0".as_ptr()) as *const u8));
        return;
    }
    if ((!(property_state).is_null()) && (!((*(property_state)).values).is_null())) {
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                if !(((i) < ((*(info)).property_count))) { break '__kf_loop_1; }
                if !(((*((*(property_state)).values).wrapping_offset((i) as isize))).blob).is_null() {
                    drm_property_blob_put(((*((*(property_state)).values).wrapping_offset((i) as isize))).blob);
                    ((*((*(property_state)).values).wrapping_offset((i) as isize))).blob = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_property_blob);
                }
            }
        }
    }
    _msm_property_free_state(info, state);
}

// source line 602
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_property_get_blob(mut info: *mut msm_property_info, mut property_state: *mut msm_property_state, mut byte_len: *mut u64, mut property_idx: u32) -> *mut core::ffi::c_void {
    let mut blob: *mut drm_property_blob = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_property_blob);
    let mut len: u64 = (0 as u64);
    let mut rc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (((((((!(!(info).is_null()))) || ((!(!(property_state).is_null()))))) || ((!(!((*(property_state)).values).is_null()))))) || (((property_idx) >= ((*(info)).blob_count)))) {
        __drm_err(((b"invalid argument(s)\n\0".as_ptr()) as *const u8));
    } else {
        blob = ((*((*(property_state)).values).wrapping_offset((property_idx) as isize))).blob;
        if !(blob).is_null() {
            len = (*(blob)).length;
            rc = (*(blob)).data;
        }
    }
    if !(byte_len).is_null() {
        (*(byte_len)) = len;
    }
    return rc;
}

// source line 628
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_property_set_blob(mut info: *mut msm_property_info, mut blob_reference: *mut *mut drm_property_blob, mut blob_data: *mut core::ffi::c_void, mut byte_len: u64, mut property_idx: u32) -> i32 {
    let mut blob: *mut drm_property_blob = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_property_blob);
    let mut rc: i32 = 0 as i32;
    '__lbl_exit: {
        blob = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_property_blob);
        rc = ((22 as i32)).wrapping_neg();
        if (((((!(!(info).is_null()))) || ((!(!(blob_reference).is_null()))))) || (((property_idx) >= ((*(info)).blob_count)))) {
            __drm_err(((b"invalid argument(s)\n\0".as_ptr()) as *const u8));
        } else {
            if ((!(blob_data).is_null()) && ((byte_len) != 0)) {
                blob = drm_property_create_blob((*(info)).dev, byte_len, ((blob_data) as *const core::ffi::c_void));
                if IS_ERR_OR_NULL(((blob) as *const core::ffi::c_void)) {
                    rc = ((__kforge_ptr_err(((blob) as *const core::ffi::c_void))) as i32);
                    __drm_err(((b"failed to create blob, %d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_exit;
                }
            }
            rc = drm_object_property_set_value((*(info)).base, (*((*(info)).property_array).wrapping_offset((property_idx) as isize)), (((if !(blob).is_null() { ((*(blob)).base).id } else { (0 as u32) })) as u64));
            if (rc) != 0 {
                __drm_err(((b"failed to set blob to property\n\0".as_ptr()) as *const u8));
                if !(blob).is_null() {
                    drm_property_blob_put(blob);
                }
                break '__lbl_exit;
            }
            if !((*(blob_reference))).is_null() {
                drm_property_blob_put((*(blob_reference)));
            }
            (*(blob_reference)) = blob;
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 673
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_property_set_property(mut info: *mut msm_property_info, mut property_state: *mut msm_property_state, mut property_idx: u32, mut val: u64) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    if (((((((((!(!(info).is_null()))) || (((property_idx) >= ((*(info)).property_count))))) || (((property_idx) < ((*(info)).blob_count))))) || ((!(!(property_state).is_null()))))) || ((!(!((*(property_state)).values).is_null())))) {
        __drm_err(((b"invalid argument(s)\n\0".as_ptr()) as *const u8));
    } else {
        let mut drm_prop: *mut drm_property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_property);
        mutex_lock((((&raw mut (*(info)).property_lock)) as *mut mutex));
        ((*((*(property_state)).values).wrapping_offset((property_idx) as isize))).value = val;
        drm_prop = (*((*(info)).property_array).wrapping_offset((property_idx) as isize));
        if ((((*(drm_prop)).flags) & ((((4 as i32)) as u32)))) != 0 {
            ((*((*(info)).property_data).wrapping_offset((property_idx) as isize))).default_value = val;
        }
        mutex_unlock((((&raw mut (*(info)).property_lock)) as *mut mutex));
        rc = drm_object_property_set_value((*(info)).base, drm_prop, val);
        if (rc) != 0 {
            __drm_err(((b"failed set property value, idx %d rc %d\n\0".as_ptr()) as *const u8), property_idx, rc);
        }
    }
    return rc;
}

