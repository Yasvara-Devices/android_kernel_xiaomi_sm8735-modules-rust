// ===========================================================================
// LAYER 1: Module Core Logic — dsi_parser
// Source: qcom/opensource/display-drivers/msm/dsi/dsi_parser.c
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
    pub static dsi_parser_init_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(dsi_parser_write_init);
__init } };
    pub static dsi_parser_node_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(dsi_parser_read_node);
__init.write = Some(dsi_parser_write_node);
__init } };
}
use __globals::dsi_parser_init_fops;
use __globals::dsi_parser_node_fops;

// source line 56
unsafe extern "C" fn dsi_parser_count(mut buf: *mut u8, mut item: i32) -> i32 {
    let mut count: i32 = (0 as i32);
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            buf = strnchr(((buf) as *const u8), strlen(((buf) as *const u8)), item);
            if !(buf).is_null() {
                { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            }
        }
        if !(!({ let __old = buf; let __nv = (__old).wrapping_offset(1); buf = __nv; __old }).is_null()) { break '__kf_loop_1; }
    }
    return count;
}

// source line 69
unsafe extern "C" fn dsi_parser_clear_tail(mut buf: *mut u8) -> *mut u8 {
    let mut size: i32 = 0 as i32;
    let mut end: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    '__lbl_exit: {
        size = ((strlen(((buf) as *const u8))) as i32);
        if (!((size) != 0)) {
            break '__lbl_exit;
        }
        end = ((buf).wrapping_offset((size) as isize)).wrapping_offset((((1 as i32)) as isize).wrapping_neg());
        '__kf_loop_1: while ((((end) >= (buf))) && ((((((*(end))) as i32)) == ((42 as i32))))) {
            { let __old = end; let __nv = (__old).wrapping_offset(-1); end = __nv; __old };
        }
        (*((end).wrapping_offset(((1 as i32)) as isize))) = (0 as u8);
    } // label: exit
    return buf;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 86
unsafe extern "C" fn dsi_parser_strim(mut buf: *mut u8) -> *mut u8 {
    strreplace(buf, (((42 as i32)) as u8), (((32 as i32)) as u8));
    return strim(buf);
}

