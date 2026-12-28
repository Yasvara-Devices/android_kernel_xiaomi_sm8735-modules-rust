// ===========================================================================
// LAYER 1: Module Core Logic — mi_disp_sysfs
// Source: qcom/opensource/display-drivers/msm/mi_disp/mi_disp_sysfs.c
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
    pub static mut dev_attr_disp_param: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"disp_param\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(disp_param_show);
__init.store = Some(disp_param_store);
__init } };
    pub static mut dev_attr_mipi_rw: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"mipi_rw\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(mipi_rw_show);
__init.store = Some(mipi_rw_store);
__init } };
    pub static mut dev_attr_panel_info: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"panel_info\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(panel_info_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_panel_build_id: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"panel_build_id\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(panel_build_id_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_wp_info: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"wp_info\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(wp_info_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_dynamic_fps: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"dynamic_fps\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(dynamic_fps_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_doze_brightness: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"doze_brightness\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(doze_brightness_show);
__init.store = Some(doze_brightness_store);
__init } };
    pub static mut dev_attr_brightness_clone: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"brightness_clone\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(brightness_clone_show);
__init.store = Some(brightness_clone_store);
__init } };
    pub static mut dev_attr_max_brightness_clone: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"max_brightness_clone\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(max_brightness_clone_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_hw_vsync_info: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"hw_vsync_info\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(hw_vsync_info_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_cell_id: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"cell_id\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(cell_id_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_disp_count: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"disp_count\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(disp_count_show);
__init.store = Some(disp_count_store);
__init } };
    pub static mut dev_attr_flatmode_check: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"flatmode_check\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(flatmode_check_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_fullscreen_aod_status: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"fullscreen_aod_status\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(fullscreen_aod_status_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut disp_feature_attrs: [*mut attribute; 15] = unsafe { { let mut __init: [*mut attribute; 15] = core::mem::zeroed();
__init[0] = (((&raw mut (dev_attr_disp_param).attr)) as *mut attribute);
__init[1] = (((&raw mut (dev_attr_mipi_rw).attr)) as *mut attribute);
__init[2] = (((&raw mut (dev_attr_panel_info).attr)) as *mut attribute);
__init[3] = (((&raw mut (dev_attr_panel_build_id).attr)) as *mut attribute);
__init[4] = (((&raw mut (dev_attr_wp_info).attr)) as *mut attribute);
__init[5] = (((&raw mut (dev_attr_dynamic_fps).attr)) as *mut attribute);
__init[6] = (((&raw mut (dev_attr_doze_brightness).attr)) as *mut attribute);
__init[7] = (((&raw mut (dev_attr_brightness_clone).attr)) as *mut attribute);
__init[8] = (((&raw mut (dev_attr_max_brightness_clone).attr)) as *mut attribute);
__init[9] = (((&raw mut (dev_attr_hw_vsync_info).attr)) as *mut attribute);
__init[10] = (((&raw mut (dev_attr_cell_id).attr)) as *mut attribute);
__init[11] = (((&raw mut (dev_attr_disp_count).attr)) as *mut attribute);
__init[12] = (((&raw mut (dev_attr_flatmode_check).attr)) as *mut attribute);
__init[13] = (((&raw mut (dev_attr_fullscreen_aod_status).attr)) as *mut attribute);
__init[14] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut attribute);
__init } };
    pub static disp_feature_group: attribute_group = unsafe { { let mut __init: attribute_group = core::mem::zeroed();
__init.attrs = (((&raw mut (disp_feature_attrs))) as *mut *mut attribute);
__init } };
    pub static mut disp_feature_groups: [*const attribute_group; 2] = unsafe { { let mut __init: [*const attribute_group; 2] = core::mem::zeroed();
__init[0] = (((&raw const (disp_feature_group))) as *const attribute_group);
__init[1] = (core::ptr::null_mut::<core::ffi::c_void>() as *const attribute_group);
__init } };
}
use __globals::dev_attr_disp_param;
use __globals::dev_attr_mipi_rw;
use __globals::dev_attr_panel_info;
use __globals::dev_attr_panel_build_id;
use __globals::dev_attr_wp_info;
use __globals::dev_attr_dynamic_fps;
use __globals::dev_attr_doze_brightness;
use __globals::dev_attr_brightness_clone;
use __globals::dev_attr_max_brightness_clone;
use __globals::dev_attr_hw_vsync_info;
use __globals::dev_attr_cell_id;
use __globals::dev_attr_disp_count;
use __globals::dev_attr_flatmode_check;
use __globals::dev_attr_fullscreen_aod_status;
use __globals::disp_feature_attrs;
use __globals::disp_feature_group;
use __globals::disp_feature_groups;

