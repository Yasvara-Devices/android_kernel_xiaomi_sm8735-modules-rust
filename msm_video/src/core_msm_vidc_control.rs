// ===========================================================================
// LAYER 1: Module Core Logic — msm_vidc_control
// Source: qcom/opensource/video-driver/driver/vidc/src/msm_vidc_control.c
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
    pub static mut mpeg_video_blur_types: [*const u8; 4] = unsafe { { let mut __init: [*const u8; 4] = core::mem::zeroed();
__init[0] = ((b"Blur None\0".as_ptr()) as *const u8);
__init[1] = ((b"Blur External\0".as_ptr()) as *const u8);
__init[2] = ((b"Blur Adaptive\0".as_ptr()) as *const u8);
__init[3] = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init } };
    pub static mut mpeg_video_hevc_profile: [*const u8; 7] = unsafe { { let mut __init: [*const u8; 7] = core::mem::zeroed();
__init[0] = ((b"Main\0".as_ptr()) as *const u8);
__init[1] = ((b"Main Still Picture\0".as_ptr()) as *const u8);
__init[2] = ((b"Main 10\0".as_ptr()) as *const u8);
__init[3] = ((b"Main 10 Still Picture\0".as_ptr()) as *const u8);
__init[4] = ((b"Main Multi View\0".as_ptr()) as *const u8);
__init[5] = ((b"Main 10 Multi View\0".as_ptr()) as *const u8);
__init[6] = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init } };
    pub static mut av1_profile: [*const u8; 4] = unsafe { { let mut __init: [*const u8; 4] = core::mem::zeroed();
__init[0] = ((b"Main\0".as_ptr()) as *const u8);
__init[1] = ((b"High\0".as_ptr()) as *const u8);
__init[2] = ((b"Professional\0".as_ptr()) as *const u8);
__init[3] = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init } };
    pub static mut av1_level: [*const u8; 25] = unsafe { { let mut __init: [*const u8; 25] = core::mem::zeroed();
__init[0] = ((b"2.0\0".as_ptr()) as *const u8);
__init[1] = ((b"2.1\0".as_ptr()) as *const u8);
__init[2] = ((b"2.2\0".as_ptr()) as *const u8);
__init[3] = ((b"2.3\0".as_ptr()) as *const u8);
__init[4] = ((b"3.0\0".as_ptr()) as *const u8);
__init[5] = ((b"3.1\0".as_ptr()) as *const u8);
__init[6] = ((b"3.2\0".as_ptr()) as *const u8);
__init[7] = ((b"3.3\0".as_ptr()) as *const u8);
__init[8] = ((b"4.0\0".as_ptr()) as *const u8);
__init[9] = ((b"4.1\0".as_ptr()) as *const u8);
__init[10] = ((b"4.2\0".as_ptr()) as *const u8);
__init[11] = ((b"4.3\0".as_ptr()) as *const u8);
__init[12] = ((b"5.0\0".as_ptr()) as *const u8);
__init[13] = ((b"5.1\0".as_ptr()) as *const u8);
__init[14] = ((b"5.2\0".as_ptr()) as *const u8);
__init[15] = ((b"5.3\0".as_ptr()) as *const u8);
__init[16] = ((b"6.0\0".as_ptr()) as *const u8);
__init[17] = ((b"6.1\0".as_ptr()) as *const u8);
__init[18] = ((b"6.2\0".as_ptr()) as *const u8);
__init[19] = ((b"6.3\0".as_ptr()) as *const u8);
__init[20] = ((b"7.0\0".as_ptr()) as *const u8);
__init[21] = ((b"7.1\0".as_ptr()) as *const u8);
__init[22] = ((b"7.2\0".as_ptr()) as *const u8);
__init[23] = ((b"7.3\0".as_ptr()) as *const u8);
__init[24] = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init } };
    pub static mut av1_tier: [*const u8; 3] = unsafe { { let mut __init: [*const u8; 3] = core::mem::zeroed();
__init[0] = ((b"Main\0".as_ptr()) as *const u8);
__init[1] = ((b"High\0".as_ptr()) as *const u8);
__init[2] = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init } };
    pub static mut mpeg_video_vidc_ir_type: [*const u8; 3] = unsafe { { let mut __init: [*const u8; 3] = core::mem::zeroed();
__init[0] = ((b"Random\0".as_ptr()) as *const u8);
__init[1] = ((b"Cyclic\0".as_ptr()) as *const u8);
__init[2] = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init } };
}
use __globals::mpeg_video_blur_types;
use __globals::mpeg_video_hevc_profile;
use __globals::av1_profile;
use __globals::av1_level;
use __globals::av1_tier;
use __globals::mpeg_video_vidc_ir_type;

// source line 15
unsafe extern "C" fn is_priv_ctrl(mut id: u32) -> bool {
    let mut private: bool = ((0 as i32)) != 0;
    if ((((((((id) as u64)) & ((268369920 as u64)))) == ((((10027008 as i32)) as u64)))) && (((((id) & ((((65535 as i32)) as u32)))) >= ((((4096 as i32)) as u32))))) {
        return ((1 as i32)) != 0;
    }
    match ((id) as i128) {
        10029927 => '__kf_sw_1: {
            private = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            private = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return private;
}

// source line 109
unsafe extern "C" fn msm_vidc_get_qmenu_type(mut inst: *mut msm_vidc_inst, mut cap_id: u32) -> *const *const u8 {
    match ((cap_id) as i128) {
        67 => '__kf_sw_1: {
            return (((&raw mut (mpeg_video_blur_types))) as *const *const u8);
        },
        58 => '__kf_sw_1: {
            if (((((*(inst)).codec) == ((((2 as i32)) as u32)))) || ((((*(inst)).codec) == ((((8 as i32)) as u32))))) {
                return (((&raw mut (mpeg_video_hevc_profile))) as *const *const u8);
            } else {
                if (((*(inst)).codec) == ((((16 as i32)) as u32))) {
                    return (((&raw mut (av1_profile))) as *const *const u8);
                } else {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid codec type %d for cap id %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_get_qmenu_type\0".as_ptr()) as *const u8), (*(inst)).codec, cap_id) };
                        }
                    }
                    return (core::ptr::null_mut::<core::ffi::c_void>() as *const *const u8);
                }
            }
        },
        138 => '__kf_sw_1: {
            if (((*(inst)).codec) == ((((16 as i32)) as u32))) {
                return (((&raw mut (av1_level))) as *const *const u8);
            } else {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid codec type %d for cap id %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_get_qmenu_type\0".as_ptr()) as *const u8), (*(inst)).codec, cap_id) };
                    }
                }
                return (core::ptr::null_mut::<core::ffi::c_void>() as *const *const u8);
            }
        },
        140 => '__kf_sw_1: {
            return (((&raw mut (av1_tier))) as *const *const u8);
        },
        120 => '__kf_sw_1: {
            return (((&raw mut (mpeg_video_vidc_ir_type))) as *const *const u8);
        },
        _ => '__kf_sw_1: {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: No available qmenu for cap id %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_get_qmenu_type\0".as_ptr()) as *const u8), cap_id) };
                }
            }
            return (core::ptr::null_mut::<core::ffi::c_void>() as *const *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const *const u8)
}