// source line 93
unsafe extern "C" fn dsi_parser_get_data(mut start: *mut u8, mut end: *mut u8, mut str: *mut u8) -> *mut u8 {
    strsep((((&raw mut (str))) as *mut *mut u8), ((start) as *const u8));
    if !(str).is_null() {
        return dsi_parser_clear_tail(strsep((((&raw mut (str))) as *mut *mut u8), ((end) as *const u8)));
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
}

// source line 102
unsafe extern "C" fn dsi_parser_get_tuples_data(mut prop: *mut dsi_parser_prop, mut str: *mut u8) -> bool {
    let mut middle_of_tx: bool = ((0 as i32)) != 0;
    if (!(!(str).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid input\n\0".as_ptr()) as *const u8));
        return middle_of_tx;
    }
    '__kf_loop_1: while !(str).is_null() {
        let mut out: *mut u8 = strsep((((&raw mut (str))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
        if ((!(str).is_null()) || ((((middle_of_tx) as i32)) != 0)) {
            middle_of_tx = ((1 as i32)) != 0;
            (*((*(prop)).items).wrapping_offset(({ let __lp = ((&raw mut (*(prop)).len)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = dsi_parser_strim(out);
        }
    }
    return middle_of_tx;
}

// source line 125
unsafe extern "C" fn dsi_parser_get_strings(mut dev: *mut device, mut prop: *mut dsi_parser_prop, mut str: *mut u8) -> bool {
    let mut middle_of_tx: bool = false;
    let mut i: i32 = 0 as i32;
    let mut count: i32 = 0 as i32;
    let mut out: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    '__lbl_end: {
        middle_of_tx = ((0 as i32)) != 0;
        i = (0 as i32);
        count = (0 as i32);
        if (!(!(str).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid input\n\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        if (!((dsi_parser_count(str, (34 as i32))) != 0)) {
            break '__lbl_end;
        }
        count = dsi_parser_count(str, (44 as i32));
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: count=%d\n\0".as_ptr()) as *const u8), count);
        if (!((count) != 0)) {
            (*(prop)).value = dsi_parser_get_data(((b"\"\0".as_ptr()) as *mut u8), ((b"\"\0".as_ptr()) as *mut u8), str);
            (*(prop)).r#type = (0 as u32);
            middle_of_tx = ((if !((*(prop)).value).is_null() { (1 as i32) } else { (0 as i32) })) != 0;
            break '__lbl_end;
        }
        { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
        (*(prop)).items = ((devm_kzalloc(dev, ((count) as u64), (3264 as u32))) as *mut *mut u8);
        if (!(!((*(prop)).items).is_null())) {
            break '__lbl_end;
        }
        (*(prop)).r#type = (((1 as i32)) as u32);
        '__kf_loop_1: while !(str).is_null() {
            out = strsep((((&raw mut (str))) as *mut *mut u8), ((b",\0".as_ptr()) as *const u8));
            if ((((!(str).is_null()) || ((((middle_of_tx) as i32)) != 0))) && (((i) < (count)))) {
                (*((*(prop)).items).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = dsi_parser_get_data(((b"\"\0".as_ptr()) as *mut u8), ((b"\"\0".as_ptr()) as *mut u8), out);
                { let __lp = ((&raw mut (*(prop)).len)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                middle_of_tx = ((1 as i32)) != 0;
            }
        }
    } // label: end
    return middle_of_tx;
    false
}

// source line 174
unsafe extern "C" fn dsi_parser_get_tuples(mut dev: *mut device, mut prop: *mut dsi_parser_prop, mut str: *mut u8) -> bool {
    let mut middle_of_tx: bool = ((0 as i32)) != 0;
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (!(!(str).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid input\n\0".as_ptr()) as *const u8));
        return middle_of_tx;
    }
    '__kf_loop_1: while !(str).is_null() {
        let mut out: *mut u8 = strsep((((&raw mut (str))) as *mut *mut u8), ((b",\0".as_ptr()) as *const u8));
        if ((!(str).is_null()) || ((((middle_of_tx) as i32)) != 0)) {
            data = dsi_parser_get_data(((b"<\0".as_ptr()) as *mut u8), ((b">\0".as_ptr()) as *mut u8), out);
            middle_of_tx = ((1 as i32)) != 0;
            dsi_parser_get_tuples_data(prop, data);
        }
    }
    return middle_of_tx;
}

// source line 199
unsafe extern "C" fn dsi_parser_get_int_value(mut prop: *mut dsi_parser_prop, mut forced_base: i32) {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(prop)).len))) { break '__kf_loop_1; }
            let mut base: i32 = 0 as i32;
            let mut val: i32 = 0 as i32;
            let mut to_int: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            let mut tmp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            let mut item: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
            sized_strscpy((((&raw mut (item))) as *mut u8), (((*((*(prop)).items).wrapping_offset((i) as isize))) as *const u8), (((128 as i32)) as u64));
            tmp = (((&raw mut (item))) as *mut u8);
            if (forced_base) != 0 {
                base = forced_base;
            } else {
                to_int = strsep((((&raw mut (tmp))) as *mut *mut u8), ((b"x\0".as_ptr()) as *const u8));
                if (!(!(tmp).is_null())) {
                    tmp = to_int;
                    base = (10 as i32);
                } else {
                    base = (16 as i32);
                }
            }
            if (kstrtoint(((tmp) as *const u8), ((base) as u32), (((&raw mut (val))) as *mut i32))) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: error converting %s at %d\n\0".as_ptr()) as *const u8), tmp, i);
                continue '__kf_loop_1;
            }
            (*((*(prop)).value).wrapping_offset((i) as isize)) = ((((val) & ((255 as i32)))) as u8);
        }
    }
}

// source line 237
unsafe extern "C" fn dsi_parser_parse_prop(mut dev: *mut device, mut prop: *mut dsi_parser_prop, mut buf: *mut u8) -> bool {
    let mut found: bool = false;
    let mut out: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf_len: u64 = 0 as u64;
    let mut out5: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut out6: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    '__lbl_end: {
        found = ((0 as i32)) != 0;
        out = strsep((((&raw mut (buf))) as *mut *mut u8), ((b"=\0".as_ptr()) as *const u8));
        if (((!(!(out).is_null()))) || ((!(!(buf).is_null())))) {
            break '__lbl_end;
        }
        buf_len = strlen(((buf) as *const u8));
        (*(prop)).raw = ((devm_kzalloc(dev, ((buf_len).wrapping_add((((1 as i32)) as u64))), (3264 as u32))) as *mut u8);
        if (!(!((*(prop)).raw).is_null())) {
            break '__lbl_end;
        }
        sized_strscpy((*(prop)).raw, ((buf) as *const u8), ((buf_len).wrapping_add((((1 as i32)) as u64))));
        found = ((1 as i32)) != 0;
        (*(prop)).name = dsi_parser_strim(out);
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: RAW: %s: %s\n\0".as_ptr()) as *const u8), (*(prop)).name, (*(prop)).raw);
        (*(prop)).len = (0 as i32);
        if dsi_parser_get_strings(dev, prop, buf) {
            break '__lbl_end;
        }
        (*(prop)).items = ((devm_kzalloc(dev, ((strlen(((buf) as *const u8))).wrapping_mul((((2 as i32)) as u64))), (3264 as u32))) as *mut *mut u8);
        if (!(!((*(prop)).items).is_null())) {
            break '__lbl_end;
        }
        if dsi_parser_get_tuples(dev, prop, buf) {
            (*(prop)).value = ((devm_kzalloc(dev, (((*(prop)).len) as u64), (3264 as u32))) as *mut u8);
            if !((*(prop)).value).is_null() {
                (*(prop)).r#type = (((3 as i32)) as u32);
                dsi_parser_get_int_value(prop, (0 as i32));
            }
            break '__lbl_end;
        }
        (*(prop)).value = dsi_parser_get_data(((b"<\0".as_ptr()) as *mut u8), ((b">\0".as_ptr()) as *mut u8), buf);
        if !((*(prop)).value).is_null() {
            if dsi_parser_get_tuples_data(prop, (*(prop)).value) {
                (*(prop)).value = ((devm_kzalloc(dev, (((*(prop)).len) as u64), (3264 as u32))) as *mut u8);
                if !((*(prop)).value).is_null() {
                    (*(prop)).r#type = (((2 as i32)) as u32);
                    dsi_parser_get_int_value(prop, (0 as i32));
                }
                break '__lbl_end;
            } else {
                (*((*(prop)).items).wrapping_offset(({ let __lp = ((&raw mut (*(prop)).len)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(prop)).value;
            }
            break '__lbl_end;
        }
        (*(prop)).value = dsi_parser_get_data(((b"[\0".as_ptr()) as *mut u8), ((b"]\0".as_ptr()) as *mut u8), buf);
        if !((*(prop)).value).is_null() {
            if (!(!((*(prop)).items).is_null())) {
                break '__lbl_end;
            }
            out5 = (*(prop)).value;
            '__kf_loop_1: while ((!(out5).is_null()) && ((strlen(((out5) as *const u8))) != 0)) {
                out6 = strsep((((&raw mut (out5))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
                out6 = dsi_parser_strim(out6);
                if ((!(out6).is_null()) && ((strlen(((out6) as *const u8))) != 0)) {
                    (*((*(prop)).items).wrapping_offset(({ let __lp = ((&raw mut (*(prop)).len)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = out6;
                }
            }
            (*(prop)).value = ((devm_kzalloc(dev, (((*(prop)).len) as u64), (3264 as u32))) as *mut u8);
            if !((*(prop)).value).is_null() {
                (*(prop)).r#type = (((4 as i32)) as u32);
                dsi_parser_get_int_value(prop, (16 as i32));
            }
        } else {
            found = ((0 as i32)) != 0;
        }
    } // label: end
    return found;
    false
}

// source line 323
unsafe extern "C" fn dsi_parser_clean_name(mut name: *mut u8) -> *mut u8 {
    let mut clean_name: *mut u8 = name;
    if (!(!(name).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid input\n\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    '__kf_loop_1: while !(name).is_null() {
        clean_name = strsep((((&raw mut (name))) as *mut *mut u8), ((b";\0".as_ptr()) as *const u8));
    }
    return dsi_parser_strim(clean_name);
}

// source line 338
unsafe extern "C" fn dsi_parser_get_blob(mut buf: *mut *mut u8, mut has_child: *mut bool) -> *mut u8 {
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut start: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    '__lbl_end: {
        data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        start = (*(buf));
        data = strpbrk((((*(buf))) as *const u8), ((b"{}\0".as_ptr()) as *const u8));
        if (!(!(data).is_null())) {
            break '__lbl_end;
        }
        if (((((*(data))) as i32)) == ((123 as i32))) {
            (*(has_child)) = ((1 as i32)) != 0;
        }
        if (*(has_child)) {
            '__kf_loop_1: while ((data) != ((*(buf)))) {
                { let __old = data; let __nv = (__old).wrapping_offset(-1); data = __nv; __old };
                if (((((*(data))) as i32)) == ((59 as i32))) {
                    { let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old };
                    (*(data)) = (0 as u8);
                    (*(buf)) = (data).wrapping_offset(((1 as i32)) as isize);
                    break '__kf_loop_1;
                }
            }
        } else {
            (*(data)) = (0 as u8);
            (*(buf)) = (data).wrapping_offset(((1 as i32)) as isize);
        }
    } // label: end
    return start;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 368
unsafe extern "C" fn dsi_parser_find_nodes(mut dev: *mut device, mut buf: *mut *mut u8) -> *mut dsi_parser_node {
    let mut node: *mut dsi_parser_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_node);
    let mut cnode: *mut dsi_parser_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_node);
    let mut name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut has_child: bool = false;
    '__lbl_end: {
        node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_node);
        cnode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_node);
        has_child = ((0 as i32)) != 0;
        if (((!(!(buf).is_null()))) || ((!(!((*(buf))).is_null())))) {
            break '__lbl_end;
        }
        data = strpbrk((((*(buf))) as *const u8), ((b"{}\0".as_ptr()) as *const u8));
        if (!(!(data).is_null())) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: {} not found\n\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        if (((((*(data))) as i32)) == ((125 as i32))) {
            (*(buf)) = (data).wrapping_offset(((1 as i32)) as isize);
            break '__lbl_end;
        }
        name = strsep(buf, ((b"{\0".as_ptr()) as *const u8));
        if ((!((*(buf))).is_null()) && (!(name).is_null())) {
            node = ((devm_kzalloc(dev, (200u64), (3264 as u32))) as *mut dsi_parser_node);
            if (!(!(node).is_null())) {
                break '__lbl_end;
            }
            (*(node)).name = dsi_parser_clean_name(name);
            (*(node)).data = dsi_parser_get_blob(buf, (((&raw mut (has_child))) as *mut bool));
            if (!(has_child)) {
                break '__lbl_end;
            }
            '__kf_loop_1: loop {
                '__kf_dw_1: {
                    cnode = dsi_parser_find_nodes(dev, buf);
                    if ((!(cnode).is_null()) && ((((*(node)).children_count) < ((20 as i32))))) {
                        (*((((&raw mut (*(node)).child)) as *mut *mut dsi_parser_node)).wrapping_offset(({ let __lp = ((&raw mut (*(node)).children_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = cnode;
                    }
                }
                if !(!(cnode).is_null()) { break '__kf_loop_1; }
            }
        }
    } // label: end
    return node;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_node)
}

// source line 413
unsafe extern "C" fn dsi_parser_count_properties(mut node: *mut dsi_parser_node) {
    let mut count: i32 = 0 as i32;
    if ((!(node).is_null()) && ((strlen((((*(node)).data) as *const u8))) != 0)) {
        (*(node)).prop_count = dsi_parser_count((*(node)).data, (59 as i32));
        {
            count = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
                if !(((count) < ((*(node)).children_count))) { break '__kf_loop_1; }
                dsi_parser_count_properties((*((((&raw mut (*(node)).child)) as *mut *mut dsi_parser_node)).wrapping_offset((count) as isize)));
            }
        }
    }
}

// source line 425
unsafe extern "C" fn dsi_parser_get_properties(mut dev: *mut device, mut node: *mut dsi_parser_node) {
    let mut count: i32 = 0 as i32;
    if (!(!(node).is_null())) {
        return;
    }
    if ((*(node)).prop_count) != 0 {
        let mut i: i32 = (0 as i32);
        let mut buf: *mut u8 = (*(node)).data;
        (*(node)).prop = ((devm_kcalloc(dev, (((*(node)).prop_count) as u64), (40u64), (3264 as u32))) as *mut dsi_parser_prop);
        if (!(!((*(node)).prop).is_null())) {
            return;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(node)).prop_count))) { break '__kf_loop_1; }
                let mut out: *mut u8 = strsep((((&raw mut (buf))) as *mut *mut u8), ((b";\0".as_ptr()) as *const u8));
                let mut prop: *mut dsi_parser_prop = (((((*(node)).prop).wrapping_offset((i) as isize))) as *mut dsi_parser_prop);
                if (((!(!(out).is_null()))) || ((!(!(prop).is_null())))) {
                    continue '__kf_loop_1;
                }
                if (!(dsi_parser_parse_prop(dev, prop, out))) {
                    let mut out1: *mut u8 = strsep((((&raw mut (out))) as *mut *mut u8), ((b"}\0".as_ptr()) as *const u8));
                    if (!(!(out1).is_null())) {
                        continue '__kf_loop_1;
                    }
                    out1 = dsi_parser_strim(out1);
                    if (((!(!(out).is_null()))) && ((strlen(((out1) as *const u8))) != 0)) {
                        (*(prop)).name = out1;
                        (*(prop)).value = ((b"1\0".as_ptr()) as *mut u8);
                    }
                }
            }
        }
    }
    {
        count = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
            if !(((count) < ((*(node)).children_count))) { break '__kf_loop_2; }
            dsi_parser_get_properties(dev, (*((((&raw mut (*(node)).child)) as *mut *mut dsi_parser_node)).wrapping_offset((count) as isize)));
        }
    }
}

// source line 470
unsafe extern "C" fn dsi_parser_search_property(mut node: *mut dsi_parser_node, mut name: *const u8) -> *mut dsi_parser_prop {
    let mut i: i32 = (0 as i32);
    let mut prop: *mut dsi_parser_prop = (*(node)).prop;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(node)).prop_count))) { break '__kf_loop_1; }
            if ((!(((*(prop).wrapping_offset((i) as isize))).name).is_null()) && ((!((strcmp(((((*(prop).wrapping_offset((i) as isize))).name) as *const u8), name)) != 0)))) {
                return ((((prop).wrapping_offset((i) as isize))) as *mut dsi_parser_prop);
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_prop);
}

// source line 486
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_parser_find_property(mut np: *const device_node, mut name: *const u8, mut lenp: *mut i32) -> *mut property {
    let mut node: *mut dsi_parser_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_node);
    let mut prop: *mut dsi_parser_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_prop);
    '__lbl_end: {
        node = ((np) as *mut dsi_parser_node);
        prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_prop);
        if (((((!(!(node).is_null()))) || ((!(!(name).is_null()))))) || ((!(!(lenp).is_null())))) {
            break '__lbl_end;
        }
        prop = dsi_parser_search_property(node, name);
        if (!(!(prop).is_null())) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s not found\n\0".as_ptr()) as *const u8), name);
            break '__lbl_end;
        }
        if !(lenp).is_null() {
            if (((*(prop)).r#type) == ((((4 as i32)) as u32))) {
                (*(lenp)) = (*(prop)).len;
            } else {
                if (((((*(prop)).r#type) == ((((3 as i32)) as u32)))) || ((((*(prop)).r#type) == ((((2 as i32)) as u32))))) {
                    (*(lenp)) = (((((((*(prop)).len) as u64)).wrapping_mul((4u64)))) as i32);
                } else {
                    (*(lenp)) = ((((strlen((((*(prop)).raw) as *const u8))).wrapping_add((((1 as i32)) as u64)))) as i32);
                }
            }
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s len=%d\n\0".as_ptr()) as *const u8), name, (*(lenp)));
        }
    } // label: end
    return ((prop) as *mut property);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut property)
}

// source line 517
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_parser_read_bool(mut np: *const device_node, mut propname: *const u8) -> bool {
    let mut node: *mut dsi_parser_node = ((np) as *mut dsi_parser_node);
    let mut prop_set: bool = ((if !(dsi_parser_search_property(node, propname)).is_null() { (1 as i32) } else { (0 as i32) })) != 0;
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s=%s\n\0".as_ptr()) as *const u8), propname, (if (((prop_set) as i32)) != 0 { ((b"set\0".as_ptr()) as *mut u8) } else { ((b"not set\0".as_ptr()) as *mut u8) }));
    return prop_set;
}

// source line 530
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_parser_read_string(mut np: *const device_node, mut propname: *const u8, mut out_string: *mut *const u8) -> i32 {
    let mut node: *mut dsi_parser_node = ((np) as *mut dsi_parser_node);
    let mut prop: *mut dsi_parser_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_prop);
    let mut property: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rc: i32 = (0 as i32);
    prop = dsi_parser_search_property(node, propname);
    if (!(!(prop).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s not found\n\0".as_ptr()) as *const u8), propname);
        rc = ((22 as i32)).wrapping_neg();
    } else {
        property = (*(prop)).value;
    }
    (*(out_string)) = ((property) as *const u8);
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s=%s\n\0".as_ptr()) as *const u8), propname, (*(out_string)));
    return rc;
}

// source line 552
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_parser_read_u64(mut np: *const device_node, mut propname: *const u8, mut out_value: *mut u64) -> i32 {
    return ((22 as i32)).wrapping_neg();
}

// source line 558
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_parser_read_u32(mut np: *const device_node, mut propname: *const u8, mut out_value: *mut u32) -> i32 {
    let mut node: *mut dsi_parser_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_node);
    let mut prop: *mut dsi_parser_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_prop);
    let mut property: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut to_int: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut item: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    let mut rc: i32 = 0 as i32;
    let mut base: i32 = 0 as i32;
    '__lbl_end: {
        node = ((np) as *mut dsi_parser_node);
        rc = (0 as i32);
        prop = dsi_parser_search_property(node, propname);
        if (!(!(prop).is_null())) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s not found\n\0".as_ptr()) as *const u8), propname);
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (!(!((*(prop)).value).is_null())) {
            break '__lbl_end;
        }
        sized_strscpy((((&raw mut (item))) as *mut u8), (((*(prop)).value) as *const u8), (((128 as i32)) as u64));
        property = (((&raw mut (item))) as *mut u8);
        to_int = strsep((((&raw mut (property))) as *mut *mut u8), ((b"x\0".as_ptr()) as *const u8));
        if (!(!(property).is_null())) {
            property = to_int;
            base = (10 as i32);
        } else {
            base = (16 as i32);
        }
        rc = kstrtoint(((property) as *const u8), ((base) as u32), ((out_value) as *mut i32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: prop=%s error(%d) converting %s, base=%d\n\0".as_ptr()) as *const u8), propname, rc, property, base);
            break '__lbl_end;
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s=%d\n\0".as_ptr()) as *const u8), propname, (*(out_value)));
    } // label: end
    return rc;
    0 as i32
}

// source line 599
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_parser_read_u32_index(mut np: *const device_node, mut propname: *const u8, mut index: u32, mut out_value: *mut u32) -> i32 {
    let mut node: *mut dsi_parser_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_node);
    let mut prop: *mut dsi_parser_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_prop);
    let mut property: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut to_int: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut item: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    let mut rc: i32 = 0 as i32;
    let mut base: i32 = 0 as i32;
    '__lbl_end: {
        node = ((np) as *mut dsi_parser_node);
        rc = (0 as i32);
        prop = dsi_parser_search_property(node, propname);
        if (!(!(prop).is_null())) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s not found\n\0".as_ptr()) as *const u8), propname);
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if ((index) >= ((((*(prop)).len) as u32))) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        sized_strscpy((((&raw mut (item))) as *mut u8), (((*((*(prop)).items).wrapping_offset((index) as isize))) as *const u8), (((128 as i32)) as u64));
        property = (((&raw mut (item))) as *mut u8);
        to_int = strsep((((&raw mut (property))) as *mut *mut u8), ((b"x\0".as_ptr()) as *const u8));
        if (!(!(property).is_null())) {
            property = to_int;
            base = (10 as i32);
        } else {
            base = (16 as i32);
        }
        rc = kstrtoint(((property) as *const u8), ((base) as u32), ((out_value) as *mut i32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: prop=%s error(%d) converting %s, base=%d\n\0".as_ptr()) as *const u8), propname, rc, property, base);
            break '__lbl_end;
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s=%d\n\0".as_ptr()) as *const u8), propname, (*(out_value)));
    } // label: end
    return rc;
    0 as i32
}

// source line 642
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_parser_read_u32_array(mut np: *const device_node, mut propname: *const u8, mut out_values: *mut u32, mut sz: u64) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut node: *mut dsi_parser_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_node);
    let mut prop: *mut dsi_parser_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_prop);
    let mut base: i32 = 0 as i32;
    let mut val: i32 = 0 as i32;
    let mut item: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    let mut to_int: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tmp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    '__lbl_end: {
        rc = (0 as i32);
        node = ((np) as *mut dsi_parser_node);
        prop = dsi_parser_search_property(node, propname);
        if (!(!(prop).is_null())) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s not found\n\0".as_ptr()) as *const u8), propname);
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(prop)).len))) { break '__kf_loop_1; }
                sized_strscpy((((&raw mut (item))) as *mut u8), (((*((*(prop)).items).wrapping_offset((i) as isize))) as *const u8), (((128 as i32)) as u64));
                tmp = (((&raw mut (item))) as *mut u8);
                to_int = strsep((((&raw mut (tmp))) as *mut *mut u8), ((b"x\0".as_ptr()) as *const u8));
                if (!(!(tmp).is_null())) {
                    tmp = to_int;
                    base = (10 as i32);
                } else {
                    base = (16 as i32);
                }
                rc = kstrtoint(((tmp) as *const u8), ((base) as u32), (((&raw mut (val))) as *mut i32));
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: prop=%s error(%d) converting %s(%d), base=%d\n\0".as_ptr()) as *const u8), propname, rc, tmp, i, base);
                    continue '__kf_loop_1;
                }
                (*({ let __old = out_values; let __nv = (__old).wrapping_offset(1); out_values = __nv; __old })) = ((val) as u32);
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: [%d]=%d\n\0".as_ptr()) as *const u8), propname, i, (*((out_values).wrapping_offset((((1 as i32)) as isize).wrapping_neg()))));
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 690
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_parser_get_property(mut np: *const device_node, mut name: *const u8, mut lenp: *mut i32) -> *const core::ffi::c_void {
    let mut node: *mut dsi_parser_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_node);
    let mut prop: *mut dsi_parser_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_prop);
    let mut property: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    '__lbl_end: {
        node = ((np) as *mut dsi_parser_node);
        property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        prop = dsi_parser_search_property(node, name);
        if (!(!(prop).is_null())) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s not found\n\0".as_ptr()) as *const u8), name);
            break '__lbl_end;
        }
        property = (*(prop)).value;
        if (((*(prop)).r#type) == ((0 as u32))) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s=%s\n\0".as_ptr()) as *const u8), name, property);
        }
        if !(lenp).is_null() {
            if (((*(prop)).r#type) == ((((4 as i32)) as u32))) {
                (*(lenp)) = (*(prop)).len;
            } else {
                if (((((*(prop)).r#type) == ((((3 as i32)) as u32)))) || ((((*(prop)).r#type) == ((((2 as i32)) as u32))))) {
                    (*(lenp)) = (((((((*(prop)).len) as u64)).wrapping_mul((4u64)))) as i32);
                } else {
                    (*(lenp)) = ((((strlen((((*(prop)).raw) as *const u8))).wrapping_add((((1 as i32)) as u64)))) as i32);
                }
            }
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s len=%d\n\0".as_ptr()) as *const u8), name, (*(lenp)));
        }
    } // label: end
    return ((property) as *const core::ffi::c_void);
    (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void)
}

// source line 723
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_parser_get_child_by_name(mut np: *const device_node, mut name: *const u8) -> *mut device_node {
    let mut index: i32 = 0 as i32;
    let mut node: *mut dsi_parser_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_node);
    let mut matched_node: *mut dsi_parser_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_node);
    let mut child_node: *mut dsi_parser_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_node);
    '__lbl_end: {
        index = (0 as i32);
        node = ((np) as *mut dsi_parser_node);
        matched_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_node);
        if (((!(!(node).is_null()))) || ((!(((*(node)).children_count) != 0)))) {
            break '__lbl_end;
        }
        '__kf_loop_1: loop {
            '__kf_dw_1: {
                child_node = (*((((&raw mut (*(node)).child)) as *mut *mut dsi_parser_node)).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize));
                if (!(!(child_node).is_null())) {
                    break '__lbl_end;
                }
                if (!((strcmp((((*(child_node)).name) as *const u8), name)) != 0)) {
                    matched_node = child_node;
                    break '__kf_loop_1;
                }
            }
            if !(((index) < ((*(node)).children_count))) { break '__kf_loop_1; }
        }
    } // label: end
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: %s\n\0".as_ptr()) as *const u8), name, (if !(matched_node).is_null() { ((b"found\0".as_ptr()) as *mut u8) } else { ((b"not found\0".as_ptr()) as *mut u8) }));
    return ((matched_node) as *mut device_node);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)
}

