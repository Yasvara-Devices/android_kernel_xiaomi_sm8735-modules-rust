// ===========================================================================
// LAYER 1: Module Core Logic — sde_wb
// Source: qcom/opensource/display-drivers/msm/sde/sde_wb.c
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
    pub static sde_custom_wb_modes: [drm_display_mode; 3] = unsafe { { let mut __init: [drm_display_mode; 3] = core::mem::zeroed();
__init[0].name[0] = 53u8;
__init[0].name[1] = 49u8;
__init[0].name[2] = 50u8;
__init[0].name[3] = 48u8;
__init[0].name[4] = 120u8;
__init[0].name[5] = 50u8;
__init[0].name[6] = 49u8;
__init[0].name[7] = 54u8;
__init[0].name[8] = 48u8;
__init[0].status = (0 as i32);
__init[0].r#type = (((64 as i32)) as u8);
__init[0].clock = (693264 as i32);
__init[0].hdisplay = (((5120 as i32)) as u16);
__init[0].hsync_start = (((5128 as i32)) as u16);
__init[0].hsync_end = (((5160 as i32)) as u16);
__init[0].htotal = (((5200 as i32)) as u16);
__init[0].hskew = (0 as u16);
__init[0].vdisplay = (((2160 as i32)) as u16);
__init[0].vsync_start = (((2208 as i32)) as u16);
__init[0].vsync_end = (((2216 as i32)) as u16);
__init[0].vtotal = (((2222 as i32)) as u16);
__init[0].vscan = (0 as u16);
__init[0].flags = (((9 as i32)) as u32);
__init[1].name[0] = 50u8;
__init[1].name[1] = 49u8;
__init[1].name[2] = 54u8;
__init[1].name[3] = 48u8;
__init[1].name[4] = 120u8;
__init[1].name[5] = 53u8;
__init[1].name[6] = 49u8;
__init[1].name[7] = 50u8;
__init[1].name[8] = 48u8;
__init[1].status = (0 as i32);
__init[1].r#type = (((64 as i32)) as u8);
__init[1].clock = (693264 as i32);
__init[1].hdisplay = (((2160 as i32)) as u16);
__init[1].hsync_start = (((2208 as i32)) as u16);
__init[1].hsync_end = (((2216 as i32)) as u16);
__init[1].htotal = (((2222 as i32)) as u16);
__init[1].hskew = (0 as u16);
__init[1].vdisplay = (((5120 as i32)) as u16);
__init[1].vsync_start = (((5128 as i32)) as u16);
__init[1].vsync_end = (((5160 as i32)) as u16);
__init[1].vtotal = (((5200 as i32)) as u16);
__init[1].vscan = (0 as u16);
__init[1].flags = (((9 as i32)) as u32);
__init[2].name[0] = 53u8;
__init[2].name[1] = 49u8;
__init[2].name[2] = 50u8;
__init[2].name[3] = 48u8;
__init[2].name[4] = 120u8;
__init[2].name[5] = 50u8;
__init[2].name[6] = 53u8;
__init[2].name[7] = 54u8;
__init[2].name[8] = 48u8;
__init[2].status = (0 as i32);
__init[2].r#type = (((64 as i32)) as u8);
__init[2].clock = (818064 as i32);
__init[2].hdisplay = (((5120 as i32)) as u16);
__init[2].hsync_start = (((5128 as i32)) as u16);
__init[2].hsync_end = (((5160 as i32)) as u16);
__init[2].htotal = (((5200 as i32)) as u16);
__init[2].hskew = (0 as u16);
__init[2].vdisplay = (((2560 as i32)) as u16);
__init[2].vsync_start = (((2608 as i32)) as u16);
__init[2].vsync_end = (((2616 as i32)) as u16);
__init[2].vtotal = (((2622 as i32)) as u16);
__init[2].vscan = (0 as u16);
__init[2].flags = (((9 as i32)) as u32);
__init } };
    pub static mut sde_wb_list_lock: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut sde_wb_list: list_head = unsafe { { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (sde_wb_list))) as *mut list_head);
__init.prev = (((&raw mut (sde_wb_list))) as *mut list_head);
__init } };
    pub static sde_wb_comp_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(sde_wb_bind);
__init.unbind = Some(sde_wb_unbind);
__init } };
    pub static dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 119u8;
__init[0].compatible[6] = 98u8;
__init[0].compatible[7] = 45u8;
__init[0].compatible[8] = 100u8;
__init[0].compatible[9] = 105u8;
__init[0].compatible[10] = 115u8;
__init[0].compatible[11] = 112u8;
__init[0].compatible[12] = 108u8;
__init[0].compatible[13] = 97u8;
__init[0].compatible[14] = 121u8;
__init } };
    pub static mut sde_wb_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(sde_wb_probe);
__init.remove = Some(sde_wb_remove);
__init.driver.name = ((b"sde_wb\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init } };
}
use __globals::sde_custom_wb_modes;
use __globals::sde_wb_list_lock;
use __globals::sde_wb_list;
use __globals::sde_wb_comp_ops;
use __globals::dt_match;
use __globals::sde_wb_driver;

// source line 50
unsafe extern "C" fn sde_wb_is_format_valid(mut wb_dev: *mut sde_wb_device, mut pixel_format: u32, mut format_modifier: u64) -> i32 {
    let mut fmts: *const sde_format_extended = (*((*(wb_dev)).wb_cfg)).format_list;
    let mut i: i32 = 0 as i32;
    if (!(!(fmts).is_null())) {
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !((((*(fmts).wrapping_offset((i) as isize))).fourcc_format) != 0) { break '__kf_loop_1; }
            if ((((((*(fmts).wrapping_offset((i) as isize))).modifier) == (format_modifier))) && (((((*(fmts).wrapping_offset((i) as isize))).fourcc_format) == (pixel_format)))) {
                return (1 as i32);
            }
        }
    }
    return (0 as i32);
}

// source line 68
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_wb_connector_detect(mut connector: *mut drm_connector, mut force: bool, mut display: *mut core::ffi::c_void) -> u32 {
    let mut rc: u32 = (((3 as i32)) as u32);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"\n\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    if !(display).is_null() {
        rc = (*(((display) as *mut sde_wb_device))).detect_status;
    }
    return rc;
}

