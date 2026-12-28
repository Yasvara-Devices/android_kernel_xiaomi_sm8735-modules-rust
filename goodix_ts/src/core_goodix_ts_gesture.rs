// ===========================================================================
// LAYER 1: Module Core Logic — goodix_ts_gesture
// Source: qcom/opensource/touch-drivers/goodix_berlin_driver/goodix_ts_gesture.c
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
    pub static mut gsx_gesture: *mut gesture_module = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gesture_module);
    pub static mut module_initialized: bool = false;
    #[unsafe(no_mangle)]
    pub static gesture_attrs: [goodix_ext_attribute; 3] = unsafe { { let mut __init: [goodix_ext_attribute; 3] = core::mem::zeroed();
__init[0].attr.name = ((b"double_en\0".as_ptr()) as *const u8);
__init[0].attr.mode = (((436 as i32)) as u16);
__init[0].show = Some(gsx_double_type_show);
__init[0].store = Some(gsx_double_type_store);
__init[1].attr.name = ((b"single_en\0".as_ptr()) as *const u8);
__init[1].attr.mode = (((436 as i32)) as u16);
__init[1].show = Some(gsx_single_type_show);
__init[1].store = Some(gsx_single_type_store);
__init[2].attr.name = ((b"fod_en\0".as_ptr()) as *const u8);
__init[2].attr.mode = (((436 as i32)) as u16);
__init[2].show = Some(gsx_fod_type_show);
__init[2].store = Some(gsx_fod_type_store);
__init } };
    pub static mut gsx_gesture_funcs: goodix_ext_module_funcs = unsafe { { let mut __init: goodix_ext_module_funcs = core::mem::zeroed();
__init.irq_event = Some(gsx_gesture_ist);
__init.init = Some(gsx_gesture_init);
__init.exit = Some(gsx_gesture_exit);
__init.before_suspend = Some(gsx_gesture_before_suspend);
__init.before_resume = Some(gsx_gesture_before_resume);
__init } };
}
use __globals::gsx_gesture;
use __globals::module_initialized;
pub use __globals::gesture_attrs;
use __globals::gsx_gesture_funcs;