// source line 144
#[inline(always)]
unsafe extern "C" fn has_children(mut cap: *mut msm_vidc_inst_cap) -> bool {
    return (!((!(((*((((&raw mut (*(cap)).children)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != 0))));
}

// source line 149
#[inline(always)]
unsafe extern "C" fn is_leaf(mut cap: *mut msm_vidc_inst_cap) -> bool {
    return (!(has_children(cap)));
}

// source line 154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_valid_cap_id(mut cap_id: u32) -> bool {
    return ((((cap_id) > ((0 as u32)))) && (((cap_id) < ((((182 as i32)) as u32)))));
}

// source line 159
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_valid_cap(mut inst: *mut msm_vidc_inst, mut cap_id: u32) -> bool {
    if ((((cap_id) <= ((0 as u32)))) || (((cap_id) >= ((((182 as i32)) as u32))))) {
        return ((0 as i32)) != 0;
    }
    return (!((!((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).cap_id) != 0))));
}

// source line 168
#[inline(always)]
unsafe extern "C" fn is_all_childrens_visited(mut cap: *mut msm_vidc_inst_cap, mut lookup: *mut bool) -> bool {
    let mut found: bool = ((1 as i32)) != 0;
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((25 as i32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(cap)).children)) as *mut u32)).wrapping_offset((i) as isize))) == ((0 as u32))) {
                continue '__kf_loop_1;
            }
            if (!((*(lookup).wrapping_offset(((*((((&raw mut (*(cap)).children)) as *mut u32)).wrapping_offset((i) as isize))) as isize)))) {
                found = ((0 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    return found;
}

// source line 185
unsafe extern "C" fn add_node_list(mut list: *mut list_head, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut entry: *mut msm_vidc_inst_cap_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst_cap_entry);
    entry = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof((24u64));
    {
    }
} else {
    _res = vzalloc_noprof((24u64));
}
_res } }) as *mut msm_vidc_inst_cap_entry);
    if (!(!(entry).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: allocation failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"add_node_list\0".as_ptr()) as *const u8)) };
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    INIT_LIST_HEAD((((&raw mut (*(entry)).list)) as *mut list_head));
    (*(entry)).cap_id = cap_id;
    list_add((((&raw mut (*(entry)).list)) as *mut list_head), list);
    return rc;
}

// source line 203
unsafe extern "C" fn add_node(mut list: *mut list_head, mut lcap: *mut msm_vidc_inst_cap, mut lookup: *mut bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (*(lookup).wrapping_offset(((*(lcap)).cap_id) as isize)) {
        return (0 as i32);
    }
    rc = add_node_list(list, (*(lcap)).cap_id);
    if (rc) != 0 {
        return rc;
    }
    (*(lookup).wrapping_offset(((*(lcap)).cap_id) as isize)) = ((1 as i32)) != 0;
    return (0 as i32);
}

// source line 221
unsafe extern "C" fn msm_vidc_add_capid_to_fw_list(mut inst: *mut msm_vidc_inst, mut cap_id: u32) -> i32 {
    let mut entry: *mut msm_vidc_inst_cap_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst_cap_entry);
    let mut rc: i32 = (0 as i32);
    {
        entry = { {
}
((((((((*((((&raw mut (*(inst)).firmware_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_inst_cap_entry = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(inst)).firmware_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(entry)).cap_id) == (cap_id)) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: cap[%d] %s already present in fw list\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_add_capid_to_fw_list\0".as_ptr()) as *const u8), cap_id, cap_name(cap_id)) };
                    }
                }
                return (0 as i32);
            }
        }
    }
    rc = add_node_list((((&raw mut (*(inst)).firmware_list)) as *mut list_head), cap_id);
    if (rc) != 0 {
        return rc;
    }
    return (0 as i32);
}

// source line 244
unsafe extern "C" fn msm_vidc_add_children(mut inst: *mut msm_vidc_inst, mut cap_id: u32) -> i32 {
    let mut cap: *mut msm_vidc_inst_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst_cap);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    cap = (((((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))) as *mut msm_vidc_inst_cap);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((25 as i32)))) { break '__kf_loop_1; }
            if (!(((*((((&raw mut (*(cap)).children)) as *mut u32)).wrapping_offset((i) as isize))) != 0)) {
                break '__kf_loop_1;
            }
            if (!(is_valid_cap_id((*((((&raw mut (*(cap)).children)) as *mut u32)).wrapping_offset((i) as isize))))) {
                continue '__kf_loop_1;
            }
            rc = add_node_list((((&raw mut (*(inst)).children_list)) as *mut list_head), (*((((&raw mut (*(cap)).children)) as *mut u32)).wrapping_offset((i) as isize)));
            if (rc) != 0 {
                return rc;
            }
        }
    }
    return rc;
}

// source line 267
unsafe extern "C" fn msm_vidc_adjust_cap(mut inst: *mut msm_vidc_inst, mut cap_id: u32, mut ctrl: *mut v4l2_ctrl, mut func: *const u8) -> i32 {
    let mut cap: *mut msm_vidc_inst_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst_cap);
    let mut rc: i32 = (0 as i32);
    if (!(is_valid_cap_id(cap_id))) {
        return (0 as i32);
    }
    cap = (((((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))) as *mut msm_vidc_inst_cap);
    if (!(is_valid_cap(inst, (*(cap)).cap_id))) {
        return (0 as i32);
    }
    if (!(((*(cap)).adjust).is_some())) {
        if !(ctrl).is_null() {
            msm_vidc_update_cap_value(inst, cap_id, (((*(ctrl)).val) as i64), func);
        }
        return (0 as i32);
    }
    rc = (((*(cap)).adjust).unwrap_unchecked())(((inst) as *mut core::ffi::c_void), ctrl);
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: adjust cap failed for %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), func, cap_name(cap_id)) };
            }
        }
        return rc;
    }
    return rc;
}

// source line 300
unsafe extern "C" fn msm_vidc_set_cap(mut inst: *mut msm_vidc_inst, mut cap_id: u32, mut func: *const u8) -> i32 {
    let mut cap: *mut msm_vidc_inst_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst_cap);
    let mut rc: i32 = (0 as i32);
    if (!(is_valid_cap_id(cap_id))) {
        return (0 as i32);
    }
    cap = (((((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))) as *mut msm_vidc_inst_cap);
    if (!(is_valid_cap(inst, (*(cap)).cap_id))) {
        return (0 as i32);
    }
    if (!(((*(cap)).set).is_some())) {
        return (0 as i32);
    }
    rc = (((*(cap)).set).unwrap_unchecked())(((inst) as *mut core::ffi::c_void), cap_id);
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: set cap failed for %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), func, cap_name(cap_id)) };
            }
        }
        return rc;
    }
    return rc;
}