// source line 82
unsafe extern "C" fn sde_wb_connector_add_custom_modes(mut connector: *mut drm_connector, mut hdisplay: u32, mut vdisplay: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut num_modes: i32 = (0 as i32);
    let mut mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut dev: *mut drm_device = (*(connector)).dev;
    if (((!((hdisplay) != 0))) || ((!((vdisplay) != 0)))) {
        return (0 as i32);
    }
    if ((hdisplay) > ((((5120 as i32)) as u32))) {
        hdisplay = (((5120 as i32)) as u32);
    }
    if ((vdisplay) > ((((5120 as i32)) as u32))) {
        vdisplay = (((5120 as i32)) as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((3 as u64)))) { break '__kf_loop_1; }
            let mut ptr: *const drm_display_mode = (((((((&raw const (sde_custom_wb_modes))) as *const drm_display_mode)).wrapping_offset((i) as isize))) as *const drm_display_mode);
            if (((((((*(ptr)).hdisplay) as u32)) > (hdisplay))) || ((((((*(ptr)).vdisplay) as u32)) > (vdisplay)))) {
                continue '__kf_loop_1;
            }
            mode = drm_mode_duplicate(dev, ptr);
            if !(mode).is_null() {
                drm_mode_probed_add(connector, mode);
                { let __old = num_modes; let __nv = (__old).wrapping_add(1); num_modes = __nv; __old };
            }
        }
    }
    return num_modes;
}

// source line 113
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_wb_connector_get_modes(mut connector: *mut drm_connector, mut display: *mut core::ffi::c_void, mut avail_res: *const msm_resource_caps_info) -> i32 {
    let mut wb_dev: *mut sde_wb_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_wb_device);
    let mut num_modes: i32 = (0 as i32);
    if (((!(!(connector).is_null()))) || ((!(!(display).is_null())))) {
        return (0 as i32);
    }
    wb_dev = ((display) as *mut sde_wb_device);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"\n\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    mutex_lock((((&raw mut (*(wb_dev)).wb_lock)) as *mut mutex));
    if ((((*(wb_dev)).count_modes) != 0) && (!((*(wb_dev)).modes).is_null())) {
        let mut mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
        let mut i: i32 = 0 as i32;
        let mut ret: i32 = 0 as i32;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(wb_dev)).count_modes))) { break '__kf_loop_1; }
                mode = drm_mode_create((*(connector)).dev);
                if (!(!(mode).is_null())) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to create mode\n\0".as_ptr()) as *const u8), ((b"sde_wb_connector_get_modes\0".as_ptr()) as *const u8), (134 as i32)) };
                    break '__kf_loop_1;
                }
                ret = drm_mode_convert_umode((*(wb_dev)).drm_dev, mode, (((((((*(wb_dev)).modes).wrapping_offset((i) as isize))) as *mut drm_mode_modeinfo)) as *const drm_mode_modeinfo));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to convert mode %d\n\0".as_ptr()) as *const u8), ((b"sde_wb_connector_get_modes\0".as_ptr()) as *const u8), (140 as i32), ret) };
                    break '__kf_loop_1;
                }
                drm_mode_probed_add(connector, mode);
                { let __old = num_modes; let __nv = (__old).wrapping_add(1); num_modes = __nv; __old };
            }
        }
    } else {
        let mut max_width: u32 = (((5120 as i32)) as u32);
        if ((!((*(wb_dev)).wb_cfg).is_null()) && (!((*((*(wb_dev)).wb_cfg)).sblk).is_null())) {
            max_width = { let mut __UNIQUE_ID_x__719: u32 = (*((*((*(wb_dev)).wb_cfg)).sblk)).maxlinewidth;
let mut __UNIQUE_ID_y__720: u32 = (*((*((*(wb_dev)).wb_cfg)).sblk)).maxlinewidth_linear;
{
    {
    }
}
(if ((__UNIQUE_ID_x__719) > (__UNIQUE_ID_y__720)) { __UNIQUE_ID_x__719 } else { __UNIQUE_ID_y__720 }) };
        }
        num_modes = drm_add_modes_noedid(connector, max_width, (((5120 as i32)) as u32));
        { let __old = num_modes; let __nv = __old.wrapping_add(sde_wb_connector_add_custom_modes(connector, max_width, (((5120 as i32)) as u32))); num_modes = __nv; __nv };
    }
    mutex_unlock((((&raw mut (*(wb_dev)).wb_lock)) as *mut mutex));
    return num_modes;
}