// source line 22
unsafe extern "C" fn disp_param_store(mut device: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut dd_ptr: *mut disp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_display);
    let mut ctl: disp_feature_ctl = core::mem::zeroed::<disp_feature_ctl>();
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut input_copy: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut input_dup: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut delim: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut tmp_data: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    '__lbl_exit: {
        '__lbl_exit_free: {
            dd_ptr = ((dev_get_drvdata(((device) as *const device))) as *mut disp_display);
            input_dup = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            delim = ((b" \0".as_ptr()) as *const u8);
            tmp_data = (0 as u32);
            ret = (0 as i32);
            memset((((((&raw mut (ctl))) as *mut disp_feature_ctl)) as *mut core::ffi::c_void), (0 as i32), (40u64));
            input_copy = kstrdup(buf, (3264 as u32));
            if (!(!(input_copy).is_null())) {
                { {
}
_printk(((b"\x013mi_disp_sysfs:[%s:%d] can not allocate memory\n\0".as_ptr()) as *const u8), ((b"disp_param_store\0".as_ptr()) as *const u8), (37 as i32)) };
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_exit;
            }
            input_dup = input_copy;
            input_copy = strim(input_copy);
            token = strsep((((&raw mut (input_copy))) as *mut *mut u8), delim);
            if !(token).is_null() {
                ret = kstrtoint(((token) as *const u8), (((10 as i32)) as u32), (((((&raw mut (tmp_data))) as *mut u32)) as *mut i32));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013mi_disp_sysfs:[%s:%d] input buffer conversion failed\n\0".as_ptr()) as *const u8), ((b"disp_param_store\0".as_ptr()) as *const u8), (49 as i32)) };
                    ret = ((11 as i32)).wrapping_neg();
                    break '__lbl_exit_free;
                }
                if (is_support_disp_feature_id(tmp_data)) != 0 {
                    (ctl).feature_id = tmp_data;
                } else {
                    { {
}
_printk(((b"\x013mi_disp_sysfs:[%s:%d] unsupported disp feature id\n\0".as_ptr()) as *const u8), ((b"disp_param_store\0".as_ptr()) as *const u8), (56 as i32)) };
                    ret = ((11 as i32)).wrapping_neg();
                    break '__lbl_exit_free;
                }
            }
            if !(input_copy).is_null() {
                input_copy = skip_spaces(((input_copy) as *const u8));
            } else {
                { {
}
_printk(((b"\x013mi_disp_sysfs:[%s:%d] please check the number of parameters\n\0".as_ptr()) as *const u8), ((b"disp_param_store\0".as_ptr()) as *const u8), (65 as i32)) };
                ret = ((11 as i32)).wrapping_neg();
                break '__lbl_exit_free;
            }
            ret = kstrtoint(((input_copy) as *const u8), (((10 as i32)) as u32), (((((&raw mut (tmp_data))) as *mut u32)) as *mut i32));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013mi_disp_sysfs:[%s:%d] input buffer conversion failed\n\0".as_ptr()) as *const u8), ((b"disp_param_store\0".as_ptr()) as *const u8), (71 as i32)) };
                ret = ((11 as i32)).wrapping_neg();
                break '__lbl_exit_free;
            }
            (ctl).feature_val = ((tmp_data) as i32);
            if (((*(dd_ptr)).intf_type) == ((0 as i32))) {
                ret = mi_dsi_display_set_disp_param((*(dd_ptr)).display, (((&raw mut (ctl))) as *mut disp_feature_ctl));
            } else {
                { {
}
_printk(((b"\x013mi_disp_sysfs:[%s:%d] Unsupported display(%s intf)\n\0".as_ptr()) as *const u8), ((b"disp_param_store\0".as_ptr()) as *const u8), (81 as i32), get_disp_intf_type_name((*(dd_ptr)).intf_type)) };
                ret = ((22 as i32)).wrapping_neg();
            }
        } // label: exit_free
        kfree(((input_dup) as *const core::ffi::c_void));
    } // label: exit
    return (((if (ret) != 0 { ((ret) as u64) } else { count })) as i64);
    0 as i64
}