// source line 750
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_parser_get_node_by_name(mut node: *mut dsi_parser_node, mut name: *mut u8) -> *mut dsi_parser_node {
    let mut count: i32 = 0 as i32;
    let mut matched_node: *mut dsi_parser_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_node);
    '__lbl_end: {
        count = (0 as i32);
        matched_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_node);
        if (!(!(node).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: node is null\n\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        if (!((strcmp((((*(node)).name) as *const u8), ((name) as *const u8))) != 0)) {
            matched_node = node;
            break '__lbl_end;
        }
        {
            count = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
                if !(((count) < ((*(node)).children_count))) { break '__kf_loop_1; }
                matched_node = dsi_parser_get_node_by_name((*((((&raw mut (*(node)).child)) as *mut *mut dsi_parser_node)).wrapping_offset((count) as isize)), name);
                if !(matched_node).is_null() {
                    break '__kf_loop_1;
                }
            }
        }
    } // label: end
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: %s\n\0".as_ptr()) as *const u8), name, (if !(matched_node).is_null() { ((b"found\0".as_ptr()) as *mut u8) } else { ((b"not found\0".as_ptr()) as *mut u8) }));
    return matched_node;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_node)
}

// source line 779
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_parser_get_child_count(mut np: *const device_node) -> i32 {
    let mut node: *mut dsi_parser_node = ((np) as *mut dsi_parser_node);
    let mut count: i32 = (0 as i32);
    if !(node).is_null() {
        count = (*(node)).children_count;
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: node %s child count=%d\n\0".as_ptr()) as *const u8), (*(node)).name, count);
    }
    return count;
}