// source line 165
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_wb_connector_state_get_output_fb(mut state: *mut drm_connector_state) -> *mut drm_framebuffer {
    if (((((!(!(state).is_null()))) || ((!(!((*(state)).connector).is_null()))))) || ((((*((*(state)).connector)).connector_type) != ((15 as i32))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_wb_connector_state_get_output_fb\0".as_ptr()) as *const u8), (170 as i32)) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"\n\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    return (if !(state).is_null() { (*({ {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).out_fb } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer) });
}

// source line 179
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_wb_connector_state_get_output_roi(mut state: *mut drm_connector_state, mut roi: *mut sde_rect) -> i32 {
    if (((((((!(!(state).is_null()))) || ((!(!(roi).is_null()))))) || ((!(!((*(state)).connector).is_null()))))) || ((((*((*(state)).connector)).connector_type) != ((15 as i32))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_wb_connector_state_get_output_roi\0".as_ptr()) as *const u8), (185 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"\n\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    (*(roi)).x = (((if ((!(state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((15 as i32)) as isize))).value } else { (0 as u64) })) as u16);
    (*(roi)).y = (((if ((!(state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((16 as i32)) as isize))).value } else { (0 as u64) })) as u16);
    (*(roi)).w = (((if ((!(state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((17 as i32)) as isize))).value } else { (0 as u64) })) as u16);
    (*(roi)).h = (((if ((!(state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((18 as i32)) as isize))).value } else { (0 as u64) })) as u16);
    return (0 as i32);
}

// source line 208
unsafe extern "C" fn sde_wb_connector_set_modes(mut wb_dev: *mut sde_wb_device, mut count_modes: u32, mut modes: *mut drm_mode_modeinfo, mut connected: bool) -> i32 {
    let mut modeinfo: *mut drm_mode_modeinfo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_mode_modeinfo);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut dispmode: drm_display_mode = core::mem::zeroed::<drm_display_mode>();
    '__lbl_error: {
        modeinfo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_mode_modeinfo);
        ret = (0 as i32);
        if (((((!(!(wb_dev).is_null()))) || ((!(!((*(wb_dev)).connector).is_null()))))) || ((((*((*(wb_dev)).connector)).connector_type) != ((15 as i32))))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_wb_connector_set_modes\0".as_ptr()) as *const u8), (219 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        if connected {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"connect\n\0".as_ptr()) as *const u8));
                } else {
                    (0 as i32);
                }
            }
            if (((!((count_modes) != 0))) || ((!(!(modes).is_null())))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid count_modes :%u and modes :%d\n\0".as_ptr()) as *const u8), ((b"sde_wb_connector_set_modes\0".as_ptr()) as *const u8), (230 as i32), count_modes, (((!(!(modes).is_null()))) as i32)) };
                return ((22 as i32)).wrapping_neg();
            }
            modeinfo = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((count_modes) as u64), (68u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((count_modes) as u64), (68u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut drm_mode_modeinfo);
            if (!(!(modeinfo).is_null())) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_wb_connector_set_modes\0".as_ptr()) as *const u8), (238 as i32)) };
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            if (copy_from_user(((modeinfo) as *mut core::ffi::c_void), ((modes) as *const core::ffi::c_void), ((((count_modes) as u64)).wrapping_mul((68u64))))) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to copy modes\n\0".as_ptr()) as *const u8), ((b"sde_wb_connector_set_modes\0".as_ptr()) as *const u8), (246 as i32)) };
                kfree(((modeinfo) as *const core::ffi::c_void));
                ret = ((14 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < (count_modes))) { break '__kf_loop_1; }
                    memset((((((&raw mut (dispmode))) as *mut drm_display_mode)) as *mut core::ffi::c_void), (0 as i32), (120u64));
                    ret = drm_mode_convert_umode((*(wb_dev)).drm_dev, (((&raw mut (dispmode))) as *mut drm_display_mode), ((((((modeinfo).wrapping_offset((i) as isize))) as *mut drm_mode_modeinfo)) as *const drm_mode_modeinfo));
                    (*((((&raw mut ((*(modeinfo).wrapping_offset((i) as isize))).name)) as *mut u8)).wrapping_offset(((31 as i32)) as isize)) = (0 as u8);
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to convert mode %d:\"%s\" %d %d %d %d %d %d %d %d %d %d 0x%x 0x%x status:%d rc:%d\n\0".as_ptr()) as *const u8), ((b"sde_wb_connector_set_modes\0".as_ptr()) as *const u8), (278 as i32), i, (((&raw mut ((*(modeinfo).wrapping_offset((i) as isize))).name)) as *mut u8), ((*(modeinfo).wrapping_offset((i) as isize))).vrefresh, ((*(modeinfo).wrapping_offset((i) as isize))).clock, ((((*(modeinfo).wrapping_offset((i) as isize))).hdisplay) as i32), ((((*(modeinfo).wrapping_offset((i) as isize))).hsync_start) as i32), ((((*(modeinfo).wrapping_offset((i) as isize))).hsync_end) as i32), ((((*(modeinfo).wrapping_offset((i) as isize))).htotal) as i32), ((((*(modeinfo).wrapping_offset((i) as isize))).vdisplay) as i32), ((((*(modeinfo).wrapping_offset((i) as isize))).vsync_start) as i32), ((((*(modeinfo).wrapping_offset((i) as isize))).vsync_end) as i32), ((((*(modeinfo).wrapping_offset((i) as isize))).vtotal) as i32), ((*(modeinfo).wrapping_offset((i) as isize))).r#type, ((*(modeinfo).wrapping_offset((i) as isize))).flags, (dispmode).status, ret) };
                        kfree(((modeinfo) as *const core::ffi::c_void));
                        break '__lbl_error;
                    }
                }
            }
            if !((*(wb_dev)).modes).is_null() {
                (*(wb_dev)).count_modes = (0 as u32);
                kfree((((*(wb_dev)).modes) as *const core::ffi::c_void));
                (*(wb_dev)).modes = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_mode_modeinfo);
            }
            (*(wb_dev)).count_modes = count_modes;
            (*(wb_dev)).modes = modeinfo;
            (*(wb_dev)).detect_status = (((1 as i32)) as u32);
        } else {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"disconnect\n\0".as_ptr()) as *const u8));
                } else {
                    (0 as i32);
                }
            }
            if !((*(wb_dev)).modes).is_null() {
                (*(wb_dev)).count_modes = (0 as u32);
                kfree((((*(wb_dev)).modes) as *const core::ffi::c_void));
                (*(wb_dev)).modes = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_mode_modeinfo);
            }
            (*(wb_dev)).detect_status = (((2 as i32)) as u32);
        }
    } // label: error
    return ret;
    0 as i32
}

// source line 311
unsafe extern "C" fn _sde_wb_connector_clear_dnsc_blur(mut state: *mut drm_connector_state) {
    let mut cstate: *mut sde_connector_state = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(cstate)).dnsc_blur_count))) { break '__kf_loop_1; }
            memset((((((((((&raw mut (*(cstate)).dnsc_blur_cfg)) as *mut sde_drm_dnsc_blur_cfg)).wrapping_offset((i) as isize))) as *mut sde_drm_dnsc_blur_cfg)) as *mut core::ffi::c_void), (0 as i32), (680u64));
        }
    }
    (*(cstate)).dnsc_blur_count = (0 as u32);
}

// source line 321
unsafe extern "C" fn _sde_wb_connector_set_dnsc_blur(mut wb_dev: *mut sde_wb_device, mut state: *mut drm_connector_state, mut usr_ptr: *mut core::ffi::c_void) -> i32 {
    let mut cstate: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut dnsc_blur_cfg: *mut sde_drm_dnsc_blur_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_drm_dnsc_blur_cfg);
    let mut copy_count: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    '__lbl_disable: {
        '__lbl_end: {
            cstate = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
            sde_kms = sde_connector_get_kms((*(wb_dev)).connector);
            dnsc_blur_cfg = (((((((&raw mut (*(cstate)).dnsc_blur_cfg)) as *mut sde_drm_dnsc_blur_cfg)).wrapping_offset(((0 as i32)) as isize))) as *mut sde_drm_dnsc_blur_cfg);
            ret = (0 as i32);
            if (((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).catalog).is_null())))) {
                return ((22 as i32)).wrapping_neg();
            }
            if (!(!(usr_ptr).is_null())) {
                break '__lbl_disable;
            }
            if (copy_from_user(((dnsc_blur_cfg) as *mut core::ffi::c_void), ((usr_ptr) as *const core::ffi::c_void), (680u64))) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to copy dnsc_blur block 0 data\n\0".as_ptr()) as *const u8), ((b"_sde_wb_connector_set_dnsc_blur\0".as_ptr()) as *const u8), (338 as i32)) };
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_disable;
            }
            if (((*(dnsc_blur_cfg)).num_blocks) > ((*((*(sde_kms)).catalog)).dnsc_blur_count)) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid number of dnsc_blur blocks:%d\n\0".as_ptr()) as *const u8), ((b"_sde_wb_connector_set_dnsc_blur\0".as_ptr()) as *const u8), (344 as i32), (*(dnsc_blur_cfg)).num_blocks) };
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_disable;
            }
            if (((*(dnsc_blur_cfg)).num_blocks) <= ((((1 as i32)) as u32))) {
                break '__lbl_end;
            }
            { let __old = dnsc_blur_cfg; let __nv = (__old).wrapping_offset(1); dnsc_blur_cfg = __nv; __old };
            { let __old = usr_ptr; let __nv = (((__old) as *mut u8).wrapping_offset(((680u64)) as isize) as *mut core::ffi::c_void); usr_ptr = __nv; __nv };
            copy_count = (((*(dnsc_blur_cfg)).num_blocks).wrapping_sub((((1 as i32)) as u32)));
            if ((((*(dnsc_blur_cfg)).flags) & ((((131072 as i32)) as u64)))) != 0 {
                if (copy_from_user(((dnsc_blur_cfg) as *mut core::ffi::c_void), ((usr_ptr) as *const core::ffi::c_void), ((((copy_count) as u64)).wrapping_mul((680u64))))) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to copy dnsc_blur data\n\0".as_ptr()) as *const u8), ((b"_sde_wb_connector_set_dnsc_blur\0".as_ptr()) as *const u8), (361 as i32)) };
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_disable;
                }
            } else {
                if ((((*(dnsc_blur_cfg)).flags) & ((((65536 as i32)) as u64)))) != 0 {
                    {
                        i = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as u32)) < (copy_count))) { break '__kf_loop_1; }
                            memcpy(((dnsc_blur_cfg) as *mut core::ffi::c_void), (((((((((&raw mut (*(cstate)).dnsc_blur_cfg)) as *mut sde_drm_dnsc_blur_cfg)).wrapping_offset(((0 as i32)) as isize))) as *mut sde_drm_dnsc_blur_cfg)) as *const core::ffi::c_void), (680u64));
                            { let __old = dnsc_blur_cfg; let __nv = (__old).wrapping_offset(1); dnsc_blur_cfg = __nv; __old };
                        }
                    }
                }
            }
        } // label: end
        (*(cstate)).dnsc_blur_count = (*(dnsc_blur_cfg)).num_blocks;
        return (0 as i32);
    } // label: disable
    _sde_wb_connector_clear_dnsc_blur(state);
    return ret;
    0 as i32
}