// source line 91
unsafe extern "C" fn disp_param_show(mut device: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut dd_ptr: *mut disp_display = ((dev_get_drvdata(((device) as *const device))) as *mut disp_display);
    let mut ret: i32 = (0 as i32);
    if (((*(dd_ptr)).intf_type) == ((0 as i32))) {
        ret = ((mi_dsi_display_show_disp_param((*(dd_ptr)).display, buf, (4096 as u64))) as i32);
    } else {
        snprintf(buf, (4096 as u64), ((b"Unsupported display(%s intf)\n\0".as_ptr()) as *const u8), get_disp_intf_type_name((*(dd_ptr)).intf_type));
        ret = ((22 as i32)).wrapping_neg();
    }
    return ((ret) as i64);
}

// source line 109
unsafe extern "C" fn mipi_rw_store(mut device: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut dd_ptr: *mut disp_display = ((dev_get_drvdata(((device) as *const device))) as *mut disp_display);
    let mut ret: i32 = (0 as i32);
    if (((*(dd_ptr)).intf_type) == ((0 as i32))) {
        ret = mi_dsi_display_set_mipi_rw((*(dd_ptr)).display, ((buf) as *mut u8));
    } else {
        { {
}
_printk(((b"\x013mi_disp_sysfs:[%s:%d] Unsupported display(%s intf)\n\0".as_ptr()) as *const u8), ((b"mipi_rw_store\0".as_ptr()) as *const u8), (120 as i32), get_disp_intf_type_name((*(dd_ptr)).intf_type)) };
        ret = ((22 as i32)).wrapping_neg();
    }
    return (((if (ret) != 0 { ((ret) as u64) } else { count })) as i64);
}

// source line 127
unsafe extern "C" fn mipi_rw_show(mut device: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut dd_ptr: *mut disp_display = ((dev_get_drvdata(((device) as *const device))) as *mut disp_display);
    let mut ret: i32 = (0 as i32);
    if (((*(dd_ptr)).intf_type) == ((0 as i32))) {
        ret = ((mi_dsi_display_show_mipi_rw((*(dd_ptr)).display, buf, (4096 as u64))) as i32);
    } else {
        snprintf(buf, (4096 as u64), ((b"Unsupported display(%s intf)\n\0".as_ptr()) as *const u8), get_disp_intf_type_name((*(dd_ptr)).intf_type));
        ret = ((22 as i32)).wrapping_neg();
    }
    return ((ret) as i64);
}

// source line 145
unsafe extern "C" fn panel_info_show(mut device: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut dd_ptr: *mut disp_display = ((dev_get_drvdata(((device) as *const device))) as *mut disp_display);
    let mut ret: i32 = (0 as i32);
    if (((*(dd_ptr)).intf_type) == ((0 as i32))) {
        ret = ((mi_dsi_display_read_panel_info((*(dd_ptr)).display, buf, (4096 as u64))) as i32);
    } else {
        snprintf(buf, (4096 as u64), ((b"Unsupported display(%s intf)\n\0".as_ptr()) as *const u8), get_disp_intf_type_name((*(dd_ptr)).intf_type));
        ret = ((22 as i32)).wrapping_neg();
    }
    return ((ret) as i64);
}

// source line 163
unsafe extern "C" fn panel_build_id_show(mut device: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut dd_ptr: *mut disp_display = ((dev_get_drvdata(((device) as *const device))) as *mut disp_display);
    let mut ret: i32 = (0 as i32);
    if (((*(dd_ptr)).intf_type) == ((0 as i32))) {
        ret = ((mi_dsi_display_read_panel_build_id_info((*(dd_ptr)).display, buf, (4096 as u64))) as i32);
    } else {
        snprintf(buf, (4096 as u64), ((b"Unsupported display(%s intf)\n\0".as_ptr()) as *const u8), get_disp_intf_type_name((*(dd_ptr)).intf_type));
        ret = ((22 as i32)).wrapping_neg();
    }
    return ((ret) as i64);
}