// source line 792
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_parser_get_next_child(mut np: *const device_node, mut prev: *mut device_node) -> *mut device_node {
    let mut index: i32 = 0 as i32;
    let mut parent: *mut dsi_parser_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_node);
    let mut prev_child: *mut dsi_parser_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_node);
    let mut matched_node: *mut dsi_parser_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_node);
    let mut child_node: *mut dsi_parser_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_node);
    '__lbl_end: {
        index = (0 as i32);
        parent = ((np) as *mut dsi_parser_node);
        prev_child = ((prev) as *mut dsi_parser_node);
        matched_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_node);
        if (((!(!(parent).is_null()))) || ((!(((*(parent)).children_count) != 0)))) {
            break '__lbl_end;
        }
        '__kf_loop_1: loop {
            '__kf_dw_1: {
                child_node = (*((((&raw mut (*(parent)).child)) as *mut *mut dsi_parser_node)).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize));
                if (!(!(child_node).is_null())) {
                    break '__lbl_end;
                }
                if (!(!(prev).is_null())) {
                    matched_node = child_node;
                    break '__lbl_end;
                }
                if (!((strcmp((((*(child_node)).name) as *const u8), (((*(prev_child)).name) as *const u8))) != 0)) {
                    if ((index) < ((*(parent)).children_count)) {
                        matched_node = (*((((&raw mut (*(parent)).child)) as *mut *mut dsi_parser_node)).wrapping_offset((index) as isize));
                    }
                    break '__kf_loop_1;
                }
            }
            if !(((index) < ((*(parent)).children_count))) { break '__kf_loop_1; }
        }
    } // label: end
    if !(matched_node).is_null() {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: next child: %s\n\0".as_ptr()) as *const u8), (*(matched_node)).name);
    }
    return ((matched_node) as *mut device_node);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)
}