// source line 384
unsafe extern "C" fn _sde_wb_connector_set_out_fb(mut wb_dev: *mut sde_wb_device, mut state: *mut drm_connector_state) -> i32 {
    let mut out_fb: *mut drm_framebuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer);
    let mut sde_format: *const sde_format = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_format);
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        rc = (0 as i32);
        out_fb = (if !(state).is_null() { (*({ {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).out_fb } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer) });
        if (!(!(out_fb).is_null())) {
            break '__lbl_end;
        }
        sde_format = sde_get_sde_format_ext((*((*(out_fb)).format)).format, (*(out_fb)).modifier);
        if (!(!(sde_format).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to get sde format\n\0".as_ptr()) as *const u8), ((b"_sde_wb_connector_set_out_fb\0".as_ptr()) as *const u8), (397 as i32)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (!((sde_wb_is_format_valid(wb_dev, (*((*(out_fb)).format)).format, (*(out_fb)).modifier)) != 0)) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]unsupported writeback format 0x%x/0x%llx\n\0".as_ptr()) as *const u8), ((b"_sde_wb_connector_set_out_fb\0".as_ptr()) as *const u8), (404 as i32), (*((*(out_fb)).format)).format, (*(out_fb)).modifier) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 413
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_wb_connector_set_property(mut connector: *mut drm_connector, mut state: *mut drm_connector_state, mut idx: i32, mut value: u64, mut display: *mut core::ffi::c_void) -> i32 {
    let mut wb_dev: *mut sde_wb_device = ((display) as *mut sde_wb_device);
    let mut rc: i32 = (0 as i32);
    if (((((!(!(connector).is_null()))) || ((!(!(state).is_null()))))) || ((!(!(wb_dev).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument(s)\n\0".as_ptr()) as *const u8), ((b"sde_wb_connector_set_property\0".as_ptr()) as *const u8), (420 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    match ((idx) as i128) {
        12 => '__kf_sw_1: {
            rc = _sde_wb_connector_set_out_fb(wb_dev, state);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            rc = _sde_wb_connector_set_dnsc_blur(wb_dev, state, ((value) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 440
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_wb_get_info(mut connector: *mut drm_connector, mut info: *mut msm_display_info, mut display: *mut core::ffi::c_void) -> i32 {
    let mut wb_dev: *mut sde_wb_device = ((display) as *mut sde_wb_device);
    let mut max_width: u32 = (((5120 as i32)) as u32);
    if (((!(!(info).is_null()))) || ((!(!(wb_dev).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"sde_wb_get_info\0".as_ptr()) as *const u8), (447 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((!((*(wb_dev)).wb_cfg).is_null()) && (!((*((*(wb_dev)).wb_cfg)).sblk).is_null())) {
        max_width = { let mut __UNIQUE_ID_x__722: u32 = (*((*((*(wb_dev)).wb_cfg)).sblk)).maxlinewidth;
let mut __UNIQUE_ID_y__723: u32 = (*((*((*(wb_dev)).wb_cfg)).sblk)).maxlinewidth_linear;
{
    {
    }
}
(if ((__UNIQUE_ID_x__722) > (__UNIQUE_ID_y__723)) { __UNIQUE_ID_x__722 } else { __UNIQUE_ID_y__723 }) };
    }
    memset(((info) as *mut core::ffi::c_void), (0 as i32), (152u64));
    (*(info)).intf_type = (15 as i32);
    (*(info)).num_of_h_tiles = (((1 as i32)) as u32);
    (*((((&raw mut (*(info)).h_tile_instance)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((sde_wb_get_index(((display) as *mut sde_wb_device))) as u32);
    (*(info)).is_connected = ((1 as i32)) != 0;
    (*(info)).capabilities = (((12 as i32)) as u32);
    (*(info)).max_width = max_width;
    (*(info)).max_height = (((5120 as i32)) as u32);
    return (0 as i32);
}

// source line 466
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_wb_get_mode_info(mut connector: *mut drm_connector, mut drm_mode: *const drm_display_mode, mut sub_mode: *mut msm_sub_mode, mut mode_info: *mut msm_mode_info, mut display: *mut core::ffi::c_void, mut avail_res: *const msm_resource_caps_info) -> i32 {
    let mut dual_lm: u32 = (((2 as i32)) as u32);
    let mut single_lm: u32 = (((1 as i32)) as u32);
    let mut single_intf: u32 = (((1 as i32)) as u32);
    let mut no_enc: u32 = (0 as u32);
    let mut topology: *mut msm_display_topology = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_topology);
    if (((((((((!(!(drm_mode).is_null()))) || ((!(!(mode_info).is_null()))))) || ((!(!(avail_res).is_null()))))) || ((!(((*(avail_res)).max_mixer_width) != 0))))) || ((!(!(display).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"sde_wb_get_mode_info\0".as_ptr()) as *const u8), (480 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    topology = (((&raw mut (*(mode_info)).topology)) as *mut msm_display_topology);
    (*(topology)).num_lm = (if (((*(avail_res)).max_mixer_width) <= ((((*(drm_mode)).hdisplay) as u32))) { dual_lm } else { single_lm });
    (*(topology)).num_enc = no_enc;
    (*(topology)).num_intf = single_intf;
    if (((((*(topology)).num_lm) == (dual_lm))) && (({ let __a: i32 = (((*(drm_mode)).hdisplay) as i32); let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid mode settings for 3d-merge, hdisplay:%d\n\0".as_ptr()) as *const u8), ((b"sde_wb_get_mode_info\0".as_ptr()) as *const u8), (491 as i32), (((*(drm_mode)).hdisplay) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    ((*(mode_info)).comp_info).comp_type = (0 as u32);
    (*(mode_info)).wide_bus_en = ((0 as i32)) != 0;
    ((*(mode_info)).comp_info).comp_ratio = (((100 as i32)) as u32);
    return (0 as i32);
}

// source line 502
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_wb_connector_set_info_blob(mut connector: *mut drm_connector, mut info: *mut core::ffi::c_void, mut display: *mut core::ffi::c_void, mut mode_info: *mut msm_mode_info) -> i32 {
    let mut wb_dev: *mut sde_wb_device = ((display) as *mut sde_wb_device);
    let mut format_list: *const sde_format_extended = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_format_extended);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut catalog: *mut sde_mdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    let mut i: i32 = 0 as i32;
    if (((((((!(!(connector).is_null()))) || ((!(!(info).is_null()))))) || ((!(!(display).is_null()))))) || ((!(!((*(wb_dev)).wb_cfg).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_wb_connector_set_info_blob\0".as_ptr()) as *const u8), (512 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_kms = sde_connector_get_kms(connector);
    if (!(!(sde_kms).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    catalog = (*(sde_kms)).catalog;
    format_list = (*((*(wb_dev)).wb_cfg)).format_list;
    if !(format_list).is_null() {
        sde_kms_info_start(((info) as *mut sde_kms_info), ((b"pixel_formats\0".as_ptr()) as *const u8));
        '__kf_loop_1: while ((*(format_list)).fourcc_format) != 0 {
            sde_kms_info_append_format(((info) as *mut sde_kms_info), (*(format_list)).fourcc_format, (*(format_list)).modifier);
            { let __old = format_list; let __nv = (__old).wrapping_offset(1); format_list = __nv; __nv };
        }
        sde_kms_info_stop(((info) as *mut sde_kms_info));
    }
    format_list = (*((*(wb_dev)).wb_cfg)).rot_format_list;
    if !(format_list).is_null() {
        sde_kms_info_start(((info) as *mut sde_kms_info), ((b"rot_output_formats\0".as_ptr()) as *const u8));
        '__kf_loop_2: while ((*(format_list)).fourcc_format) != 0 {
            sde_kms_info_append_format(((info) as *mut sde_kms_info), (*(format_list)).fourcc_format, (*(format_list)).modifier);
            { let __old = format_list; let __nv = (__old).wrapping_offset(1); format_list = __nv; __nv };
        }
        sde_kms_info_stop(((info) as *mut sde_kms_info));
    }
    sde_kms_info_add_keyint(((info) as *mut sde_kms_info), ((b"wb_intf_index\0".as_ptr()) as *const u8), (((((*(wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32)))) as i64));
    sde_kms_info_add_keyint(((info) as *mut sde_kms_info), ((b"maxlinewidth\0".as_ptr()) as *const u8), (((*((*((*(wb_dev)).wb_cfg)).sblk)).maxlinewidth) as i64));
    sde_kms_info_add_keyint(((info) as *mut sde_kms_info), ((b"maxlinewidth_linear\0".as_ptr()) as *const u8), (((*((*((*(wb_dev)).wb_cfg)).sblk)).maxlinewidth_linear) as i64));
    sde_kms_info_start(((info) as *mut sde_kms_info), ((b"features\0".as_ptr()) as *const u8));
    if ((!((*(wb_dev)).wb_cfg).is_null()) && (((((*((*(wb_dev)).wb_cfg)).features) & ((128 as u64)))) != 0)) {
        sde_kms_info_append(((info) as *mut sde_kms_info), ((b"wb_ubwc\0".as_ptr()) as *const u8));
    }
    sde_kms_info_stop(((info) as *mut sde_kms_info));
    sde_kms_info_add_keyint(((info) as *mut sde_kms_info), ((b"has_cwb_dither\0".as_ptr()) as *const u8), (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) })) as i64));
    if ((*(catalog)).cdm_count) != 0 {
        sde_kms_info_add_keyint(((info) as *mut sde_kms_info), ((b"cdm_count\0".as_ptr()) as *const u8), (((*(catalog)).cdm_count) as i64));
    }
    if ((((*(catalog)).dnsc_blur_count) != 0) && (!((*(catalog)).dnsc_blur_filters).is_null())) {
        sde_kms_info_add_keyint(((info) as *mut sde_kms_info), ((b"dnsc_blur_count\0".as_ptr()) as *const u8), (((*(catalog)).dnsc_blur_count) as i64));
        sde_kms_info_start(((info) as *mut sde_kms_info), ((b"dnsc_blur_info\0".as_ptr()) as *const u8));
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(catalog)).dnsc_blur_filter_count))) { break '__kf_loop_3; }
                sde_kms_info_append_dnsc_blur_filter_info(((info) as *mut sde_kms_info), (((((*(catalog)).dnsc_blur_filters).wrapping_offset((i) as isize))) as *mut sde_dnsc_blur_filter_info));
            }
        }
        sde_kms_info_stop(((info) as *mut sde_kms_info));
    }
    return (0 as i32);
}

// source line 575
unsafe extern "C" fn _sde_wb_connector_install_dither_property(mut wb_dev: *mut sde_wb_device) {
    let mut c_conn: *mut sde_connector = { {
}
((((((((*(wb_dev)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    let mut sde_kms: *mut sde_kms = sde_connector_get_kms((*(wb_dev)).connector);
    let mut catalog: *mut sde_mdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    let mut prop_name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut version: u32 = (0 as u32);
    if (((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).catalog).is_null())))) {
        return;
    }
    catalog = (*(sde_kms)).catalog;
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        return;
    }
    version = ((((((*(((*((((&raw mut (*(catalog)).pingpong)) as *mut sde_pingpong_cfg)).wrapping_offset(((0 as i32)) as isize))).sblk)).dither).version) & ((4294901760 as u32)))) >> (((16 as i32)) as u32));
    snprintf((((&raw mut (prop_name))) as *mut u8), (32 as u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_PP_CWB_DITHER_V\0".as_ptr()) as *mut u8), version);
    match ((version) as i128) {
        2 => '__kf_sw_1: {
            msm_property_install_blob((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), (((((&raw mut (prop_name))) as *mut u8)) as *const u8), (16 as i32), (((5 as i32)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]unsupported cwb dither version %d\n\0".as_ptr()) as *const u8), ((b"_sde_wb_connector_install_dither_property\0".as_ptr()) as *const u8), (598 as i32), version) };
            return;
        },
    }
}

// source line 603
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_wb_connector_post_init(mut connector: *mut drm_connector, mut display: *mut core::ffi::c_void) -> i32 {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut wb_dev: *mut sde_wb_device = ((display) as *mut sde_wb_device);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut catalog: *mut sde_mdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    static e_fb_translation_mode: [drm_prop_enum_list; 2] = unsafe { { let mut __init: [drm_prop_enum_list; 2] = core::mem::zeroed();
__init[0].r#type = (0 as i32);
__init[0].name = ((b"non_sec\0".as_ptr()) as *const u8);
__init[1].r#type = (1 as i32);
__init[1].name = ((b"sec\0".as_ptr()) as *const u8);
__init } };
    static e_cache_state: [drm_prop_enum_list; 2] = unsafe { { let mut __init: [drm_prop_enum_list; 2] = core::mem::zeroed();
__init[0].r#type = (0 as i32);
__init[0].name = ((b"cache_state_disabled\0".as_ptr()) as *const u8);
__init[1].r#type = (1 as i32);
__init[1].name = ((b"cache_state_enabled\0".as_ptr()) as *const u8);
__init } };
    static e_wb_usage_type: [drm_prop_enum_list; 4] = unsafe { { let mut __init: [drm_prop_enum_list; 4] = core::mem::zeroed();
__init[0].r#type = (0 as i32);
__init[0].name = ((b"wb_usage_wfd\0".as_ptr()) as *const u8);
__init[1].r#type = (1 as i32);
__init[1].name = ((b"wb_usage_cwb\0".as_ptr()) as *const u8);
__init[2].r#type = (2 as i32);
__init[2].name = ((b"wb_usage_offline_wb\0".as_ptr()) as *const u8);
__init[3].r#type = (3 as i32);
__init[3].name = ((b"wb_usage_rot\0".as_ptr()) as *const u8);
__init } };
    static e_wb_rotate_type: [drm_prop_enum_list; 4] = unsafe { { let mut __init: [drm_prop_enum_list; 4] = core::mem::zeroed();
__init[0].r#type = (0 as i32);
__init[0].name = ((b"wb_rot_none\0".as_ptr()) as *const u8);
__init[1].r#type = (1 as i32);
__init[1].name = ((b"wb_rot_single\0".as_ptr()) as *const u8);
__init[2].r#type = (2 as i32);
__init[2].name = ((b"wb_rot_job1\0".as_ptr()) as *const u8);
__init[3].r#type = (3 as i32);
__init[3].name = ((b"wb_rot_job2\0".as_ptr()) as *const u8);
__init } };
    if (((((((!(!(connector).is_null()))) || ((!(!(display).is_null()))))) || ((!(!((*(wb_dev)).wb_cfg).is_null()))))) || ((!(!((*((*(wb_dev)).drm_dev)).dev_private).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_wb_connector_post_init\0".as_ptr()) as *const u8), (634 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    r#priv = (((*((*(wb_dev)).drm_dev)).dev_private) as *mut msm_drm_private);
    sde_kms = { {
}
((((((((*(r#priv)).kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    if (((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).catalog).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid sde_kms\n\0".as_ptr()) as *const u8), ((b"sde_wb_connector_post_init\0".as_ptr()) as *const u8), (641 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    catalog = (*(sde_kms)).catalog;
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    (*(wb_dev)).connector = connector;
    (*(wb_dev)).detect_status = (((1 as i32)) as u32);
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(catalog)).sde_sys_cache_type_map)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(catalog)).sde_sys_cache_type_map)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(catalog)).sde_sys_cache_type_map)) as *mut u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(catalog)).sde_sys_cache_type_map)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(catalog)).sde_sys_cache_type_map)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(catalog)).sde_sys_cache_type_map)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        msm_property_install_enum((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"cache_state\0".as_ptr()) as *const u8), (0 as i32), (0 as i32), (((&raw const (e_cache_state))) as *const drm_prop_enum_list), (((2 as u64)) as i32), (0 as u32), (((42 as i32)) as u32));
    }
    msm_property_install_range((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"FB_ID\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((!((0 as i32)))) as u64), (0 as u64), (((12 as i32)) as u32));
    msm_property_install_range((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"DST_X\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((!((0 as u32)))) as u64), (0 as u64), (((15 as i32)) as u32));
    msm_property_install_range((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"DST_Y\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((!((0 as u32)))) as u64), (0 as u64), (((16 as i32)) as u32));
    msm_property_install_range((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"DST_W\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((!((0 as u32)))) as u64), (0 as u64), (((17 as i32)) as u32));
    msm_property_install_range((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"DST_H\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((!((0 as u32)))) as u64), (0 as u64), (((18 as i32)) as u32));
    msm_property_install_enum((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"fb_translation_mode\0".as_ptr()) as *const u8), (0 as i32), (0 as i32), (((&raw const (e_fb_translation_mode))) as *const drm_prop_enum_list), (((2 as u64)) as i32), (0 as u32), (((33 as i32)) as u32));
    if ((((*((*(wb_dev)).wb_cfg)).features) & ((1048576 as u64)))) != 0 {
        msm_property_install_range((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"early_fence_line\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((!((0 as u32)))) as u64), (0 as u64), (((26 as i32)) as u32));
    }
    if ((((*(catalog)).dnsc_blur_count) != 0) && (!((*(catalog)).dnsc_blur_filters).is_null())) {
        msm_property_install_range((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"dnsc_blur\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((!((0 as i32)))) as u64), (0 as u64), (((9 as i32)) as u32));
    }
    if ((((*((*(wb_dev)).wb_cfg)).features) & ((2097152 as u64)))) != 0 {
        msm_property_install_enum((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"wb_rotate_type\0".as_ptr()) as *const u8), (0 as i32), (0 as i32), (((&raw const (e_wb_rotate_type))) as *const drm_prop_enum_list), (((4 as u64)) as i32), (0 as u32), (((45 as i32)) as u32));
        msm_property_install_range((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"wb_rot_bytes_per_clk\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((!((0 as u32)))) as u64), (0 as u64), (((46 as i32)) as u32));
    }
    msm_property_install_enum((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"wb_usage_type\0".as_ptr()) as *const u8), (0 as i32), (0 as i32), (((&raw const (e_wb_usage_type))) as *const drm_prop_enum_list), (((4 as u64)) as i32), (0 as u32), (((44 as i32)) as u32));
    _sde_wb_connector_install_dither_property(wb_dev);
    return (0 as i32);
}

// source line 702
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_wb_get_output_fb(mut wb_dev: *mut sde_wb_device) -> *mut drm_framebuffer {
    let mut fb: *mut drm_framebuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer);
    if (((!(!(wb_dev).is_null()))) || ((!(!((*(wb_dev)).connector).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_wb_get_output_fb\0".as_ptr()) as *const u8), (707 as i32)) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"\n\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    mutex_lock((((&raw mut (*(wb_dev)).wb_lock)) as *mut mutex));
    fb = sde_wb_connector_state_get_output_fb((*((*(wb_dev)).connector)).state);
    mutex_unlock((((&raw mut (*(wb_dev)).wb_lock)) as *mut mutex));
    return fb;
}

// source line 720
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_wb_get_output_roi(mut wb_dev: *mut sde_wb_device, mut roi: *mut sde_rect) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (((((!(!(wb_dev).is_null()))) || ((!(!((*(wb_dev)).connector).is_null()))))) || ((!(!(roi).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_wb_get_output_roi\0".as_ptr()) as *const u8), (725 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"\n\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    mutex_lock((((&raw mut (*(wb_dev)).wb_lock)) as *mut mutex));
    rc = sde_wb_connector_state_get_output_roi((*((*(wb_dev)).connector)).state, roi);
    mutex_unlock((((&raw mut (*(wb_dev)).wb_lock)) as *mut mutex));
    return rc;
}

// source line 739
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_wb_get_num_of_displays(mut dev: *mut drm_device) -> u32 {
    let mut count: u32 = (0 as u32);
    let mut wb_dev: *mut sde_wb_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_wb_device);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"\n\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    mutex_lock((((&raw mut (sde_wb_list_lock))) as *mut mutex));
    {
        wb_dev = { {
}
((((((((*((((&raw mut (sde_wb_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_wb_device) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_wb_device = { {
}
(((((((((*(wb_dev)).wb_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_wb_device) }; wb_dev = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(wb_dev)).wb_list)) as *mut list_head)) as *const list_head), (((((&raw mut (sde_wb_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(wb_dev)).drm_dev) == (dev)) {
                { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            }
        }
    }
    mutex_unlock((((&raw mut (sde_wb_list_lock))) as *mut mutex));
    return count;
}

// source line 756
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wb_display_get_displays(mut dev: *mut drm_device, mut display_array: *mut *mut core::ffi::c_void, mut max_display_count: u32) -> i32 {
    let mut curr: *mut sde_wb_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_wb_device);
    let mut i: i32 = (0 as i32);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"\n\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    if (((!(!(display_array).is_null()))) || ((!((max_display_count) != 0)))) {
        if (!(!(display_array).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid param\n\0".as_ptr()) as *const u8), ((b"wb_display_get_displays\0".as_ptr()) as *const u8), (765 as i32)) };
        }
        return (0 as i32);
    }
    mutex_lock((((&raw mut (sde_wb_list_lock))) as *mut mutex));
    {
        curr = { {
}
((((((((*((((&raw mut (sde_wb_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_wb_device) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_wb_device = { {
}
(((((((((*(curr)).wb_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_wb_device) }; curr = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(curr)).wb_list)) as *mut list_head)) as *const list_head), (((((&raw mut (sde_wb_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((i) as u32)) >= (max_display_count)) {
                break '__kf_loop_1;
            }
            if (((*(curr)).drm_dev) == (dev)) {
                (*(display_array).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = ((curr) as *mut core::ffi::c_void);
            }
        }
    }
    mutex_unlock((((&raw mut (sde_wb_list_lock))) as *mut mutex));
    return i;
}

// source line 781
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_wb_config(mut drm_dev: *mut drm_device, mut data: *mut core::ffi::c_void, mut file_priv: *mut drm_file) -> i32 {
    let mut config: *mut sde_drm_wb_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_drm_wb_cfg);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut wb_dev: *mut sde_wb_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_wb_device);
    let mut curr: *mut sde_wb_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_wb_device);
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut flags: u32 = 0 as u32;
    let mut connector_id: u32 = 0 as u32;
    let mut count_modes: u32 = 0 as u32;
    let mut modes: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    '__lbl_fail: {
        config = ((data) as *mut sde_drm_wb_cfg);
        wb_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_wb_device);
        if (((!(!(drm_dev).is_null()))) || ((!(!(data).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_wb_config\0".as_ptr()) as *const u8), (796 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        flags = (*(config)).flags;
        connector_id = (*(config)).connector_id;
        count_modes = (*(config)).count_modes;
        modes = (*(config)).modes;
        r#priv = (((*(drm_dev)).dev_private) as *mut msm_drm_private);
        connector = drm_connector_lookup(drm_dev, file_priv, connector_id);
        if (!(!(connector).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to find connector\n\0".as_ptr()) as *const u8), ((b"sde_wb_config\0".as_ptr()) as *const u8), (811 as i32)) };
            rc = ((2 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        mutex_lock((((&raw mut (sde_wb_list_lock))) as *mut mutex));
        {
            curr = { {
}
((((((((*((((&raw mut (sde_wb_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_wb_device) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_wb_device = { {
}
(((((((((*(curr)).wb_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_wb_device) }; curr = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(curr)).wb_list)) as *mut list_head)) as *const list_head), (((((&raw mut (sde_wb_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (((*(curr)).connector) == (connector)) {
                    wb_dev = curr;
                    break '__kf_loop_1;
                }
            }
        }
        mutex_unlock((((&raw mut (sde_wb_list_lock))) as *mut mutex));
        if (!(!(wb_dev).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to find wb device\n\0".as_ptr()) as *const u8), ((b"sde_wb_config\0".as_ptr()) as *const u8), (826 as i32)) };
            rc = ((2 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        mutex_lock((((&raw mut (*(wb_dev)).wb_lock)) as *mut mutex));
        rc = sde_wb_connector_set_modes(wb_dev, count_modes, ((modes) as *mut drm_mode_modeinfo), ((if (((flags) & ((((1 as i32)) as u32)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0);
        mutex_unlock((((&raw mut (*(wb_dev)).wb_lock)) as *mut mutex));
        drm_helper_hpd_irq_event(drm_dev);
    } // label: fail
    return rc;
    0 as i32
}

// source line 847
unsafe extern "C" fn _sde_wb_dev_init(mut wb_dev: *mut sde_wb_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(wb_dev).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"_sde_wb_dev_init\0".as_ptr()) as *const u8), (852 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"\n\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    return rc;
}

// source line 865
unsafe extern "C" fn _sde_wb_dev_deinit(mut wb_dev: *mut sde_wb_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(wb_dev).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"_sde_wb_dev_deinit\0".as_ptr()) as *const u8), (870 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"\n\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    return rc;
}

// source line 886
unsafe extern "C" fn sde_wb_bind(mut dev: *mut device, mut master: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut wb_dev: *mut sde_wb_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_wb_device);
    if (((!(!(dev).is_null()))) || ((!(!(master).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_wb_bind\0".as_ptr()) as *const u8), (891 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    wb_dev = ((platform_get_drvdata((({ {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) }) as *const platform_device))) as *mut sde_wb_device);
    if (!(!(wb_dev).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid wb device\n\0".as_ptr()) as *const u8), ((b"sde_wb_bind\0".as_ptr()) as *const u8), (897 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"\n\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    mutex_lock((((&raw mut (*(wb_dev)).wb_lock)) as *mut mutex));
    (*(wb_dev)).drm_dev = ((dev_get_drvdata(((master) as *const device))) as *mut drm_device);
    mutex_unlock((((&raw mut (*(wb_dev)).wb_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 916
unsafe extern "C" fn sde_wb_unbind(mut dev: *mut device, mut master: *mut device, mut data: *mut core::ffi::c_void) {
    let mut wb_dev: *mut sde_wb_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_wb_device);
    if (!(!(dev).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_wb_unbind\0".as_ptr()) as *const u8), (922 as i32)) };
        return;
    }
    wb_dev = ((platform_get_drvdata((({ {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) }) as *const platform_device))) as *mut sde_wb_device);
    if (!(!(wb_dev).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid wb device\n\0".as_ptr()) as *const u8), ((b"sde_wb_unbind\0".as_ptr()) as *const u8), (928 as i32)) };
        return;
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"\n\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    mutex_lock((((&raw mut (*(wb_dev)).wb_lock)) as *mut mutex));
    (*(wb_dev)).drm_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    mutex_unlock((((&raw mut (*(wb_dev)).wb_lock)) as *mut mutex));
}

// source line 949
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_wb_drm_init(mut wb_dev: *mut sde_wb_device, mut encoder: *mut drm_encoder) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((((!(!(wb_dev).is_null()))) || ((!(!((*(wb_dev)).drm_dev).is_null()))))) || ((!(!(encoder).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_wb_drm_init\0".as_ptr()) as *const u8), (954 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"\n\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    mutex_lock((((&raw mut (*(wb_dev)).wb_lock)) as *mut mutex));
    if !((*((*(wb_dev)).drm_dev)).dev_private).is_null() {
        let mut r#priv: *mut msm_drm_private = (((*((*(wb_dev)).drm_dev)).dev_private) as *mut msm_drm_private);
        let mut sde_kms: *mut sde_kms = { {
}
((((((((*(r#priv)).kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
        if (((*(wb_dev)).index) < ((*((*(sde_kms)).catalog)).wb_count)) {
            (*(wb_dev)).wb_idx = ((*((((&raw mut (*((*(sde_kms)).catalog)).wb)) as *mut sde_wb_cfg)).wrapping_offset(((*(wb_dev)).index) as isize))).id;
            (*(wb_dev)).wb_cfg = (((((((&raw mut (*((*(sde_kms)).catalog)).wb)) as *mut sde_wb_cfg)).wrapping_offset(((*(wb_dev)).index) as isize))) as *mut sde_wb_cfg);
        }
    }
    (*(wb_dev)).drm_dev = (*(encoder)).dev;
    (*(wb_dev)).encoder = encoder;
    mutex_unlock((((&raw mut (*(wb_dev)).wb_lock)) as *mut mutex));
    return rc;
}

// source line 978
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_wb_drm_deinit(mut wb_dev: *mut sde_wb_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(wb_dev).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_wb_drm_deinit\0".as_ptr()) as *const u8), (983 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"\n\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    return rc;
}

// source line 996
unsafe extern "C" fn sde_wb_probe(mut pdev: *mut platform_device) -> i32 {
    let mut wb_dev: *mut sde_wb_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_wb_device);
    let mut ret: i32 = 0 as i32;
    wb_dev = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (112u64), (3264 as u32))) as *mut sde_wb_device);
    if (!(!(wb_dev).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"\n\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"cell-index\0".as_ptr()) as *const u8), (((&raw mut (*(wb_dev)).index)) as *mut u32));
    if (ret) != 0 {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"cell index not set, default to 0\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        (*(wb_dev)).index = (0 as u32);
    }
    (*(wb_dev)).name = ((of_get_property(((((*(pdev)).dev).of_node) as *const device_node), ((b"label\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const u8);
    if (!(!((*(wb_dev)).name).is_null())) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"label not set, default to unknown\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        (*(wb_dev)).name = ((b"unknown\0".as_ptr()) as *const u8);
    }
    (*(wb_dev)).wb_idx = (0 as u32);
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(wb_dev)).wb_lock)) as *mut mutex), ((b"&wb_dev->wb_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    platform_set_drvdata(pdev, ((wb_dev) as *mut core::ffi::c_void));
    mutex_lock((((&raw mut (sde_wb_list_lock))) as *mut mutex));
    list_add_tail((((&raw mut (*(wb_dev)).wb_list)) as *mut list_head), (((&raw mut (sde_wb_list))) as *mut list_head));
    mutex_unlock((((&raw mut (sde_wb_list_lock))) as *mut mutex));
    if (!((_sde_wb_dev_init(wb_dev)) != 0)) {
        ret = component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (sde_wb_comp_ops))) as *const component_ops));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] component add failed\n\0".as_ptr()) as *const u8), ((b"sde_wb_probe\0".as_ptr()) as *const u8), (1032 as i32)) };
        }
    }
    return ret;
}

// source line 1042
unsafe extern "C" fn sde_wb_remove(mut pdev: *mut platform_device) {
    let mut wb_dev: *mut sde_wb_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_wb_device);
    let mut curr: *mut sde_wb_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_wb_device);
    let mut next: *mut sde_wb_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_wb_device);
    wb_dev = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut sde_wb_device);
    if (!(!(wb_dev).is_null())) {
        return;
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"\n\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    _sde_wb_dev_deinit(wb_dev);
    mutex_lock((((&raw mut (sde_wb_list_lock))) as *mut mutex));
    {
        { { let __v: *mut sde_wb_device = { {
}
((((((((*((((&raw mut (sde_wb_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_wb_device) }; curr = __v; __v }; { let __v: *mut sde_wb_device = { {
}
(((((((((*(curr)).wb_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_wb_device) }; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut sde_wb_device = next; curr = __v; __v }; { let __v: *mut sde_wb_device = { {
}
(((((((((*(next)).wb_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_wb_device) }; next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(curr)).wb_list)) as *mut list_head)) as *const list_head), (((((&raw mut (sde_wb_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((curr) == (wb_dev)) {
                list_del((((&raw mut (*(wb_dev)).wb_list)) as *mut list_head));
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (sde_wb_list_lock))) as *mut mutex));
    kfree((((*(wb_dev)).modes) as *const core::ffi::c_void));
    mutex_destroy((((&raw mut (*(wb_dev)).wb_lock)) as *mut mutex));
    platform_set_drvdata(pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), ((wb_dev) as *const core::ffi::c_void));
}

// source line 1087
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
pub unsafe extern "C" fn sde_wb_register() {
    __platform_driver_register((((&raw mut (sde_wb_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"msm_drm\0".as_ptr()) as *const u8));
}

// source line 1092
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
pub unsafe extern "C" fn sde_wb_unregister() {
    platform_driver_unregister((((&raw mut (sde_wb_driver))) as *mut platform_driver));
}