// source line 181
unsafe extern "C" fn wp_info_show(mut device: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut dd_ptr: *mut disp_display = ((dev_get_drvdata(((device) as *const device))) as *mut disp_display);
    let mut ret: i32 = (0 as i32);
    if (((*(dd_ptr)).intf_type) == ((0 as i32))) {
        ret = ((mi_dsi_display_read_wp_info((*(dd_ptr)).display, buf, (4096 as u64))) as i32);
    } else {
        snprintf(buf, (4096 as u64), ((b"Unsupported display(%s intf)\n\0".as_ptr()) as *const u8), get_disp_intf_type_name((*(dd_ptr)).intf_type));
        ret = ((22 as i32)).wrapping_neg();
    }
    return ((ret) as i64);
}

// source line 199
unsafe extern "C" fn dynamic_fps_show(mut device: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut dd_ptr: *mut disp_display = ((dev_get_drvdata(((device) as *const device))) as *mut disp_display);
    let mut fps_info: disp_fps_info = core::mem::zeroed::<disp_fps_info>();
    let mut rc: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    if (((*(dd_ptr)).intf_type) == ((0 as i32))) {
        rc = mi_dsi_display_get_fps((*(dd_ptr)).display, (((&raw mut (fps_info))) as *mut disp_fps_info));
        if (rc) != 0 {
            snprintf(buf, (4096 as u64), ((b"%s\n\0".as_ptr()) as *const u8), ((b"null\0".as_ptr()) as *mut u8));
            ret = ((22 as i32)).wrapping_neg();
        } else {
            ret = snprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), (fps_info).fps);
        }
    } else {
        snprintf(buf, (4096 as u64), ((b"Unsupported display(%s intf)\n\0".as_ptr()) as *const u8), get_disp_intf_type_name((*(dd_ptr)).intf_type));
        ret = ((22 as i32)).wrapping_neg();
    }
    return ((ret) as i64);
}

// source line 224
unsafe extern "C" fn doze_brightness_store(mut device: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut dd_ptr: *mut disp_display = ((dev_get_drvdata(((device) as *const device))) as *mut disp_display);
    let mut doze_brightness: u32 = 0 as u32;
    let mut ret: i32 = (0 as i32);
    if (((*(dd_ptr)).intf_type) == ((0 as i32))) {
        ret = kstrtoint(buf, (0 as u32), (((((&raw mut (doze_brightness))) as *mut u32)) as *mut i32));
        if (ret) != 0 {
            return ((ret) as i64);
        }
        ret = mi_dsi_display_set_doze_brightness((*(dd_ptr)).display, doze_brightness);
    } else {
        { {
}
_printk(((b"\x013mi_disp_sysfs:[%s:%d] Unsupported display(%s intf)\n\0".as_ptr()) as *const u8), ((b"doze_brightness_store\0".as_ptr()) as *const u8), (240 as i32), get_disp_intf_type_name((*(dd_ptr)).intf_type)) };
        ret = ((22 as i32)).wrapping_neg();
    }
    return (((if (ret) != 0 { ((ret) as u64) } else { count })) as i64);
}

// source line 247
unsafe extern "C" fn doze_brightness_show(mut device: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut dd_ptr: *mut disp_display = ((dev_get_drvdata(((device) as *const device))) as *mut disp_display);
    let mut doze_brightness: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    if (((*(dd_ptr)).intf_type) == ((0 as i32))) {
        rc = mi_dsi_display_get_doze_brightness((*(dd_ptr)).display, (((&raw mut (doze_brightness))) as *mut u32));
        if (rc) != 0 {
            snprintf(buf, (4096 as u64), ((b"%s\n\0".as_ptr()) as *const u8), ((b"null\0".as_ptr()) as *mut u8));
            ret = ((22 as i32)).wrapping_neg();
        } else {
            ret = snprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), doze_brightness);
        }
    } else {
        snprintf(buf, (4096 as u64), ((b"Unsupported display(%s intf)\n\0".as_ptr()) as *const u8), get_disp_intf_type_name((*(dd_ptr)).intf_type));
        ret = ((22 as i32)).wrapping_neg();
    }
    return ((ret) as i64);
}