// source line 827
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_parser_count_u32_elems(mut np: *const device_node, mut propname: *const u8) -> i32 {
    let mut count: i32 = 0 as i32;
    let mut node: *mut dsi_parser_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_node);
    let mut prop: *mut dsi_parser_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_prop);
    '__lbl_end: {
        count = (0 as i32);
        node = ((np) as *mut dsi_parser_node);
        prop = dsi_parser_search_property(node, propname);
        if (!(!(prop).is_null())) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s not found\n\0".as_ptr()) as *const u8), propname);
            break '__lbl_end;
        }
        count = (*(prop)).len;
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: prop %s has %d items\n\0".as_ptr()) as *const u8), (*(prop)).name, count);
    } // label: end
    return count;
    0 as i32
}

// source line 847
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_parser_count_strings(mut np: *const device_node, mut propname: *const u8) -> i32 {
    let mut count: i32 = 0 as i32;
    let mut node: *mut dsi_parser_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_node);
    let mut prop: *mut dsi_parser_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_prop);
    '__lbl_end: {
        count = (0 as i32);
        node = ((np) as *mut dsi_parser_node);
        prop = dsi_parser_search_property(node, propname);
        if (!(!(prop).is_null())) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s not found\n\0".as_ptr()) as *const u8), propname);
            break '__lbl_end;
        }
        if (((*(prop)).r#type) == ((((1 as i32)) as u32))) {
            count = (*(prop)).len;
        } else {
            if (((*(prop)).r#type) == ((0 as u32))) {
                count = (1 as i32);
            }
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: prop %s has %d items\n\0".as_ptr()) as *const u8), (*(prop)).name, count);
    } // label: end
    return count;
    0 as i32
}

// source line 870
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_parser_read_string_index(mut np: *const device_node, mut propname: *const u8, mut index: i32, mut output: *mut *const u8) -> i32 {
    let mut node: *mut dsi_parser_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_node);
    let mut prop: *mut dsi_parser_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_prop);
    '__lbl_end: {
        node = ((np) as *mut dsi_parser_node);
        prop = dsi_parser_search_property(node, propname);
        if (!(!(prop).is_null())) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s not found\n\0".as_ptr()) as *const u8), propname);
            break '__lbl_end;
        }
        if (((*(prop)).r#type) != ((((1 as i32)) as u32))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: not a string array property\n\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        if ((index) >= ((*(prop)).len)) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: out of bond index %d\n\0".as_ptr()) as *const u8), index);
            break '__lbl_end;
        }
        (*(output)) = (((*((*(prop)).items).wrapping_offset((index) as isize))) as *const u8);
        return (0 as i32);
    } // label: end
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 901
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_parser_get_named_gpio(mut np: *const device_node, mut propname: *const u8, mut index: i32) -> i32 {
    let mut gpio: i32 = ((22 as i32)).wrapping_neg();
    dsi_parser_read_u32(np, propname, (((((&raw mut (gpio))) as *mut i32)) as *mut u32));
    return gpio;
}