// source line 330
unsafe extern "C" fn msm_vidc_adjust_dynamic_property(mut inst: *mut msm_vidc_inst, mut cap_id: u32, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut entry: *mut msm_vidc_inst_cap_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst_cap_entry);
    let mut temp: *mut msm_vidc_inst_cap_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst_cap_entry);
    let mut cap: *mut msm_vidc_inst_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst_cap);
    let mut prev_value: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst_cap_entry);
        temp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst_cap_entry);
        rc = (0 as i32);
        cap = (((((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((0 as i32)) as isize))) as *mut msm_vidc_inst_cap);
        if (!(is_valid_cap_id(cap_id))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid cap_id %u\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_dynamic_property\0".as_ptr()) as *const u8), cap_id) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if (!((((((*(cap).wrapping_offset((cap_id) as isize))).flags) & ((((1 as i32)) as u32)))) != 0)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: dynamic setting of cap[%d] %s is not allowed\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_dynamic_property\0".as_ptr()) as *const u8), cap_id, cap_name(cap_id)) };
                }
            }
            return ((16 as i32)).wrapping_neg();
        }
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: cap[%d] %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_dynamic_property\0".as_ptr()) as *const u8), cap_id, cap_name(cap_id)) };
            }
        }
        prev_value = ((((*(cap).wrapping_offset((cap_id) as isize))).value) as i32);
        rc = msm_vidc_adjust_cap(inst, cap_id, ctrl, ((b"msm_vidc_adjust_dynamic_property\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            return rc;
        }
        if ((((((*(cap).wrapping_offset((cap_id) as isize))).value) == (((prev_value) as i64)))) && (((cap_id) == ((((62 as i32)) as u32))))) {
            return (0 as i32);
        }
        rc = msm_vidc_add_capid_to_fw_list(inst, cap_id);
        if (rc) != 0 {
            break '__lbl_error;
        }
        if ((((*(cap).wrapping_offset((cap_id) as isize))).value) == (((prev_value) as i64))) {
            return (0 as i32);
        }
        rc = msm_vidc_add_children(inst, cap_id);
        if (rc) != 0 {
            break '__lbl_error;
        }
        {
            { { let __v: *mut msm_vidc_inst_cap_entry = { {
}
((((((((*((((&raw mut (*(inst)).children_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; entry = __v; __v }; { let __v: *mut msm_vidc_inst_cap_entry = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; temp = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_vidc_inst_cap_entry = temp; entry = __v; __v }; { let __v: *mut msm_vidc_inst_cap_entry = { {
}
(((((((((*(temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; temp = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(inst)).children_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (!(is_valid_cap_id((*(entry)).cap_id))) {
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_error;
                }
                if (!((((*(cap).wrapping_offset(((*(entry)).cap_id) as isize))).adjust).is_some())) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: child cap must have ajdust function %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_dynamic_property\0".as_ptr()) as *const u8), cap_name((*(entry)).cap_id)) };
                        }
                    }
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_error;
                }
                prev_value = ((((*(cap).wrapping_offset(((*(entry)).cap_id) as isize))).value) as i32);
                rc = msm_vidc_adjust_cap(inst, (*(entry)).cap_id, (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_ctrl), ((b"msm_vidc_adjust_dynamic_property\0".as_ptr()) as *const u8));
                if (rc) != 0 {
                    break '__lbl_error;
                }
                if ((((*(cap).wrapping_offset(((*(entry)).cap_id) as isize))).value) != (((prev_value) as i64))) {
                    rc = msm_vidc_add_capid_to_fw_list(inst, (*(entry)).cap_id);
                    if (rc) != 0 {
                        break '__lbl_error;
                    }
                    rc = msm_vidc_add_children(inst, (*(entry)).cap_id);
                    if (rc) != 0 {
                        break '__lbl_error;
                    }
                }
                list_del_init((((&raw mut (*(entry)).list)) as *mut list_head));
                vfree(((entry) as *const core::ffi::c_void));
            }
        }
        if (!((list_empty((((((&raw mut (*(inst)).children_list)) as *mut list_head)) as *const list_head))) != 0)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: child_list is not empty\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_dynamic_property\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        return (0 as i32);
    } // label: error
    {
        { { let __v: *mut msm_vidc_inst_cap_entry = { {
}
((((((((*((((&raw mut (*(inst)).children_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; entry = __v; __v }; { let __v: *mut msm_vidc_inst_cap_entry = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; temp = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut msm_vidc_inst_cap_entry = temp; entry = __v; __v }; { let __v: *mut msm_vidc_inst_cap_entry = { {
}
(((((((((*(temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; temp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(inst)).children_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: child list: %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_dynamic_property\0".as_ptr()) as *const u8), cap_name((*(entry)).cap_id)) };
                }
            }
            list_del_init((((&raw mut (*(entry)).list)) as *mut list_head));
            vfree(((entry) as *const core::ffi::c_void));
        }
    }
    {
        { { let __v: *mut msm_vidc_inst_cap_entry = { {
}
((((((((*((((&raw mut (*(inst)).firmware_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; entry = __v; __v }; { let __v: *mut msm_vidc_inst_cap_entry = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; temp = __v; __v } };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { { let __v: *mut msm_vidc_inst_cap_entry = temp; entry = __v; __v }; { let __v: *mut msm_vidc_inst_cap_entry = { {
}
(((((((((*(temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; temp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(inst)).firmware_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: fw list: %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_dynamic_property\0".as_ptr()) as *const u8), cap_name((*(entry)).cap_id)) };
                }
            }
            list_del_init((((&raw mut (*(entry)).list)) as *mut list_head));
            vfree(((entry) as *const core::ffi::c_void));
        }
    }
    return rc;
    0 as i32
}

// source line 437
unsafe extern "C" fn msm_vidc_set_dynamic_property(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut entry: *mut msm_vidc_inst_cap_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst_cap_entry);
    let mut temp: *mut msm_vidc_inst_cap_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst_cap_entry);
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst_cap_entry);
        temp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst_cap_entry);
        rc = (0 as i32);
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s()\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_set_dynamic_property\0".as_ptr()) as *const u8)) };
            }
        }
        {
            { { let __v: *mut msm_vidc_inst_cap_entry = { {
}
((((((((*((((&raw mut (*(inst)).firmware_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; entry = __v; __v }; { let __v: *mut msm_vidc_inst_cap_entry = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; temp = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_vidc_inst_cap_entry = temp; entry = __v; __v }; { let __v: *mut msm_vidc_inst_cap_entry = { {
}
(((((((((*(temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; temp = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(inst)).firmware_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                rc = msm_vidc_set_cap(inst, (*(entry)).cap_id, ((b"msm_vidc_set_dynamic_property\0".as_ptr()) as *const u8));
                if (rc) != 0 {
                    break '__lbl_error;
                }
                list_del_init((((&raw mut (*(entry)).list)) as *mut list_head));
                vfree(((entry) as *const core::ffi::c_void));
            }
        }
        return (0 as i32);
    } // label: error
    {
        { { let __v: *mut msm_vidc_inst_cap_entry = { {
}
((((((((*((((&raw mut (*(inst)).firmware_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; entry = __v; __v }; { let __v: *mut msm_vidc_inst_cap_entry = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; temp = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut msm_vidc_inst_cap_entry = temp; entry = __v; __v }; { let __v: *mut msm_vidc_inst_cap_entry = { {
}
(((((((((*(temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; temp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(inst)).firmware_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: fw list: %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_set_dynamic_property\0".as_ptr()) as *const u8), cap_name((*(entry)).cap_id)) };
                }
            }
            list_del_init((((&raw mut (*(entry)).list)) as *mut list_head));
            vfree(((entry) as *const core::ffi::c_void));
        }
    }
    return rc;
    0 as i32
}

// source line 464
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_ctrl_handler_deinit(mut inst: *mut msm_vidc_inst) -> i32 {
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s(): num ctrls %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_ctrl_handler_deinit\0".as_ptr()) as *const u8), (*(inst)).num_ctrls) };
        }
    }
    v4l2_ctrl_handler_free((((&raw mut (*(inst)).ctrl_handler)) as *mut v4l2_ctrl_handler));
    memset((((((&raw mut (*(inst)).ctrl_handler)) as *mut v4l2_ctrl_handler)) as *mut core::ffi::c_void), (0 as i32), (200u64));
    return (0 as i32);
}

// source line 473
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_ctrl_handler_init(mut inst: *mut msm_vidc_inst, mut init: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut cap: *mut msm_vidc_inst_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst_cap);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut idx: i32 = 0 as i32;
    let mut ctrl_cfg: v4l2_ctrl_config = core::mem::zeroed::<v4l2_ctrl_config>();
    let mut num_ctrls: i32 = 0 as i32;
    let mut ctrl_idx: i32 = 0 as i32;
    let mut codecs_count: u64 = 0 as u64;
    let mut step_or_mask: u64 = 0 as u64;
    let mut ctrl: *mut v4l2_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_ctrl);
    let mut ctrl_priv_data: msm_vidc_ctrl_data = core::mem::zeroed::<msm_vidc_ctrl_data>();
    '__lbl_error: {
        rc = (0 as i32);
        idx = (0 as i32);
        ctrl_cfg = { let mut __init: v4l2_ctrl_config = core::mem::zeroed();
__init.ops = (core::ptr::null_mut::<core::ffi::c_void>() as *const v4l2_ctrl_ops);
__init };
        num_ctrls = (0 as i32);
        ctrl_idx = (0 as i32);
        core = (((*(inst)).core) as *mut msm_vidc_core);
        cap = (((((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((0 as i32)) as isize))) as *mut msm_vidc_inst_cap);
        if (!(!((*(core)).v4l2_ctrl_ops).is_null())) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: no control ops\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_ctrl_handler_init\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        {
            idx = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                if !(((idx) < ((182 as i32)))) { break '__kf_loop_1; }
                if (((*(cap).wrapping_offset((idx) as isize))).v4l2_id) != 0 {
                    { let __old = num_ctrls; let __nv = (__old).wrapping_add(1); num_ctrls = __nv; __old };
                }
            }
        }
        if (!((num_ctrls) != 0)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: no ctrls available in cap database\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_ctrl_handler_init\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if init {
            codecs_count = (((if (((is_encode_session(inst)) as i32)) != 0 { (*(core)).enc_codecs_count } else { (*(core)).dec_codecs_count })) as u64);
            rc = v4l2_ctrl_handler_init_class((((&raw mut (*(inst)).ctrl_handler)) as *mut v4l2_ctrl_handler), (((((((182 as i32)) as u64)).wrapping_mul(codecs_count))) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
            if (rc) != 0 {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: control handler init failed, %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((*(inst)).ctrl_handler).error) };
                    }
                }
                break '__lbl_error;
            }
        }
        {
            idx = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                if !(((idx) < ((182 as i32)))) { break '__kf_loop_2; }
                if (!((((*(cap).wrapping_offset((idx) as isize))).v4l2_id) != 0)) {
                    continue '__kf_loop_2;
                }
                if ((ctrl_idx) >= (num_ctrls)) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid ctrl %#x, max allowed %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_ctrl_handler_init\0".as_ptr()) as *const u8), ((*(cap).wrapping_offset((idx) as isize))).v4l2_id, num_ctrls) };
                        }
                    }
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_error;
                }
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: cap[%d] %24s, value %lld min %lld max %lld step_or_mask %#llx flags %#x v4l2_id %#x hfi_id %#x\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_ctrl_handler_init\0".as_ptr()) as *const u8), idx, cap_name(((idx) as u32)), ((*(cap).wrapping_offset((idx) as isize))).value, ((*(cap).wrapping_offset((idx) as isize))).min, ((*(cap).wrapping_offset((idx) as isize))).max, ((*(cap).wrapping_offset((idx) as isize))).step_or_mask, ((*(cap).wrapping_offset((idx) as isize))).flags, ((*(cap).wrapping_offset((idx) as isize))).v4l2_id, ((*(cap).wrapping_offset((idx) as isize))).hfi_id) };
                    }
                }
                memset((((((&raw mut (ctrl_cfg))) as *mut v4l2_ctrl_config)) as *mut core::ffi::c_void), (0 as i32), (152u64));
                if (!(init)) {
                    ctrl = v4l2_ctrl_find((((&raw mut (*(inst)).ctrl_handler)) as *mut v4l2_ctrl_handler), ((*(cap).wrapping_offset((idx) as isize))).v4l2_id);
                    if !(ctrl).is_null() {
                        step_or_mask = (if (((((*(cap).wrapping_offset((idx) as isize))).flags) & ((((2 as i32)) as u32)))) != 0 { (!(((*(cap).wrapping_offset((idx) as isize))).step_or_mask)) } else { ((*(cap).wrapping_offset((idx) as isize))).step_or_mask });
                        memset((((((&raw mut (ctrl_priv_data))) as *mut msm_vidc_ctrl_data)) as *mut core::ffi::c_void), (0 as i32), (1u64));
                        (ctrl_priv_data).skip_s_ctrl = ((1 as i32)) != 0;
                        (*(ctrl)).r#priv = (((((&raw mut (ctrl_priv_data))) as *mut msm_vidc_ctrl_data)) as *mut core::ffi::c_void);
                        v4l2_ctrl_modify_range(ctrl, ((*(cap).wrapping_offset((idx) as isize))).min, ((*(cap).wrapping_offset((idx) as isize))).max, step_or_mask, ((*(cap).wrapping_offset((idx) as isize))).value);
                        (*(ctrl)).r#priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                        continue '__kf_loop_2;
                    }
                }
                if is_priv_ctrl(((*(cap).wrapping_offset((idx) as isize))).v4l2_id) {
                    (ctrl_cfg).def = ((*(cap).wrapping_offset((idx) as isize))).value;
                    (ctrl_cfg).flags = (0 as u32);
                    (ctrl_cfg).id = ((*(cap).wrapping_offset((idx) as isize))).v4l2_id;
                    (ctrl_cfg).max = ((*(cap).wrapping_offset((idx) as isize))).max;
                    (ctrl_cfg).min = ((*(cap).wrapping_offset((idx) as isize))).min;
                    (ctrl_cfg).ops = (((*(core)).v4l2_ctrl_ops) as *const v4l2_ctrl_ops);
                    if (((((*(cap).wrapping_offset((idx) as isize))).flags) & ((((2 as i32)) as u32)))) != 0 {
                        (ctrl_cfg).r#type = (((3 as i32)) as u32);
                    } else {
                        if (((((*(cap).wrapping_offset((idx) as isize))).flags) & ((((32 as i32)) as u32)))) != 0 {
                            (ctrl_cfg).r#type = (((8 as i32)) as u32);
                        } else {
                            (ctrl_cfg).r#type = (((1 as i32)) as u32);
                        }
                    }
                    if is_meta_cap(inst, ((idx) as u32)) {
                        if (((ctrl_cfg).r#type) != ((((8 as i32)) as u32))) {
                            {
                                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: missing bitmask for cap %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_ctrl_handler_init\0".as_ptr()) as *const u8), cap_name(((idx) as u32))) };
                                }
                            }
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_error;
                        }
                    }
                    if (((ctrl_cfg).r#type) == ((((3 as i32)) as u32))) {
                        (ctrl_cfg).menu_skip_mask = (!(((*(cap).wrapping_offset((idx) as isize))).step_or_mask));
                        (ctrl_cfg).qmenu = msm_vidc_get_qmenu_type(inst, ((*(cap).wrapping_offset((idx) as isize))).cap_id);
                    } else {
                        (ctrl_cfg).step = ((*(cap).wrapping_offset((idx) as isize))).step_or_mask;
                    }
                    (ctrl_cfg).name = cap_name(((*(cap).wrapping_offset((idx) as isize))).cap_id);
                    if (!(!((ctrl_cfg).name).is_null())) {
                        {
                            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: %#x ctrl name is null\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_ctrl_handler_init\0".as_ptr()) as *const u8), (ctrl_cfg).id) };
                            }
                        }
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_error;
                    }
                    ctrl = v4l2_ctrl_new_custom((((&raw mut (*(inst)).ctrl_handler)) as *mut v4l2_ctrl_handler), (((((&raw mut (ctrl_cfg))) as *mut v4l2_ctrl_config)) as *const v4l2_ctrl_config), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                } else {
                    if (((((*(cap).wrapping_offset((idx) as isize))).flags) & ((((2 as i32)) as u32)))) != 0 {
                        ctrl = v4l2_ctrl_new_std_menu((((&raw mut (*(inst)).ctrl_handler)) as *mut v4l2_ctrl_handler), (((*(core)).v4l2_ctrl_ops) as *const v4l2_ctrl_ops), ((*(cap).wrapping_offset((idx) as isize))).v4l2_id, ((((*(cap).wrapping_offset((idx) as isize))).max) as u8), (!(((*(cap).wrapping_offset((idx) as isize))).step_or_mask)), ((((*(cap).wrapping_offset((idx) as isize))).value) as u8));
                    } else {
                        ctrl = v4l2_ctrl_new_std((((&raw mut (*(inst)).ctrl_handler)) as *mut v4l2_ctrl_handler), (((*(core)).v4l2_ctrl_ops) as *const v4l2_ctrl_ops), ((*(cap).wrapping_offset((idx) as isize))).v4l2_id, ((*(cap).wrapping_offset((idx) as isize))).min, ((*(cap).wrapping_offset((idx) as isize))).max, ((*(cap).wrapping_offset((idx) as isize))).step_or_mask, ((*(cap).wrapping_offset((idx) as isize))).value);
                    }
                }
                if (!(!(ctrl).is_null())) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid ctrl %#x cap %24s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_ctrl_handler_init\0".as_ptr()) as *const u8), ((*(cap).wrapping_offset((idx) as isize))).v4l2_id, cap_name(((idx) as u32))) };
                        }
                    }
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_error;
                }
                rc = ((*(inst)).ctrl_handler).error;
                if (rc) != 0 {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: error adding ctrl (%#x) to ctrl handle, %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((*(cap).wrapping_offset((idx) as isize))).v4l2_id, ((*(inst)).ctrl_handler).error) };
                        }
                    }
                    break '__lbl_error;
                }
                if (((((*(cap).wrapping_offset((idx) as isize))).flags) & ((((64 as i32)) as u32)))) != 0 {
                    { let __lp = ((&raw mut (*(ctrl)).flags)) as *mut u64; let __old = *__lp; let __nv = (__old | ((((128 as i32)) as u64))); *__lp = __nv; __nv };
                }
                { let __lp = ((&raw mut (*(ctrl)).flags)) as *mut u64; let __old = *__lp; let __nv = (__old | ((((512 as i32)) as u64))); *__lp = __nv; __nv };
                { let __old = ctrl_idx; let __nv = (__old).wrapping_add(1); ctrl_idx = __nv; __old };
            }
        }
        (*(inst)).num_ctrls = ((num_ctrls) as u32);
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s(): num ctrls %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_ctrl_handler_init\0".as_ptr()) as *const u8), (*(inst)).num_ctrls) };
            }
        }
        return (0 as i32);
    } // label: error
    msm_vidc_ctrl_handler_deinit(inst);
    return rc;
    0 as i32
}

// source line 660
unsafe extern "C" fn msm_vidc_update_buffer_count_if_needed(mut inst: *mut msm_vidc_inst, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut update_input_port: bool = ((0 as i32)) != 0;
    let mut update_output_port: bool = ((0 as i32)) != 0;
    match ((cap_id) as i128) {
        130 | 59 | 131 => '__kf_sw_1: {
            update_input_port = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        159 | 164 => '__kf_sw_1: {
            update_input_port = ((1 as i32)) != 0;
            update_output_port = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            update_input_port = ((0 as i32)) != 0;
            update_output_port = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    if update_input_port {
        rc = msm_vidc_update_buffer_count(inst, (0 as u32));
        if (rc) != 0 {
            return rc;
        }
    }
    if update_output_port {
        rc = msm_vidc_update_buffer_count(inst, (((1 as i32)) as u32));
        if (rc) != 0 {
            return rc;
        }
    }
    return rc;
}

// source line 697
unsafe extern "C" fn msm_vidc_allow_secure_session(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut count: u32 = (0 as u32);
    core = (((*(inst)).core) as *mut msm_vidc_core);
    core_lock(core, ((b"msm_vidc_allow_secure_session\0".as_ptr()) as *const u8));
    {
        i = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_inst = { {
}
(((((((((*(i)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) }; i = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(i)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(i)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((96 as i32)) as isize))).value) != 0 {
                { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            }
        }
    }
    if ((((count) as i64)) > (((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((8 as i32)) as isize))).value)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: total secure sessions %d exceeded max limit %lld\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_secure_session\0".as_ptr()) as *const u8), count, ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((8 as i32)) as isize))).value) };
            }
        }
        rc = ((22 as i32)).wrapping_neg();
    }
    core_unlock(core, ((b"msm_vidc_allow_secure_session\0".as_ptr()) as *const u8));
    return rc;
}

// source line 724
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_v4l2_op_g_volatile_ctrl(mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    '__lbl_unlock: {
        rc = (0 as i32);
        if (!(!(ctrl).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid ctrl parameter\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_op_g_volatile_ctrl\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        inst = { {
}
((((((((*(ctrl)).handler) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1344 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) };
        inst = get_inst_ref(g_core, inst);
        if (!(!(inst).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: could not find inst for ctrl %s id %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_op_g_volatile_ctrl\0".as_ptr()) as *const u8), (*(ctrl)).name, (*(ctrl)).id) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        client_lock(inst, ((b"msm_v4l2_op_g_volatile_ctrl\0".as_ptr()) as *const u8));
        inst_lock(inst, ((b"msm_v4l2_op_g_volatile_ctrl\0".as_ptr()) as *const u8));
        rc = msm_vidc_get_control(inst, ctrl);
        if (rc) != 0 {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failed for ctrl %s id %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_v4l2_op_g_volatile_ctrl\0".as_ptr()) as *const u8), (*(ctrl)).name, (*(ctrl)).id) };
                }
            }
            break '__lbl_unlock;
        } else {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: ctrl %s id %#x, value %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_v4l2_op_g_volatile_ctrl\0".as_ptr()) as *const u8), (*(ctrl)).name, (*(ctrl)).id, (*(ctrl)).val) };
                }
            }
        }
    } // label: unlock
    inst_unlock(inst, ((b"msm_v4l2_op_g_volatile_ctrl\0".as_ptr()) as *const u8));
    client_unlock(inst, ((b"msm_v4l2_op_g_volatile_ctrl\0".as_ptr()) as *const u8));
    put_inst(inst);
    return rc;
    0 as i32
}

// source line 762
unsafe extern "C" fn msm_vidc_update_static_property(mut inst: *mut msm_vidc_inst, mut cap_id: u32, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut rc: i32 = (0 as i32);
    if ((cap_id) == ((((31 as i32)) as u32))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: driver version update not allowed\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_update_static_property\0".as_ptr()) as *const u8)) };
            }
        }
        return (0 as i32);
    }
    if (((*(ctrl)).r#type) == ((((5 as i32)) as u32))) {
        if ((((cap_id) == ((((143 as i32)) as u32)))) || (((cap_id) == ((((144 as i32)) as u32))))) {
            msm_vidc_update_cap_value(inst, (((143 as i32)) as u32), (*(((*(ctrl)).p_new).p_s64)), ((b"msm_vidc_update_static_property\0".as_ptr()) as *const u8));
            msm_vidc_update_cap_value(inst, (((144 as i32)) as u32), (*(((*(ctrl)).p_new).p_s64)), ((b"msm_vidc_update_static_property\0".as_ptr()) as *const u8));
        } else {
            msm_vidc_update_cap_value(inst, cap_id, (*(((*(ctrl)).p_new).p_s64)), ((b"msm_vidc_update_static_property\0".as_ptr()) as *const u8));
        }
    } else {
        msm_vidc_update_cap_value(inst, cap_id, (((*(ctrl)).val) as i64), ((b"msm_vidc_update_static_property\0".as_ptr()) as *const u8));
    }
    if ((cap_id) == ((((95 as i32)) as u32))) {
        rc = msm_vidc_update_debug_str(inst);
        if (rc) != 0 {
            return rc;
        }
    }
    if ((cap_id) == ((((96 as i32)) as u32))) {
        if ((*(ctrl)).val) != 0 {
            rc = msm_vidc_allow_secure_session(inst);
            if (rc) != 0 {
                return rc;
            }
        }
    }
    if ((cap_id) == ((((103 as i32)) as u32))) {
        let mut output_fmt: *mut v4l2_format = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))) as *mut v4l2_format);
        rc = msm_venc_s_fmt_output(inst, output_fmt);
        if (rc) != 0 {
            return rc;
        }
    }
    if ((cap_id) == ((((51 as i32)) as u32))) {
        let mut output_fmt: *mut v4l2_format = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))) as *mut v4l2_format);
        rc = msm_venc_s_fmt_output(inst, output_fmt);
        if (rc) != 0 {
            return rc;
        }
    }
    if ((cap_id) == ((((158 as i32)) as u32))) {
        rc = msm_vidc_update_bitstream_buffer_size(inst);
        if (rc) != 0 {
            return rc;
        }
    }
    if ((cap_id) == ((((164 as i32)) as u32))) {
        rc = msm_vidc_adjust_session_priority(((inst) as *mut core::ffi::c_void), ctrl);
        if (rc) != 0 {
            return rc;
        }
    }
    if ((cap_id) == ((((166 as i32)) as u32))) {
        msm_vidc_update_cap_value(inst, (((164 as i32)) as u32), (0 as i64), ((b"msm_vidc_update_static_property\0".as_ptr()) as *const u8));
    }
    if ((((cap_id) == ((((59 as i32)) as u32)))) && ((((*(inst)).codec) == ((((2 as i32)) as u32))))) {
        let mut enable: u32 = 0 as u32;
        if (((*(ctrl)).val) > ((0 as i32))) {
            enable = (((1 as i32)) as u32);
        } else {
            enable = (0 as u32);
        }
        msm_vidc_update_cap_value(inst, (((131 as i32)) as u32), ((enable) as i64), ((b"msm_vidc_update_static_property\0".as_ptr()) as *const u8));
    }
    if is_meta_cap(inst, cap_id) {
        rc = msm_vidc_update_meta_port_settings(inst);
        if (rc) != 0 {
            return rc;
        }
    }
    rc = msm_vidc_update_buffer_count_if_needed(inst, cap_id);
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 863
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_s_ctrl(mut inst: *mut msm_vidc_inst, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut cap_id: u32 = 0 as u32;
    let mut cap: *mut msm_vidc_inst_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst_cap);
    let mut rc: i32 = (0 as i32);
    let mut port: u32 = 0 as u32;
    cap = (((((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((0 as i32)) as isize))) as *mut msm_vidc_inst_cap);
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: state %s, name %s, id 0x%x value32 %d/value64 %lld\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_s_ctrl\0".as_ptr()) as *const u8), state_name((*(inst)).state), (*(ctrl)).name, (*(ctrl)).id, (*(ctrl)).val, (*(((*(ctrl)).p_new).p_s64))) };
        }
    }
    cap_id = msm_vidc_get_cap_id(inst, (*(ctrl)).id);
    if (!(is_valid_cap_id(cap_id))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid cap_id for ctrl %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_s_ctrl\0".as_ptr()) as *const u8), (*(ctrl)).name) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut ((*(cap).wrapping_offset((cap_id) as isize))).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u32))); *__lp = __nv; __nv };
    port = (((if (((is_encode_session(inst)) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
    if (!((vb2_queue::__bf_get_streaming(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset((port) as isize))).vb2q) as *const vb2_queue))) != 0)) {
        rc = msm_vidc_update_static_property(inst, cap_id, ctrl);
        if (rc) != 0 {
            return rc;
        }
    } else {
        rc = msm_vidc_adjust_dynamic_property(inst, cap_id, ctrl);
        if (rc) != 0 {
            return rc;
        }
        rc = msm_vidc_set_dynamic_property(inst);
        if (rc) != 0 {
            return rc;
        }
    }
    return rc;
}

// source line 905
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_v4l2_op_s_ctrl(mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut priv_ctrl_data: *mut msm_vidc_ctrl_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_ctrl_data);
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock: {
        rc = (0 as i32);
        if (!(!(ctrl).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid ctrl parameter\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_op_s_ctrl\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        priv_ctrl_data = (((if !((*(ctrl)).r#priv).is_null() { (*(ctrl)).r#priv } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) })) as *mut msm_vidc_ctrl_data);
        if ((!(priv_ctrl_data).is_null()) && (((((*(priv_ctrl_data)).skip_s_ctrl) as i32)) != 0)) {
            {
                if (((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: skip s_ctrl (%s)\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_op_s_ctrl\0".as_ptr()) as *const u8), (*(ctrl)).name) };
                }
            }
            return (0 as i32);
        }
        inst = { {
}
((((((((*(ctrl)).handler) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1344 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) };
        inst = get_inst_ref(g_core, inst);
        if (!(!(inst).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid instance\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_op_s_ctrl\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        client_lock(inst, ((b"msm_v4l2_op_s_ctrl\0".as_ptr()) as *const u8));
        inst_lock(inst, ((b"msm_v4l2_op_s_ctrl\0".as_ptr()) as *const u8));
        rc = (((*(inst)).event_handle).unwrap_unchecked())(inst, (((3 as i32)) as u32), ((ctrl) as *mut core::ffi::c_void));
        if (rc) != 0 {
            break '__lbl_unlock;
        }
    } // label: unlock
    inst_unlock(inst, ((b"msm_v4l2_op_s_ctrl\0".as_ptr()) as *const u8));
    client_unlock(inst, ((b"msm_v4l2_op_s_ctrl\0".as_ptr()) as *const u8));
    put_inst(inst);
    return rc;
    0 as i32
}

// source line 947
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_prepare_dependency_list(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut leaf_list: list_head = core::mem::zeroed::<list_head>();
    let mut opt_list: list_head = core::mem::zeroed::<list_head>();
    let mut cap: *mut msm_vidc_inst_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst_cap);
    let mut lcap: *mut msm_vidc_inst_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst_cap);
    let mut temp_cap: *mut msm_vidc_inst_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst_cap);
    let mut entry: *mut msm_vidc_inst_cap_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst_cap_entry);
    let mut temp: *mut msm_vidc_inst_cap_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst_cap_entry);
    let mut leaf_visited: [bool; 182] = core::mem::zeroed::<[bool; 182]>();
    let mut opt_visited: [bool; 182] = core::mem::zeroed::<[bool; 182]>();
    let mut tmp_count_total: i32 = 0 as i32;
    let mut tmp_count: i32 = 0 as i32;
    let mut num_nodes: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst_cap_entry);
        temp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst_cap_entry);
        num_nodes = (0 as i32);
        rc = (0 as i32);
        cap = (((((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((0 as i32)) as isize))) as *mut msm_vidc_inst_cap);
        if (!((list_empty((((((&raw mut (*(inst)).caps_list)) as *mut list_head)) as *const list_head))) != 0)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: dependency list already prepared\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_prepare_dependency_list\0".as_ptr()) as *const u8)) };
                }
            }
            return (0 as i32);
        }
        INIT_LIST_HEAD((((&raw mut (leaf_list))) as *mut list_head));
        INIT_LIST_HEAD((((&raw mut (opt_list))) as *mut list_head));
        memset((((((&raw mut (leaf_visited))) as *mut [bool; 182])) as *mut core::ffi::c_void), (0 as i32), (182u64));
        memset((((((&raw mut (opt_visited))) as *mut [bool; 182])) as *mut core::ffi::c_void), (0 as i32), (182u64));
        {
            i = (1 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((182 as i32)))) { break '__kf_loop_1; }
                lcap = ((((cap).wrapping_offset((i) as isize))) as *mut msm_vidc_inst_cap);
                if (!(is_valid_cap(inst, (*(lcap)).cap_id))) {
                    continue '__kf_loop_1;
                }
                if ((((i) as u32)) != ((*(lcap)).cap_id)) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: cap id mismatch. expected %s, actual %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_prepare_dependency_list\0".as_ptr()) as *const u8), cap_name(((i) as u32)), cap_name((*(lcap)).cap_id)) };
                        }
                    }
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_error;
                }
                if is_leaf(lcap) {
                    rc = add_node((((&raw mut (leaf_list))) as *mut list_head), lcap, (((&raw mut (leaf_visited))) as *mut bool));
                    if (rc) != 0 {
                        break '__lbl_error;
                    }
                } else {
                    rc = add_node((((&raw mut (opt_list))) as *mut list_head), lcap, (((&raw mut (opt_visited))) as *mut bool));
                    if (rc) != 0 {
                        break '__lbl_error;
                    }
                }
            }
        }
        {
            entry = { {
}
((((((((*((((&raw mut (opt_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut msm_vidc_inst_cap_entry = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; entry = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (opt_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                { let __old = num_nodes; let __nv = (__old).wrapping_add(1); num_nodes = __nv; __old };
            }
        }
        tmp_count_total = num_nodes;
        tmp_count = num_nodes;
        {
            { { let __v: *mut msm_vidc_inst_cap_entry = { {
}
((((((((*((((&raw mut (opt_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; entry = __v; __v }; { let __v: *mut msm_vidc_inst_cap_entry = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; temp = __v; __v } };
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { { let __v: *mut msm_vidc_inst_cap_entry = temp; entry = __v; __v }; { let __v: *mut msm_vidc_inst_cap_entry = { {
}
(((((((((*(temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; temp = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (opt_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                list_del_init((((&raw mut (*(entry)).list)) as *mut list_head));
                (*((((&raw mut (opt_visited))) as *mut bool)).wrapping_offset(((*(entry)).cap_id) as isize)) = ((0 as i32)) != 0;
                { let __old = tmp_count; let __nv = (__old).wrapping_sub(1); tmp_count = __nv; __old };
                temp_cap = ((((cap).wrapping_offset(((*(entry)).cap_id) as isize))) as *mut msm_vidc_inst_cap);
                if is_all_childrens_visited(temp_cap, (((&raw mut (leaf_visited))) as *mut bool)) {
                    list_add((((&raw mut (*(entry)).list)) as *mut list_head), (((&raw mut (leaf_list))) as *mut list_head));
                    (*((((&raw mut (leaf_visited))) as *mut bool)).wrapping_offset(((*(entry)).cap_id) as isize)) = ((1 as i32)) != 0;
                    { let __old = tmp_count_total; let __nv = (__old).wrapping_sub(1); tmp_count_total = __nv; __old };
                } else {
                    list_add_tail((((&raw mut (*(entry)).list)) as *mut list_head), (((&raw mut (opt_list))) as *mut list_head));
                    (*((((&raw mut (opt_visited))) as *mut bool)).wrapping_offset(((*(entry)).cap_id) as isize)) = ((1 as i32)) != 0;
                }
                if (!((tmp_count) != 0)) {
                    if ((num_nodes) == (tmp_count_total)) {
                        {
                            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: loop detected in subgraph %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_prepare_dependency_list\0".as_ptr()) as *const u8), num_nodes) };
                            }
                        }
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_error;
                    }
                    num_nodes = tmp_count_total;
                    tmp_count = tmp_count_total;
                }
            }
        }
        if (!((list_empty((((((&raw mut (opt_list))) as *mut list_head)) as *const list_head))) != 0)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: opt_list is not empty\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_prepare_dependency_list\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        list_replace_init((((&raw mut (leaf_list))) as *mut list_head), (((&raw mut (*(inst)).caps_list)) as *mut list_head));
        return (0 as i32);
    } // label: error
    {
        { { let __v: *mut msm_vidc_inst_cap_entry = { {
}
((((((((*((((&raw mut (opt_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; entry = __v; __v }; { let __v: *mut msm_vidc_inst_cap_entry = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; temp = __v; __v } };
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { { let __v: *mut msm_vidc_inst_cap_entry = temp; entry = __v; __v }; { let __v: *mut msm_vidc_inst_cap_entry = { {
}
(((((((((*(temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; temp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (opt_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_4; }
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: opt_list: %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_prepare_dependency_list\0".as_ptr()) as *const u8), cap_name((*(entry)).cap_id)) };
                }
            }
            list_del_init((((&raw mut (*(entry)).list)) as *mut list_head));
            vfree(((entry) as *const core::ffi::c_void));
        }
    }
    {
        { { let __v: *mut msm_vidc_inst_cap_entry = { {
}
((((((((*((((&raw mut (leaf_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; entry = __v; __v }; { let __v: *mut msm_vidc_inst_cap_entry = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; temp = __v; __v } };
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { { let __v: *mut msm_vidc_inst_cap_entry = temp; entry = __v; __v }; { let __v: *mut msm_vidc_inst_cap_entry = { {
}
(((((((((*(temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; temp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (leaf_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_5; }
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: leaf_list: %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_prepare_dependency_list\0".as_ptr()) as *const u8), cap_name((*(entry)).cap_id)) };
                }
            }
            list_del_init((((&raw mut (*(entry)).list)) as *mut list_head));
            vfree(((entry) as *const core::ffi::c_void));
        }
    }
    return rc;
    0 as i32
}

// source line 1063
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_v4l2_properties(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut entry: *mut msm_vidc_inst_cap_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst_cap_entry);
    let mut temp: *mut msm_vidc_inst_cap_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst_cap_entry);
    let mut rc: i32 = (0 as i32);
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s()\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_v4l2_properties\0".as_ptr()) as *const u8)) };
        }
    }
    {
        { { let __v: *mut msm_vidc_inst_cap_entry = { {
}
((((((((*((((&raw mut (*(inst)).caps_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; entry = __v; __v }; { let __v: *mut msm_vidc_inst_cap_entry = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; temp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_vidc_inst_cap_entry = temp; entry = __v; __v }; { let __v: *mut msm_vidc_inst_cap_entry = { {
}
(((((((((*(temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; temp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(inst)).caps_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: cap: id %3u, name %s\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_v4l2_properties\0".as_ptr()) as *const u8), (*(entry)).cap_id, cap_name((*(entry)).cap_id)) };
                }
            }
            rc = msm_vidc_adjust_cap(inst, (*(entry)).cap_id, (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_ctrl), ((b"msm_vidc_adjust_v4l2_properties\0".as_ptr()) as *const u8));
            if (rc) != 0 {
                return rc;
            }
        }
    }
    return rc;
}

// source line 1083
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_v4l2_properties(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut entry: *mut msm_vidc_inst_cap_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst_cap_entry);
    let mut temp: *mut msm_vidc_inst_cap_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst_cap_entry);
    let mut rc: i32 = (0 as i32);
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s()\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_set_v4l2_properties\0".as_ptr()) as *const u8)) };
        }
    }
    {
        { { let __v: *mut msm_vidc_inst_cap_entry = { {
}
((((((((*((((&raw mut (*(inst)).caps_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; entry = __v; __v }; { let __v: *mut msm_vidc_inst_cap_entry = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; temp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_vidc_inst_cap_entry = temp; entry = __v; __v }; { let __v: *mut msm_vidc_inst_cap_entry = { {
}
(((((((((*(temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; temp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(inst)).caps_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            rc = msm_vidc_set_cap(inst, (*(entry)).cap_id, ((b"msm_vidc_set_v4l2_properties\0".as_ptr()) as *const u8));
            if (rc) != 0 {
                return rc;
            }
        }
    }
    return rc;
}