// source line 273
unsafe extern "C" fn brightness_clone_store(mut device: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut dd_ptr: *mut disp_display = ((dev_get_drvdata(((device) as *const device))) as *mut disp_display);
    let mut brightness: u64 = 0 as u64;
    let mut ret: i32 = (0 as i32);
    if (((*(dd_ptr)).intf_type) == ((0 as i32))) {
        ret = kstrtoul(buf, (0 as u32), (((&raw mut (brightness))) as *mut u64));
        if (ret) != 0 {
            return ((ret) as i64);
        }
        ret = mi_dsi_display_set_brightness_clone((*(dd_ptr)).display, ((brightness) as u32));
    } else {
        { {
}
_printk(((b"\x013mi_disp_sysfs:[%s:%d] Unsupported display(%s intf)\n\0".as_ptr()) as *const u8), ((b"brightness_clone_store\0".as_ptr()) as *const u8), (289 as i32), get_disp_intf_type_name((*(dd_ptr)).intf_type)) };
        ret = ((22 as i32)).wrapping_neg();
    }
    return (((if (ret) != 0 { ((ret) as u64) } else { count })) as i64);
}

// source line 296
unsafe extern "C" fn brightness_clone_show(mut device: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut dd_ptr: *mut disp_display = ((dev_get_drvdata(((device) as *const device))) as *mut disp_display);
    let mut brightness_clone: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    if (((*(dd_ptr)).intf_type) == ((0 as i32))) {
        rc = mi_dsi_display_get_brightness_clone((*(dd_ptr)).display, (((((&raw mut (brightness_clone))) as *mut i32)) as *mut u32));
        if (rc) != 0 {
            snprintf(buf, (4096 as u64), ((b"%s\n\0".as_ptr()) as *const u8), ((b"null\0".as_ptr()) as *mut u8));
            ret = ((22 as i32)).wrapping_neg();
        } else {
            ret = snprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), brightness_clone);
        }
    } else {
        snprintf(buf, (4096 as u64), ((b"Unsupported display(%s intf)\n\0".as_ptr()) as *const u8), get_disp_intf_type_name((*(dd_ptr)).intf_type));
        ret = ((22 as i32)).wrapping_neg();
    }
    return ((ret) as i64);
}

// source line 323
unsafe extern "C" fn max_brightness_clone_show(mut device: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut dd_ptr: *mut disp_display = ((dev_get_drvdata(((device) as *const device))) as *mut disp_display);
    let mut max_brightness_clone: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    if (((*(dd_ptr)).intf_type) == ((0 as i32))) {
        rc = mi_dsi_display_get_max_brightness_clone((*(dd_ptr)).display, (((((&raw mut (max_brightness_clone))) as *mut i32)) as *mut u32));
        if (rc) != 0 {
            snprintf(buf, (4096 as u64), ((b"%s\n\0".as_ptr()) as *const u8), ((b"null\0".as_ptr()) as *mut u8));
            ret = ((22 as i32)).wrapping_neg();
        } else {
            ret = snprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), max_brightness_clone);
        }
    } else {
        snprintf(buf, (4096 as u64), ((b"Unsupported display(%s intf)\n\0".as_ptr()) as *const u8), get_disp_intf_type_name((*(dd_ptr)).intf_type));
        ret = ((22 as i32)).wrapping_neg();
    }
    return ((ret) as i64);
}

// source line 351
unsafe extern "C" fn hw_vsync_info_show(mut device: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut dd_ptr: *mut disp_display = ((dev_get_drvdata(((device) as *const device))) as *mut disp_display);
    let mut ret: i32 = (0 as i32);
    if (((*(dd_ptr)).intf_type) == ((0 as i32))) {
        ret = ((mi_dsi_display_get_hw_vsync_info((*(dd_ptr)).display, buf, (4096 as u64))) as i32);
    } else {
        snprintf(buf, (4096 as u64), ((b"Unsupported display(%s intf)\n\0".as_ptr()) as *const u8), get_disp_intf_type_name((*(dd_ptr)).intf_type));
        ret = ((22 as i32)).wrapping_neg();
    }
    return ((ret) as i64);
}