// source line 915
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_parser_get_head_node(mut r#in: *mut core::ffi::c_void, mut data: *const u8, mut size: u32) -> *mut core::ffi::c_void {
    let mut parser: *mut dsi_parser = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    '__lbl_err: {
        parser = ((r#in) as *mut dsi_parser);
        if (((((!(!(parser).is_null()))) || ((!(!(data).is_null()))))) || ((!((size) != 0)))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid input\n\0".as_ptr()) as *const u8));
            break '__lbl_err;
        }
        (*(parser)).buf = ((devm_kzalloc((*(parser)).dev, ((((size).wrapping_add((((1 as i32)) as u32)))) as u64), (3264 as u32))) as *mut u8);
        if (!(!((*(parser)).buf).is_null())) {
            break '__lbl_err;
        }
        buf = (*(parser)).buf;
        memcpy(((buf) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), ((size) as u64));
        (*(buf).wrapping_offset((size) as isize)) = (0 as u8);
        strreplace(buf, (((10 as i32)) as u8), (((32 as i32)) as u8));
        strreplace(buf, (((9 as i32)) as u8), (((42 as i32)) as u8));
        (*(parser)).head_node = dsi_parser_find_nodes((*(parser)).dev, (((&raw mut (buf))) as *mut *mut u8));
        if (!(!((*(parser)).head_node).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: could not get head node\n\0".as_ptr()) as *const u8));
            devm_kfree((*(parser)).dev, (((*(parser)).buf) as *const core::ffi::c_void));
            break '__lbl_err;
        }
        dsi_parser_count_properties((*(parser)).head_node);
        dsi_parser_get_properties((*(parser)).dev, (*(parser)).head_node);
        (*(parser)).current_node = (*(parser)).head_node;
        return (((*(parser)).head_node) as *mut core::ffi::c_void);
    } // label: err
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 955
unsafe extern "C" fn dsi_parser_read_file(mut parser: *mut dsi_parser, mut buf: *mut *const u8, mut size: *mut u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        rc = (0 as i32);
        release_firmware((*(parser)).fw);
        rc = request_firmware((((&raw mut (*(parser)).fw)) as *mut *const firmware), (((((&raw mut (*(parser)).file_name)) as *mut u8)) as *const u8), (*(parser)).dev);
        if (((rc) != 0) || ((!(!((*(parser)).fw).is_null())))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: couldn't read firmware\n\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        (*(buf)) = (*((*(parser)).fw)).data;
        (*(size)) = (((*((*(parser)).fw)).size) as u32);
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: file %s: size %zd\n\0".as_ptr()) as *const u8), (((&raw mut (*(parser)).file_name)) as *mut u8), (*((*(parser)).fw)).size);
    } // label: end
    return rc;
    0 as i32
}

// source line 977
unsafe extern "C" fn dsi_parser_free_mem(mut dev: *mut device, mut node: *mut dsi_parser_node) {
    let mut i: i32 = (0 as i32);
    if (!(!(node).is_null())) {
        return;
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: node=%s, prop_count=%d\n\0".as_ptr()) as *const u8), (*(node)).name, (*(node)).prop_count);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(node)).prop_count))) { break '__kf_loop_1; }
            let mut prop: *mut dsi_parser_prop = (((((*(node)).prop).wrapping_offset((i) as isize))) as *mut dsi_parser_prop);
            if (!(!(prop).is_null())) {
                continue '__kf_loop_1;
            }
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: deleting prop=%s\n\0".as_ptr()) as *const u8), (*(prop)).name);
            if !((*(prop)).items).is_null() {
                devm_kfree(dev, (((*(prop)).items) as *const core::ffi::c_void));
            }
            if !((*(prop)).raw).is_null() {
                devm_kfree(dev, (((*(prop)).raw) as *const core::ffi::c_void));
            }
            if (((((((((*(prop)).r#type) == ((((3 as i32)) as u32)))) || ((((*(prop)).r#type) == ((((2 as i32)) as u32)))))) || ((((*(prop)).r#type) == ((((4 as i32)) as u32)))))) && (!((*(prop)).value).is_null())) {
                devm_kfree(dev, (((*(prop)).value) as *const core::ffi::c_void));
            }
        }
    }
    if !((*(node)).prop).is_null() {
        devm_kfree(dev, (((*(node)).prop) as *const core::ffi::c_void));
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(node)).children_count))) { break '__kf_loop_2; }
            dsi_parser_free_mem(dev, (*((((&raw mut (*(node)).child)) as *mut *mut dsi_parser_node)).wrapping_offset((i) as isize)));
        }
    }
    devm_kfree(dev, ((node) as *const core::ffi::c_void));
}

// source line 1016
unsafe extern "C" fn dsi_parser_write_init(mut file: *mut file, mut user_buff: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut parser: *mut dsi_parser = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser);
    let mut data: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut size: u32 = 0 as u32;
    let mut buf: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: u64 = 0 as u64;
    let mut __UNIQUE_ID_x__719: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__720: u64 = 0 as u64;
    '__lbl_end: {
        parser = (((*(file)).private_data) as *mut dsi_parser);
        data = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
        size = (0 as u32);
        len = (0 as u64);
        if (!(!(parser).is_null())) {
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        if ((*(ppos))) != 0 {
            return (0 as i64);
        }
        len = { let mut __UNIQUE_ID_x__719: u64 = count;
let mut __UNIQUE_ID_y__720: u64 = (((31 as i32)) as u64);
(if ((__UNIQUE_ID_x__719) < (__UNIQUE_ID_y__720)) { __UNIQUE_ID_x__719 } else { __UNIQUE_ID_y__720 }) };
        if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buff) as *const core::ffi::c_void), len)) != 0 {
            break '__lbl_end;
        }
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize)) = (0 as u8);
        if ((sscanf((((((&raw mut (buf))) as *mut u8)) as *const u8), ((b"%31s\0".as_ptr()) as *const u8), (((&raw mut (*(parser)).file_name)) as *mut u8))) != ((1 as i32))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to get val\n\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        if (dsi_parser_read_file(parser, (((&raw mut (data))) as *mut *const u8), (((&raw mut (size))) as *mut u32))) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to read file\n\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        dsi_parser_free_mem((*(parser)).dev, (*(parser)).head_node);
        if !((*(parser)).buf).is_null() {
            devm_kfree((*(parser)).dev, (((*(parser)).buf) as *const core::ffi::c_void));
            (*(parser)).buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        }
        (*(parser)).head_node = ((dsi_parser_get_head_node(((parser) as *mut core::ffi::c_void), data, size)) as *mut dsi_parser_node);
        if (!(!((*(parser)).head_node).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse data\n\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
    } // label: end
    return ((len) as i64);
    0 as i64
}

// source line 1064
unsafe extern "C" fn dsi_parser_read_node(mut file: *mut file, mut user_buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut max_size: i32 = 0 as i32;
    let mut parser: *mut dsi_parser = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser);
    let mut node: *mut dsi_parser_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_node);
    let mut prop: *mut dsi_parser_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_prop);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut delim: u8 = 0 as u8;
    '__lbl_error: {
        '__lbl_buffer_overflow: {
            buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            len = (0 as i32);
            max_size = (4096 as i32);
            parser = (((*(file)).private_data) as *mut dsi_parser);
            if (!(!(parser).is_null())) {
                return ((((19 as i32)).wrapping_neg()) as i64);
            }
            if ((*(ppos))) != 0 {
                return ((len) as i64);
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
            if (!(!(buf).is_null())) {
                return ((((12 as i32)).wrapping_neg()) as i64);
            }
            node = (*(parser)).current_node;
            if (!(!(node).is_null())) {
                len = ((22 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            prop = (*(node)).prop;
            { let __old = len; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((len) as isize), ((((max_size).wrapping_sub(len))) as u64), ((b"node name=%s\n\0".as_ptr()) as *const u8), (*(node)).name)); len = __nv; __nv };
            if ((len) == (max_size)) {
                break '__lbl_buffer_overflow;
            }
            { let __old = len; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((len) as isize), ((((max_size).wrapping_sub(len))) as u64), ((b"children count=%d\n\0".as_ptr()) as *const u8), (*(node)).children_count)); len = __nv; __nv };
            if ((len) == (max_size)) {
                break '__lbl_buffer_overflow;
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(node)).children_count))) { break '__kf_loop_1; }
                    { let __old = len; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((len) as isize), ((((max_size).wrapping_sub(len))) as u64), ((b"child[%d]=%s\n\0".as_ptr()) as *const u8), i, (*((*((((&raw mut (*(node)).child)) as *mut *mut dsi_parser_node)).wrapping_offset((i) as isize)))).name)); len = __nv; __nv };
                    if ((len) == (max_size)) {
                        break '__lbl_buffer_overflow;
                    }
                }
            }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(node)).prop_count))) { break '__kf_loop_2; }
                    if (!(!(((*(prop).wrapping_offset((i) as isize))).name).is_null())) {
                        continue '__kf_loop_2;
                    }
                    { let __old = len; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((len) as isize), ((((max_size).wrapping_sub(len))) as u64), ((b"property=%s\n\0".as_ptr()) as *const u8), ((*(prop).wrapping_offset((i) as isize))).name)); len = __nv; __nv };
                    if ((len) == (max_size)) {
                        break '__lbl_buffer_overflow;
                    }
                    if !(((*(prop).wrapping_offset((i) as isize))).value).is_null() {
                        if ((((*(prop).wrapping_offset((i) as isize))).r#type) == ((0 as u32))) {
                            { let __old = len; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((len) as isize), ((((max_size).wrapping_sub(len))) as u64), ((b"value=%s\n\0".as_ptr()) as *const u8), ((*(prop).wrapping_offset((i) as isize))).value)); len = __nv; __nv };
                            if ((len) == (max_size)) {
                                break '__lbl_buffer_overflow;
                            }
                        } else {
                            {
                                j = (0 as i32);
                                let mut __kf_first_3: bool = true;
                                '__kf_loop_3: loop {
                                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                    if !(((j) < (((*(prop).wrapping_offset((i) as isize))).len))) { break '__kf_loop_3; }
                                    { let __old = len; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((len) as isize), ((((max_size).wrapping_sub(len))) as u64), ((b"%x\0".as_ptr()) as *const u8), (((*(((*(prop).wrapping_offset((i) as isize))).value).wrapping_offset((j) as isize))) as i32))); len = __nv; __nv };
                                    if ((len) == (max_size)) {
                                        break '__lbl_buffer_overflow;
                                    }
                                }
                            }
                            { let __old = len; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((len) as isize), ((((max_size).wrapping_sub(len))) as u64), ((b"\n\0".as_ptr()) as *const u8))); len = __nv; __nv };
                            if ((len) == (max_size)) {
                                break '__lbl_buffer_overflow;
                            }
                        }
                    }
                    if (((*(prop).wrapping_offset((i) as isize))).len) != 0 {
                        { let __old = len; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((len) as isize), ((((max_size).wrapping_sub(len))) as u64), ((b"items:\n\0".as_ptr()) as *const u8))); len = __nv; __nv };
                        if ((len) == (max_size)) {
                            break '__lbl_buffer_overflow;
                        }
                    }
                    {
                        j = (0 as i32);
                        let mut __kf_first_4: bool = true;
                        '__kf_loop_4: loop {
                            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((j) < (((*(prop).wrapping_offset((i) as isize))).len))) { break '__kf_loop_4; }
                            if (((j) != 0) && ((!(({ let __a: i32 = j; let __b: i32 = (10 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0)))) {
                                delim = (((10 as i32)) as u8);
                            } else {
                                delim = (((32 as i32)) as u8);
                            }
                            { let __old = len; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((len) as isize), ((((max_size).wrapping_sub(len))) as u64), ((b"%s%c\0".as_ptr()) as *const u8), (*(((*(prop).wrapping_offset((i) as isize))).items).wrapping_offset((j) as isize)), ((delim) as i32))); len = __nv; __nv };
                            if ((len) == (max_size)) {
                                break '__lbl_buffer_overflow;
                            }
                        }
                    }
                    { let __old = len; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((len) as isize), ((((max_size).wrapping_sub(len))) as u64), ((b"\n\n\0".as_ptr()) as *const u8))); len = __nv; __nv };
                    if ((len) == (max_size)) {
                        break '__lbl_buffer_overflow;
                    }
                }
            }
        } // label: buffer_overflow
        if (simple_read_from_buffer(((user_buff) as *mut core::ffi::c_void), count, ppos, ((buf) as *const core::ffi::c_void), ((len) as u64))) != 0 {
            len = ((14 as i32)).wrapping_neg();
            break '__lbl_error;
        }
    } // label: error
    kfree(((buf) as *const core::ffi::c_void));
    return ((len) as i64);
    0 as i64
}