// source line 54
unsafe extern "C" fn gsx_double_type_show(mut module: *mut goodix_ext_module, mut buf: *mut u8) -> i64 {
    let mut gsx: *mut gesture_module = (((*(module)).priv_data) as *mut gesture_module);
    let mut r#type: u8 = (*((*(gsx)).ts_core)).gesture_type;
    if (!(!(gsx).is_null())) {
        return ((((5 as i32)).wrapping_neg()) as i64);
    }
    if ((atomic_read((((((&raw mut (*(gsx)).registered)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] gesture module is not registered\n\0".as_ptr()) as *const u8), ((b"gsx_double_type_show\0".as_ptr()) as *const u8), (64 as i32)) };
        return (0 as i64);
    }
    return ((scnprintf(buf, (4096 as u64), ((b"%s\n\0".as_ptr()) as *const u8), (if (((((r#type) as i32)) & ((2 as i32)))) != 0 { ((b"enable\0".as_ptr()) as *mut u8) } else { ((b"disable\0".as_ptr()) as *mut u8) }))) as i64);
}

// source line 72
unsafe extern "C" fn gsx_double_type_store(mut module: *mut goodix_ext_module, mut buf: *const u8, mut count: u64) -> i64 {
    let mut gsx: *mut gesture_module = (((*(module)).priv_data) as *mut gesture_module);
    if (!(!(gsx).is_null())) {
        return ((((5 as i32)).wrapping_neg()) as i64);
    }
    if ((atomic_read((((((&raw mut (*(gsx)).registered)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] gesture module is not registered\n\0".as_ptr()) as *const u8), ((b"gsx_double_type_store\0".as_ptr()) as *const u8), (81 as i32)) };
        return (0 as i64);
    }
    if (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((49 as i32))) {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] enable double tap\n\0".as_ptr()) as *const u8), ((b"gsx_double_type_store\0".as_ptr()) as *const u8), (86 as i32)) };
        { let __lp = ((&raw mut (*((*(gsx)).ts_core)).gesture_type)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u8))); *__lp = __nv; __nv };
    } else {
        if (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((48 as i32))) {
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] disable double tap\n\0".as_ptr()) as *const u8), ((b"gsx_double_type_store\0".as_ptr()) as *const u8), (89 as i32)) };
            { let __lp = ((&raw mut (*((*(gsx)).ts_core)).gesture_type)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((2 as i32)))) as u8))); *__lp = __nv; __nv };
        } else {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] invalid cmd[%d]\n\0".as_ptr()) as *const u8), ((b"gsx_double_type_store\0".as_ptr()) as *const u8), (92 as i32), (((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) };
        }
    }
    return ((count) as i64);
}

// source line 97
unsafe extern "C" fn gsx_single_type_show(mut module: *mut goodix_ext_module, mut buf: *mut u8) -> i64 {
    let mut gsx: *mut gesture_module = (((*(module)).priv_data) as *mut gesture_module);
    let mut r#type: u8 = (*((*(gsx)).ts_core)).gesture_type;
    if (!(!(gsx).is_null())) {
        return ((((5 as i32)).wrapping_neg()) as i64);
    }
    if ((atomic_read((((((&raw mut (*(gsx)).registered)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] gesture module is not registered\n\0".as_ptr()) as *const u8), ((b"gsx_single_type_show\0".as_ptr()) as *const u8), (107 as i32)) };
        return (0 as i64);
    }
    return ((scnprintf(buf, (4096 as u64), ((b"%s\n\0".as_ptr()) as *const u8), (if (((((r#type) as i32)) & ((1 as i32)))) != 0 { ((b"enable\0".as_ptr()) as *mut u8) } else { ((b"disable\0".as_ptr()) as *mut u8) }))) as i64);
}

// source line 115
unsafe extern "C" fn gsx_single_type_store(mut module: *mut goodix_ext_module, mut buf: *const u8, mut count: u64) -> i64 {
    let mut gsx: *mut gesture_module = (((*(module)).priv_data) as *mut gesture_module);
    if (!(!(gsx).is_null())) {
        return ((((5 as i32)).wrapping_neg()) as i64);
    }
    if ((atomic_read((((((&raw mut (*(gsx)).registered)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] gesture module is not registered\n\0".as_ptr()) as *const u8), ((b"gsx_single_type_store\0".as_ptr()) as *const u8), (124 as i32)) };
        return (0 as i64);
    }
    if (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((49 as i32))) {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] enable single tap\n\0".as_ptr()) as *const u8), ((b"gsx_single_type_store\0".as_ptr()) as *const u8), (129 as i32)) };
        { let __lp = ((&raw mut (*((*(gsx)).ts_core)).gesture_type)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u8))); *__lp = __nv; __nv };
    } else {
        if (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((48 as i32))) {
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] disable single tap\n\0".as_ptr()) as *const u8), ((b"gsx_single_type_store\0".as_ptr()) as *const u8), (132 as i32)) };
            { let __lp = ((&raw mut (*((*(gsx)).ts_core)).gesture_type)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((1 as i32)))) as u8))); *__lp = __nv; __nv };
        } else {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] invalid cmd[%d]\n\0".as_ptr()) as *const u8), ((b"gsx_single_type_store\0".as_ptr()) as *const u8), (135 as i32), (((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) };
        }
    }
    return ((count) as i64);
}

// source line 140
unsafe extern "C" fn gsx_fod_type_show(mut module: *mut goodix_ext_module, mut buf: *mut u8) -> i64 {
    let mut gsx: *mut gesture_module = (((*(module)).priv_data) as *mut gesture_module);
    let mut r#type: u8 = (*((*(gsx)).ts_core)).gesture_type;
    if (!(!(gsx).is_null())) {
        return ((((5 as i32)).wrapping_neg()) as i64);
    }
    if ((atomic_read((((((&raw mut (*(gsx)).registered)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] gesture module is not registered\n\0".as_ptr()) as *const u8), ((b"gsx_fod_type_show\0".as_ptr()) as *const u8), (150 as i32)) };
        return (0 as i64);
    }
    return ((scnprintf(buf, (4096 as u64), ((b"%s\n\0".as_ptr()) as *const u8), (if (((((r#type) as i32)) & ((4 as i32)))) != 0 { ((b"enable\0".as_ptr()) as *mut u8) } else { ((b"disable\0".as_ptr()) as *mut u8) }))) as i64);
}

// source line 158
unsafe extern "C" fn gsx_fod_type_store(mut module: *mut goodix_ext_module, mut buf: *const u8, mut count: u64) -> i64 {
    let mut gsx: *mut gesture_module = (((*(module)).priv_data) as *mut gesture_module);
    if (!(!(gsx).is_null())) {
        return ((((5 as i32)).wrapping_neg()) as i64);
    }
    if ((atomic_read((((((&raw mut (*(gsx)).registered)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] gesture module is not registered\n\0".as_ptr()) as *const u8), ((b"gsx_fod_type_store\0".as_ptr()) as *const u8), (167 as i32)) };
        return (0 as i64);
    }
    if (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((49 as i32))) {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] enable fod\n\0".as_ptr()) as *const u8), ((b"gsx_fod_type_store\0".as_ptr()) as *const u8), (172 as i32)) };
        { let __lp = ((&raw mut (*((*(gsx)).ts_core)).gesture_type)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u8))); *__lp = __nv; __nv };
    } else {
        if (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((48 as i32))) {
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] disable fod\n\0".as_ptr()) as *const u8), ((b"gsx_fod_type_store\0".as_ptr()) as *const u8), (175 as i32)) };
            { let __lp = ((&raw mut (*((*(gsx)).ts_core)).gesture_type)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((4 as i32)))) as u8))); *__lp = __nv; __nv };
        } else {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] invalid cmd[%d]\n\0".as_ptr()) as *const u8), ((b"gsx_fod_type_store\0".as_ptr()) as *const u8), (178 as i32), (((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) };
        }
    }
    return ((count) as i64);
}

// source line 193
unsafe extern "C" fn gsx_gesture_init(mut cd: *mut goodix_ts_core, mut module: *mut goodix_ext_module) -> i32 {
    let mut gsx: *mut gesture_module = (((*(module)).priv_data) as *mut gesture_module);
    if (((!(!(cd).is_null()))) || ((!(((*((*(cd)).hw_ops)).gesture).is_some())))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] gesture unsupported\n\0".as_ptr()) as *const u8), ((b"gsx_gesture_init\0".as_ptr()) as *const u8), (199 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    (*(gsx)).ts_core = cd;
    (*((*(gsx)).ts_core)).gesture_type = (0 as u8);
    atomic_set((((&raw mut (*(gsx)).registered)) as *mut atomic_t), (1 as i32));
    return (0 as i32);
}

// source line 210
unsafe extern "C" fn gsx_gesture_exit(mut cd: *mut goodix_ts_core, mut module: *mut goodix_ext_module) -> i32 {
    let mut gsx: *mut gesture_module = (((*(module)).priv_data) as *mut gesture_module);
    if (((!(!(cd).is_null()))) || ((!(((*((*(cd)).hw_ops)).gesture).is_some())))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] gesture unsupported\n\0".as_ptr()) as *const u8), ((b"gsx_gesture_exit\0".as_ptr()) as *const u8), (216 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    atomic_set((((&raw mut (*(gsx)).registered)) as *mut atomic_t), (0 as i32));
    return (0 as i32);
}

// source line 234
unsafe extern "C" fn gsx_gesture_ist(mut cd: *mut goodix_ts_core, mut module: *mut goodix_ext_module) -> i32 {
    let mut hw_ops: *mut goodix_ts_hw_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ts_hw_ops);
    let mut gs_event: goodix_ts_event = core::mem::zeroed::<goodix_ts_event>();
    let mut fodx: i32 = 0 as i32;
    let mut fody: i32 = 0 as i32;
    let mut overlay_area: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    '__lbl_re_send_ges_cmd: {
        hw_ops = (*(cd)).hw_ops;
        gs_event = { let mut __init: goodix_ts_event = core::mem::zeroed();
__init.event_type = (0 as u32);
__init };
        if ((((atomic_read((((((&raw mut (*(cd)).suspended)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32)))) || ((((((*(cd)).gesture_type) as i32)) == ((0 as i32))))) {
            return (0 as i32);
        }
        ret = (((*(hw_ops)).event_handler).unwrap_unchecked())(cd, (((&raw mut (gs_event))) as *mut goodix_ts_event));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed get gesture data\n\0".as_ptr()) as *const u8), ((b"gsx_gesture_ist\0".as_ptr()) as *const u8), (247 as i32)) };
            break '__lbl_re_send_ges_cmd;
        }
        if (!(((((gs_event).event_type) & ((((8 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] invalid event type: 0x%x\n\0".as_ptr()) as *const u8), ((b"gsx_gesture_ist\0".as_ptr()) as *const u8), (253 as i32), ((*(cd)).ts_event).event_type) };
            break '__lbl_re_send_ges_cmd;
        }
        match (((((gs_event).gesture_type) as i32)) as i128) {
            76 => '__kf_sw_1: {
                if ((((((*(cd)).gesture_type) as i32)) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] get SINGLE-TAP gesture\n\0".as_ptr()) as *const u8), ((b"gsx_gesture_ist\0".as_ptr()) as *const u8), (260 as i32)) };
                    input_report_key((*(cd)).input_dev, (((143 as i32)) as u32), (1 as i32));
                    input_sync((*(cd)).input_dev);
                    input_report_key((*(cd)).input_dev, (((143 as i32)) as u32), (0 as i32));
                    input_sync((*(cd)).input_dev);
                } else {
                    {
                        if debug_log_flag {
                            { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] not enable SINGLE-TAP\n\0".as_ptr()) as *const u8), ((b"gsx_gesture_ist\0".as_ptr()) as *const u8), (268 as i32)) };
                        }
                    }
                }
                break '__kf_sw_1;
            },
            204 => '__kf_sw_1: {
                if ((((((*(cd)).gesture_type) as i32)) & ((2 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] get DOUBLE-TAP gesture\n\0".as_ptr()) as *const u8), ((b"gsx_gesture_ist\0".as_ptr()) as *const u8), (273 as i32)) };
                    input_report_key((*(cd)).input_dev, (((143 as i32)) as u32), (1 as i32));
                    input_sync((*(cd)).input_dev);
                    input_report_key((*(cd)).input_dev, (((143 as i32)) as u32), (0 as i32));
                    input_sync((*(cd)).input_dev);
                } else {
                    {
                        if debug_log_flag {
                            { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] not enable DOUBLE-TAP\n\0".as_ptr()) as *const u8), ((b"gsx_gesture_ist\0".as_ptr()) as *const u8), (279 as i32)) };
                        }
                    }
                }
                break '__kf_sw_1;
            },
            70 => '__kf_sw_1: {
                if ((((((*(cd)).gesture_type) as i32)) & ((4 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] get FOD-DOWN gesture\n\0".as_ptr()) as *const u8), ((b"gsx_gesture_ist\0".as_ptr()) as *const u8), (284 as i32)) };
                    fodx = ((__le16_to_cpup((((((((&raw mut (gs_event).gesture_data)) as *mut u8)) as *mut u16)) as *const u16))) as i32);
                    fody = ((__le16_to_cpup(((((((((&raw mut (gs_event).gesture_data)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) as *mut u16)) as *const u16))) as i32);
                    overlay_area = (((*((((&raw mut (gs_event).gesture_data)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32);
                    {
                        if debug_log_flag {
                            { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] fodx:%d fody:%d overlay_area:%d\n\0".as_ptr()) as *const u8), ((b"gsx_gesture_ist\0".as_ptr()) as *const u8), (288 as i32), fodx, fody, overlay_area) };
                        }
                    }
                    input_report_key((*(cd)).input_dev, (((330 as i32)) as u32), (1 as i32));
                    input_mt_slot((*(cd)).input_dev, (0 as i32));
                    input_mt_report_slot_state((*(cd)).input_dev, (0 as u32), ((1 as i32)) != 0);
                    input_report_abs((*(cd)).input_dev, (((53 as i32)) as u32), fodx);
                    input_report_abs((*(cd)).input_dev, (((54 as i32)) as u32), fody);
                    input_report_abs((*(cd)).input_dev, (((50 as i32)) as u32), overlay_area);
                    input_sync((*(cd)).input_dev);
                } else {
                    {
                        if debug_log_flag {
                            { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] not enable FOD-DOWN\n\0".as_ptr()) as *const u8), ((b"gsx_gesture_ist\0".as_ptr()) as *const u8), (297 as i32)) };
                        }
                    }
                }
                break '__kf_sw_1;
            },
            85 => '__kf_sw_1: {
                if ((((((*(cd)).gesture_type) as i32)) & ((4 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] get FOD-UP gesture\n\0".as_ptr()) as *const u8), ((b"gsx_gesture_ist\0".as_ptr()) as *const u8), (302 as i32)) };
                    fodx = ((__le16_to_cpup((((((((&raw mut (gs_event).gesture_data)) as *mut u8)) as *mut u16)) as *const u16))) as i32);
                    fody = ((__le16_to_cpup(((((((((&raw mut (gs_event).gesture_data)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) as *mut u16)) as *const u16))) as i32);
                    overlay_area = (((*((((&raw mut (gs_event).gesture_data)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32);
                    input_report_key((*(cd)).input_dev, (((330 as i32)) as u32), (0 as i32));
                    input_mt_slot((*(cd)).input_dev, (0 as i32));
                    input_mt_report_slot_state((*(cd)).input_dev, (0 as u32), ((0 as i32)) != 0);
                    input_sync((*(cd)).input_dev);
                } else {
                    {
                        if debug_log_flag {
                            { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] not enable FOD-UP\n\0".as_ptr()) as *const u8), ((b"gsx_gesture_ist\0".as_ptr()) as *const u8), (312 as i32)) };
                        }
                    }
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] not support gesture type[%02X]\n\0".as_ptr()) as *const u8), ((b"gsx_gesture_ist\0".as_ptr()) as *const u8), (316 as i32), (((gs_event).gesture_type) as i32)) };
                break '__kf_sw_1;
            },
        }
    } // label: re_send_ges_cmd
    if ((((*(hw_ops)).gesture).unwrap_unchecked())(cd, (0 as i32))) != 0 {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] warning: failed re_send gesture cmd\n\0".as_ptr()) as *const u8), ((b"gsx_gesture_ist\0".as_ptr()) as *const u8), (322 as i32)) };
    }
    return (1 as i32);
    0 as i32
}

// source line 334
unsafe extern "C" fn gsx_gesture_before_suspend(mut cd: *mut goodix_ts_core, mut module: *mut goodix_ext_module) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut hw_ops: *const goodix_ts_hw_ops = (((*(cd)).hw_ops) as *const goodix_ts_hw_ops);
    if (((((*(cd)).gesture_type) as i32)) == ((0 as i32))) {
        return (0 as i32);
    }
    ret = (((*(hw_ops)).gesture).unwrap_unchecked())(cd, (0 as i32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed enter gesture mode\n\0".as_ptr()) as *const u8), ((b"gsx_gesture_before_suspend\0".as_ptr()) as *const u8), (345 as i32)) };
    } else {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] enter gesture mode, type[0x%02X]\n\0".as_ptr()) as *const u8), ((b"gsx_gesture_before_suspend\0".as_ptr()) as *const u8), (347 as i32), (((*(cd)).gesture_type) as i32)) };
    }
    (((*(hw_ops)).irq_enable).unwrap_unchecked())(cd, ((1 as i32)) != 0);
    enable_irq_wake((((*(cd)).irq) as u32));
    return (1 as i32);
}

// source line 355
unsafe extern "C" fn gsx_gesture_before_resume(mut cd: *mut goodix_ts_core, mut module: *mut goodix_ext_module) -> i32 {
    let mut hw_ops: *const goodix_ts_hw_ops = (((*(cd)).hw_ops) as *const goodix_ts_hw_ops);
    if (((((*(cd)).gesture_type) as i32)) == ((0 as i32))) {
        return (0 as i32);
    }
    disable_irq_wake((((*(cd)).irq) as u32));
    (((*(hw_ops)).reset).unwrap_unchecked())(cd, (100 as i32));
    return (1 as i32);
}

// source line 377
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gesture_module_init() -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut def_kobj: *mut kobject = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject);
    let mut def_kobj_type: *mut kobj_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobj_type);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_out: {
        def_kobj = goodix_get_default_kobj();
        def_kobj_type = goodix_get_default_ktype();
        gsx_gesture = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((160u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((160u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut gesture_module);
        if (!(!(gsx_gesture).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        ((*(gsx_gesture)).module).funcs = (((((&raw mut (gsx_gesture_funcs))) as *mut goodix_ext_module_funcs)) as *const goodix_ext_module_funcs);
        ((*(gsx_gesture)).module).priority = (((2 as i32)) as u32);
        ((*(gsx_gesture)).module).name = ((b"Goodix_gsx_gesture\0".as_ptr()) as *mut u8);
        ((*(gsx_gesture)).module).priv_data = ((gsx_gesture) as *mut core::ffi::c_void);
        atomic_set((((&raw mut (*(gsx_gesture)).registered)) as *mut atomic_t), (0 as i32));
        ret = kobject_init_and_add((((&raw mut ((*(gsx_gesture)).module).kobj)) as *mut kobject), ((def_kobj_type) as *const kobj_type), def_kobj, ((b"gesture\0".as_ptr()) as *const u8));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed create gesture sysfs node!\n\0".as_ptr()) as *const u8), ((b"gesture_module_init\0".as_ptr()) as *const u8), (399 as i32)) };
            break '__lbl_err_out;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u64)) < ((3 as u64)))) && ((!((ret) != 0))))) { break '__kf_loop_1; }
                ret = sysfs_create_file((((&raw mut ((*(gsx_gesture)).module).kobj)) as *mut kobject), (((&raw const ((*((((&raw const (gesture_attrs))) as *const goodix_ext_attribute)).wrapping_offset((i) as isize))).attr)) as *const attribute));
            }
        }
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed create gst sysfs files\n\0".as_ptr()) as *const u8), ((b"gesture_module_init\0".as_ptr()) as *const u8), (407 as i32)) };
            '__kf_loop_2: while (({ let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __nv }) >= ((0 as i32))) {
                sysfs_remove_file((((&raw mut ((*(gsx_gesture)).module).kobj)) as *mut kobject), (((&raw const ((*((((&raw const (gesture_attrs))) as *const goodix_ext_attribute)).wrapping_offset((i) as isize))).attr)) as *const attribute));
            }
            kobject_put((((&raw mut ((*(gsx_gesture)).module).kobj)) as *mut kobject));
            break '__lbl_err_out;
        }
        module_initialized = ((1 as i32)) != 0;
        goodix_register_ext_module_no_wait((((&raw mut (*(gsx_gesture)).module)) as *mut goodix_ext_module));
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] gesture module init success\n\0".as_ptr()) as *const u8), ((b"gesture_module_init\0".as_ptr()) as *const u8), (418 as i32)) };
        return (0 as i32);
    } // label: err_out
    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] gesture module init failed!\n\0".as_ptr()) as *const u8), ((b"gesture_module_init\0".as_ptr()) as *const u8), (423 as i32)) };
    kfree(((gsx_gesture) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 428
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gesture_module_exit() {
    let mut i: i32 = 0 as i32;
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] gesture module exit\n\0".as_ptr()) as *const u8), ((b"gesture_module_exit\0".as_ptr()) as *const u8), (432 as i32)) };
    if (!(module_initialized)) {
        return;
    }
    goodix_unregister_ext_module((((&raw mut (*(gsx_gesture)).module)) as *mut goodix_ext_module));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((3 as u64)))) { break '__kf_loop_1; }
            sysfs_remove_file((((&raw mut ((*(gsx_gesture)).module).kobj)) as *mut kobject), (((&raw const ((*((((&raw const (gesture_attrs))) as *const goodix_ext_attribute)).wrapping_offset((i) as isize))).attr)) as *const attribute));
        }
    }
    kobject_put((((&raw mut ((*(gsx_gesture)).module).kobj)) as *mut kobject));
    kfree(((gsx_gesture) as *const core::ffi::c_void));
    module_initialized = ((0 as i32)) != 0;
}