// source line 369
unsafe extern "C" fn cell_id_show(mut device: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut dd_ptr: *mut disp_display = ((dev_get_drvdata(((device) as *const device))) as *mut disp_display);
    let mut ret: i32 = (0 as i32);
    if (((*(dd_ptr)).intf_type) == ((0 as i32))) {
        ret = ((mi_dsi_display_read_cell_id((*(dd_ptr)).display, buf, (4096 as u64))) as i32);
    } else {
        snprintf(buf, (4096 as u64), ((b"Unsupported display(%s intf)\n\0".as_ptr()) as *const u8), get_disp_intf_type_name((*(dd_ptr)).intf_type));
        ret = ((22 as i32)).wrapping_neg();
    }
    return ((ret) as i64);
}

// source line 387
unsafe extern "C" fn disp_count_store(mut device: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut dd_ptr: *mut disp_display = ((dev_get_drvdata(((device) as *const device))) as *mut disp_display);
    let mut ret: i32 = (0 as i32);
    if (((*(dd_ptr)).intf_type) == ((0 as i32))) {
        return ((mi_dsi_display_set_disp_count((*(dd_ptr)).display, ((buf) as *mut u8))) as i64);
    } else {
        { {
}
_printk(((b"\x013mi_disp_sysfs:[%s:%d] Unsupported display(%s intf)\n\0".as_ptr()) as *const u8), ((b"disp_count_store\0".as_ptr()) as *const u8), (399 as i32), get_disp_intf_type_name((*(dd_ptr)).intf_type)) };
        ret = ((22 as i32)).wrapping_neg();
    }
    return (((if (ret) != 0 { ((ret) as u64) } else { count })) as i64);
}

// source line 406
unsafe extern "C" fn disp_count_show(mut device: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut dd_ptr: *mut disp_display = ((dev_get_drvdata(((device) as *const device))) as *mut disp_display);
    return ((snprintf(buf, (4096 as u64), ((b"Unsupported display(%s intf)\n\0".as_ptr()) as *const u8), get_disp_intf_type_name((*(dd_ptr)).intf_type))) as i64);
}

// source line 415
unsafe extern "C" fn flatmode_check_show(mut device: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut dd_ptr: *mut disp_display = ((dev_get_drvdata(((device) as *const device))) as *mut disp_display);
    let mut status: bool = ((0 as i32)) != 0;
    if (((*(dd_ptr)).intf_type) != ((0 as i32))) {
        return ((snprintf(buf, (4096 as u64), ((b"Unsupported display(%s intf)\n\0".as_ptr()) as *const u8), get_disp_intf_type_name((*(dd_ptr)).intf_type))) as i64);
    }
    mi_dsi_display_check_flatmode_status((*(dd_ptr)).display, (((&raw mut (status))) as *mut bool));
    return ((snprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), ((status) as i32))) as i64);
}

// source line 430
unsafe extern "C" fn fullscreen_aod_status_show(mut device: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut dd_ptr: *mut disp_display = ((dev_get_drvdata(((device) as *const device))) as *mut disp_display);
    if (((*(dd_ptr)).intf_type) == ((0 as i32))) {
        return ((mi_dsi_display_get_fullscreen_aod_status((*(dd_ptr)).display, buf, (4096 as u64))) as i64);
    } else {
        return ((snprintf(buf, (4096 as u64), ((b"Unsupported display(%s intf)\n\0".as_ptr()) as *const u8), get_disp_intf_type_name((*(dd_ptr)).intf_type))) as i64);
    }
    0 as i64
}

// source line 486
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_disp_create_device_attributes(mut dev: *mut device) -> i32 {
    return sysfs_create_groups((((&raw mut (*(dev)).kobj)) as *mut kobject), (((((&raw mut (disp_feature_groups))) as *mut *const attribute_group)) as *const *const attribute_group));
}

// source line 491
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_disp_remove_device_attributes(mut dev: *mut device) {
    sysfs_remove_groups((((&raw mut (*(dev)).kobj)) as *mut kobject), (((((&raw mut (disp_feature_groups))) as *mut *const attribute_group)) as *const *const attribute_group));
}