// source line 1175
unsafe extern "C" fn dsi_parser_write_node(mut file: *mut file, mut user_buff: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut parser: *mut dsi_parser = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser);
    let mut buf: [u8; 512] = core::mem::zeroed::<[u8; 512]>();
    let mut len: u64 = 0 as u64;
    let mut __UNIQUE_ID_x__721: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__722: u64 = 0 as u64;
    '__lbl_end: {
        parser = (((*(file)).private_data) as *mut dsi_parser);
        len = (0 as u64);
        if (!(!(parser).is_null())) {
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        if ((*(ppos))) != 0 {
            return (0 as i64);
        }
        len = { let mut __UNIQUE_ID_x__721: u64 = count;
let mut __UNIQUE_ID_y__722: u64 = (((511 as i32)) as u64);
(if ((__UNIQUE_ID_x__721) < (__UNIQUE_ID_y__722)) { __UNIQUE_ID_x__721 } else { __UNIQUE_ID_y__722 }) };
        if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buff) as *const core::ffi::c_void), len)) != 0 {
            break '__lbl_end;
        }
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize)) = (0 as u8);
        strreplace((((&raw mut (buf))) as *mut u8), (((10 as i32)) as u8), (((32 as i32)) as u8));
        if (!((strcmp(((strim((((&raw mut (buf))) as *mut u8))) as *const u8), ((b"head_node\0".as_ptr()) as *const u8))) != 0)) {
            (*(parser)).current_node = (*(parser)).head_node;
        } else {
            (*(parser)).current_node = dsi_parser_get_node_by_name((*(parser)).head_node, strim((((&raw mut (buf))) as *mut u8)));
        }
    } // label: end
    return ((len) as i64);
    0 as i64
}

// source line 1217
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_parser_dbg_init(mut parser: *mut core::ffi::c_void, mut parent_dir: *mut dentry) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dir: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut file: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    '__lbl_end: {
        '__lbl_dbg: {
            rc = (0 as i32);
            if (((!(!(parser).is_null()))) || ((!(!(parent_dir).is_null())))) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid input\n\0".as_ptr()) as *const u8));
                break '__lbl_end;
            }
            dir = debugfs_create_dir(((b"parser\0".as_ptr()) as *const u8), parent_dir);
            if IS_ERR_OR_NULL(((dir) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err(((dir) as *const core::ffi::c_void))) as i32);
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to create parser debugfs\n\0".as_ptr()) as *const u8));
                break '__lbl_end;
            }
            file = debugfs_create_file_full(((b"init\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, parser, (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (dsi_parser_init_fops))) as *const file_operations));
            if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to create init debugfs\n\0".as_ptr()) as *const u8));
                break '__lbl_dbg;
            }
            file = debugfs_create_file_full(((b"node\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, parser, (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (dsi_parser_node_fops))) as *const file_operations));
            if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to create init debugfs\n\0".as_ptr()) as *const u8));
                break '__lbl_dbg;
            }
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: success\n\0".as_ptr()) as *const u8));
            return (0 as i32);
        } // label: dbg
        debugfs_remove(dir);
    } // label: end
    return rc;
    0 as i32
}

// source line 1261
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_parser_get(mut dev: *mut device) -> *mut core::ffi::c_void {
    let mut rc: i32 = 0 as i32;
    let mut parser: *mut dsi_parser = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser);
    '__lbl_end: {
        rc = (0 as i32);
        parser = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser);
        if (!(!(dev).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid data\n\0".as_ptr()) as *const u8));
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        parser = ((devm_kzalloc(dev, (72u64), (3264 as u32))) as *mut dsi_parser);
        if (!(!(parser).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        (*(parser)).dev = dev;
        sized_strscpy((((&raw mut (*(parser)).file_name)) as *mut u8), ((b"dsi_prop\0".as_ptr()) as *const u8), (32 as u64));
        return ((parser) as *mut core::ffi::c_void);
    } // label: end
    return __kforge_err_ptr((((rc) as i64)) as i64);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 1287
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_parser_put(mut data: *mut core::ffi::c_void) {
    let mut parser: *mut dsi_parser = ((data) as *mut dsi_parser);
    if (!(!(parser).is_null())) {
        return;
    }
    dsi_parser_free_mem((*(parser)).dev, (*(parser)).head_node);
    devm_kfree((*(parser)).dev, (((*(parser)).buf) as *const core::ffi::c_void));
    devm_kfree((*(parser)).dev, ((parser) as *const core::ffi::c_void));
}

