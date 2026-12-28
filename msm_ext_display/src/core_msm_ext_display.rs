// ===========================================================================
// LAYER 1: Module Core Logic — msm_ext_display
// Source: qcom/opensource/mm-drivers/msm_ext_display/src/msm_ext_display.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static msm_ext_disp_supported_cable: [u32; 3] = unsafe { { let mut __init: [u32; 3] = core::mem::zeroed();
__init[0] = (((44 as i32)) as u32);
__init[1] = (((40 as i32)) as u32);
__init[2] = (0 as u32);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static msm_ext_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 109u8;
__init[0].compatible[6] = 115u8;
__init[0].compatible[7] = 109u8;
__init[0].compatible[8] = 45u8;
__init[0].compatible[9] = 101u8;
__init[0].compatible[10] = 120u8;
__init[0].compatible[11] = 116u8;
__init[0].compatible[12] = 45u8;
__init[0].compatible[13] = 100u8;
__init[0].compatible[14] = 105u8;
__init[0].compatible[15] = 115u8;
__init[0].compatible[16] = 112u8;
__init } };
    pub static mut this_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(msm_ext_disp_probe);
__init.remove = Some(msm_ext_disp_remove);
__init.driver.name = ((b"msm-ext-disp\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (msm_ext_dt_match))) as *const of_device_id);
__init } };
}
use __globals::msm_ext_disp_supported_cable;
use __globals::msm_ext_dt_match;
use __globals::this_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_msm_ext_display__of__msm_ext_dt_match\n.set __mod_device_table__kmod_msm_ext_display__of__msm_ext_dt_match, msm_ext_dt_match\n.type __mod_device_table__kmod_msm_ext_display__of__msm_ext_dt_match, %object\n.size __mod_device_table__kmod_msm_ext_display__of__msm_ext_dt_match, 400");
core::arch::global_asm!(".globl init_module\n.set init_module, msm_ext_disp_init");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_ext_disp_register_audio_codec: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_ext_disp_register_audio_codec ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_ext_disp_select_audio_codec: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_ext_disp_select_audio_codec ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_ext_disp_register_intf: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_ext_disp_register_intf ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_ext_disp_deregister_intf: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_ext_disp_deregister_intf ; .previous");

// source line 44
unsafe extern "C" fn msm_ext_disp_extcon_register(mut ext_disp: *mut msm_ext_disp, mut id: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((((!(!(ext_disp).is_null()))) || ((!(!((*(ext_disp)).pdev).is_null()))))) || (((id) >= ((2 as i32))))) {
        { {
}
_printk(((b"\x013%s: invalid params\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_extcon_register\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (*(ext_disp)).audio_sdev)) as *mut *mut extcon_dev)).wrapping_offset((id) as isize)) = devm_extcon_dev_allocate((((&raw mut (*((*(ext_disp)).pdev)).dev)) as *mut device), (((&raw const (msm_ext_disp_supported_cable))) as *const u32));
    if __kforge_is_err((((*((((&raw mut (*(ext_disp)).audio_sdev)) as *mut *mut extcon_dev)).wrapping_offset((id) as isize))) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err((((*((((&raw mut (*(ext_disp)).audio_sdev)) as *mut *mut extcon_dev)).wrapping_offset((id) as isize))) as *const core::ffi::c_void))) as i32);
    }
    ret = devm_extcon_dev_register((((&raw mut (*((*(ext_disp)).pdev)).dev)) as *mut device), (*((((&raw mut (*(ext_disp)).audio_sdev)) as *mut *mut extcon_dev)).wrapping_offset((id) as isize)));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013%s: audio registration failed\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_extcon_register\0".as_ptr()) as *const u8)) };
        return ret;
    }
    (0 as i32);
    return ret;
}

// source line 71
unsafe extern "C" fn msm_ext_disp_extcon_unregister(mut ext_disp: *mut msm_ext_disp, mut id: i32) {
    if (((((!(!(ext_disp).is_null()))) || ((!(!((*(ext_disp)).pdev).is_null()))))) || (((id) >= ((2 as i32))))) {
        { {
}
_printk(((b"\x013%s: Invalid params\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_extcon_unregister\0".as_ptr()) as *const u8)) };
        return;
    }
    devm_extcon_dev_unregister((((&raw mut (*((*(ext_disp)).pdev)).dev)) as *mut device), (*((((&raw mut (*(ext_disp)).audio_sdev)) as *mut *mut extcon_dev)).wrapping_offset((id) as isize)));
}

// source line 83
unsafe extern "C" fn msm_ext_disp_name(mut r#type: u32) -> *const u8 {
    match ((r#type) as i128) {
        40 => '__kf_sw_1: {
            return ((b"EXT_DISPLAY_TYPE_HDMI\0".as_ptr()) as *const u8);
        },
        44 => '__kf_sw_1: {
            return ((b"EXT_DISPLAY_TYPE_DP\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"???\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 94
unsafe extern "C" fn msm_ext_disp_add_intf_data(mut ext_disp: *mut msm_ext_disp, mut data: *mut msm_ext_disp_init_data) -> i32 {
    let mut node: *mut msm_ext_disp_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_list);
    if (((!(!(ext_disp).is_null()))) || ((!(!(data).is_null())))) {
        { {
}
_printk(((b"\x013%s: Invalid params\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_add_intf_data\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    node = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut msm_ext_disp_list);
    if (!(!(node).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(node)).data = data;
    list_add((((&raw mut (*(node)).list)) as *mut list_head), (((&raw mut (*(ext_disp)).display_list)) as *mut list_head));
    (0 as i32);
    return (0 as i32);
}

// source line 119
unsafe extern "C" fn msm_ext_disp_remove_intf_data(mut ext_disp: *mut msm_ext_disp, mut data: *mut msm_ext_disp_init_data) -> i32 {
    let mut node: *mut msm_ext_disp_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_list);
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    if (((!(!(ext_disp).is_null()))) || ((!(!(data).is_null())))) {
        { {
}
_printk(((b"\x013%s: Invalid params\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_remove_intf_data\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        pos = (*((((&raw mut (*(ext_disp)).display_list)) as *mut list_head))).next;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut list_head = (*(pos)).next; pos = __v; __v }; }
            if !((!((list_is_head(((pos) as *const list_head), (((((&raw mut (*(ext_disp)).display_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            node = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_ext_disp_list) };
            if (((*(node)).data) == (data)) {
                list_del(pos);
                (0 as i32);
                kfree(((node) as *const core::ffi::c_void));
                return (0 as i32);
            }
        }
    }
    (0 as i32);
    return (0 as i32);
}

// source line 145
unsafe extern "C" fn msm_ext_disp_get_intf_data(mut ext_disp: *mut msm_ext_disp, mut codec: *mut msm_ext_disp_codec_id, mut data: *mut *mut msm_ext_disp_init_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut node: *mut msm_ext_disp_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_list);
    let mut position: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    '__lbl_end: {
        ret = (0 as i32);
        position = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        if (((((!(!(ext_disp).is_null()))) || ((!(!(data).is_null()))))) || ((!(!(codec).is_null())))) {
            { {
}
_printk(((b"\x013%s: Invalid params\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_get_intf_data\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        (*(data)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_init_data);
        {
            position = (*((((&raw mut (*(ext_disp)).display_list)) as *mut list_head))).next;
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut list_head = (*(position)).next; position = __v; __v }; }
                if !((!((list_is_head(((position) as *const list_head), (((((&raw mut (*(ext_disp)).display_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                node = { {
}
(((((((position) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_ext_disp_list) };
                if ((((((((*((*(node)).data)).codec).r#type) == ((*(codec)).r#type))) && (((((*((*(node)).data)).codec).stream_id) == ((*(codec)).stream_id))))) && (((((*((*(node)).data)).codec).ctrl_id) == ((*(codec)).ctrl_id)))) {
                    (*(data)) = (*(node)).data;
                    break '__kf_loop_1;
                }
            }
        }
        if (!(!((*(data))).is_null())) {
            ret = ((19 as i32)).wrapping_neg();
        }
    } // label: end
    return ret;
    0 as i32
}

// source line 176
unsafe extern "C" fn msm_ext_disp_process_audio(mut ext_disp: *mut msm_ext_disp, mut codec: *mut msm_ext_disp_codec_id, mut new_state: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut state: i32 = 0 as i32;
    let mut audio_sdev: *mut extcon_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut extcon_dev);
    '__lbl_end: {
        ret = (0 as i32);
        if (!(!((*(ext_disp)).ops).is_null())) {
            { {
}
_printk(((b"\x013%s: codec not registered, skip notification\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_process_audio\0".as_ptr()) as *const u8)) };
            ret = ((1 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        audio_sdev = (*((((&raw mut (*(ext_disp)).audio_sdev)) as *mut *mut extcon_dev)).wrapping_offset(((*(codec)).stream_id) as isize));
        state = extcon_get_state(audio_sdev, (*(codec)).r#type);
        if ((state) == ((((!((!((new_state) != 0))))) as i32))) {
            ret = ((17 as i32)).wrapping_neg();
            (0 as i32);
            break '__lbl_end;
        }
        ret = extcon_set_state_sync(audio_sdev, (*(codec)).r#type, (!((!((new_state) != 0)))));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013%s: Failed to set state. Error = %d\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_process_audio\0".as_ptr()) as *const u8), ret) };
        } else {
            (0 as i32);
        }
    } // label: end
    return ret;
    0 as i32
}

// source line 210
unsafe extern "C" fn msm_ext_disp_validate_and_get(mut pdev: *mut platform_device, mut codec: *mut msm_ext_disp_codec_id, mut state: u32) -> *mut msm_ext_disp {
    let mut ext_disp_data: *mut msm_ext_disp_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_data);
    let mut ext_disp: *mut msm_ext_disp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp);
    '__lbl_err: {
        if (!(!(pdev).is_null())) {
            { {
}
_printk(((b"\x013%s: invalid platform device\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_validate_and_get\0".as_ptr()) as *const u8)) };
            break '__lbl_err;
        }
        if (((((((!(!(codec).is_null()))) || ((((*(codec)).r#type) >= ((4294967295 as u32)))))) || ((((((*(codec)).ctrl_id) != ((0 as i32)))) && ((((*(codec)).ctrl_id) != ((1 as i32)))))))) || ((((*(codec)).stream_id) >= ((2 as i32))))) {
            { {
}
_printk(((b"\x013%s: invalid display codec id\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_validate_and_get\0".as_ptr()) as *const u8)) };
            break '__lbl_err;
        }
        if ((((state) < ((0 as u32)))) || (((state) >= ((((2 as i32)) as u32))))) {
            { {
}
_printk(((b"\x013%s: invalid HPD state (%d)\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_validate_and_get\0".as_ptr()) as *const u8), state) };
            break '__lbl_err;
        }
        ext_disp_data = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut msm_ext_disp_data);
        if (!(!(ext_disp_data).is_null())) {
            { {
}
_printk(((b"\x013%s: invalid drvdata\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_validate_and_get\0".as_ptr()) as *const u8)) };
            break '__lbl_err;
        }
        ext_disp = { {
}
(((((((ext_disp_data) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_ext_disp) };
        return ext_disp;
    } // label: err
    return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut msm_ext_disp);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp)
}

// source line 251
unsafe extern "C" fn msm_ext_disp_update_audio_ops(mut ext_disp: *mut msm_ext_disp, mut codec: *mut msm_ext_disp_codec_id) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut data: *mut msm_ext_disp_init_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_init_data);
    '__lbl_end: {
        ret = (0 as i32);
        data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_init_data);
        ret = msm_ext_disp_get_intf_data(ext_disp, codec, (((&raw mut (data))) as *mut *mut msm_ext_disp_init_data));
        if (((ret) != 0) || ((!(!(data).is_null())))) {
            { {
}
_printk(((b"\x013%s: Display not found (%s) ctld (%d) stream (%d)\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_update_audio_ops\0".as_ptr()) as *const u8), msm_ext_disp_name((*(codec)).r#type), (*(codec)).ctrl_id, (*(codec)).stream_id) };
            break '__lbl_end;
        }
        if !((*(ext_disp)).ops).is_null() {
            (*((*(ext_disp)).ops)) = (*(data)).codec_ops;
            (*(ext_disp)).current_codec = (*(codec));
            ((*(ext_disp)).ext_disp_data).intf_pdev = (*(data)).pdev;
            ((*(ext_disp)).ext_disp_data).intf_data = (*(data)).intf_data;
        }
    } // label: end
    return ret;
    0 as i32
}

// source line 278
unsafe extern "C" fn msm_ext_disp_audio_config(mut pdev: *mut platform_device, mut codec: *mut msm_ext_disp_codec_id, mut state: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut ext_disp: *mut msm_ext_disp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp);
    '__lbl_end: {
        ret = (0 as i32);
        ext_disp = msm_ext_disp_validate_and_get(pdev, codec, state);
        if __kforge_is_err(((ext_disp) as *const core::ffi::c_void)) {
            ret = ((__kforge_ptr_err(((ext_disp) as *const core::ffi::c_void))) as i32);
            break '__lbl_end;
        }
        if ((state) == ((((1 as i32)) as u32))) {
            ret = msm_ext_disp_select_audio_codec(pdev, codec);
        } else {
            mutex_lock((((&raw mut (*(ext_disp)).lock)) as *mut mutex));
            if !((*(ext_disp)).ops).is_null() {
                memset((((*(ext_disp)).ops) as *mut core::ffi::c_void), (0 as i32), (56u64));
            }
            (0 as i32);
            ((*(ext_disp)).current_codec).r#type = (4294967295 as u32);
            mutex_unlock((((&raw mut (*(ext_disp)).lock)) as *mut mutex));
        }
    } // label: end
    return ret;
    0 as i32
}

// source line 308
unsafe extern "C" fn msm_ext_disp_audio_notify(mut pdev: *mut platform_device, mut codec: *mut msm_ext_disp_codec_id, mut state: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut ext_disp: *mut msm_ext_disp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp);
    '__lbl_end: {
        ret = (0 as i32);
        ext_disp = msm_ext_disp_validate_and_get(pdev, codec, state);
        if __kforge_is_err(((ext_disp) as *const core::ffi::c_void)) {
            ret = ((__kforge_ptr_err(((ext_disp) as *const core::ffi::c_void))) as i32);
            break '__lbl_end;
        }
        mutex_lock((((&raw mut (*(ext_disp)).lock)) as *mut mutex));
        ret = msm_ext_disp_process_audio(ext_disp, codec, state);
        mutex_unlock((((&raw mut (*(ext_disp)).lock)) as *mut mutex));
    } // label: end
    return ret;
    0 as i32
}

// source line 328
unsafe extern "C" fn msm_ext_disp_ready_for_display(mut ext_disp: *mut msm_ext_disp) {
    let mut ret: i32 = 0 as i32;
    let mut data: *mut msm_ext_disp_init_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_init_data);
    if (!(!(ext_disp).is_null())) {
        { {
}
_printk(((b"\x013%s: invalid input\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_ready_for_display\0".as_ptr()) as *const u8)) };
        return;
    }
    ret = msm_ext_disp_get_intf_data(ext_disp, (((&raw mut (*(ext_disp)).current_codec)) as *mut msm_ext_disp_codec_id), (((&raw mut (data))) as *mut *mut msm_ext_disp_init_data));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013%s: %s not found\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_ready_for_display\0".as_ptr()) as *const u8), msm_ext_disp_name(((*(ext_disp)).current_codec).r#type)) };
        return;
    }
    (*((*(ext_disp)).ops)) = (*(data)).codec_ops;
    ((((*(data)).codec_ops).ready).unwrap_unchecked())((*(ext_disp)).pdev);
}

// source line 350
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_hdmi_register_audio_codec(mut pdev: *mut platform_device, mut ops: *mut msm_ext_disp_audio_codec_ops) -> i32 {
    return msm_ext_disp_register_audio_codec(pdev, ops);
}

// source line 363
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_ext_disp_register_audio_codec(mut pdev: *mut platform_device, mut ops: *mut msm_ext_disp_audio_codec_ops) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut ext_disp: *mut msm_ext_disp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp);
    let mut ext_disp_data: *mut msm_ext_disp_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_data);
    '__lbl_end: {
        ret = (0 as i32);
        ext_disp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp);
        ext_disp_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_data);
        if (((!(!(pdev).is_null()))) || ((!(!(ops).is_null())))) {
            { {
}
_printk(((b"\x013%s: Invalid params\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_register_audio_codec\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        ext_disp_data = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut msm_ext_disp_data);
        if (!(!(ext_disp_data).is_null())) {
            { {
}
_printk(((b"\x013%s: Invalid drvdata\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_register_audio_codec\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        ext_disp = { {
}
(((((((ext_disp_data) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_ext_disp) };
        mutex_lock((((&raw mut (*(ext_disp)).lock)) as *mut mutex));
        if !((*(ext_disp)).ops).is_null() {
            { {
}
_printk(((b"\x013%s: Codec already registered\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_register_audio_codec\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        (*(ext_disp)).ops = ops;
        (0 as i32);
        if (*(ext_disp)).update_audio {
            (*(ext_disp)).update_audio = ((0 as i32)) != 0;
            msm_ext_disp_update_audio_ops(ext_disp, (((&raw mut (*(ext_disp)).current_codec)) as *mut msm_ext_disp_codec_id));
            msm_ext_disp_process_audio(ext_disp, (((&raw mut (*(ext_disp)).current_codec)) as *mut msm_ext_disp_codec_id), (((1 as i32)) as u32));
        }
    } // label: end
    mutex_unlock((((&raw mut (*(ext_disp)).lock)) as *mut mutex));
    if ((((*(ext_disp)).current_codec).r#type) != ((4294967295 as u32))) {
        msm_ext_disp_ready_for_display(ext_disp);
    }
    return ret;
    0 as i32
}

// source line 412
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_ext_disp_select_audio_codec(mut pdev: *mut platform_device, mut codec: *mut msm_ext_disp_codec_id) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut ext_disp: *mut msm_ext_disp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp);
    let mut ext_disp_data: *mut msm_ext_disp_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_data);
    '__lbl_end: {
        ret = (0 as i32);
        ext_disp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp);
        ext_disp_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_data);
        if (((!(!(pdev).is_null()))) || ((!(!(codec).is_null())))) {
            { {
}
_printk(((b"\x013%s: Invalid params\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_select_audio_codec\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        ext_disp_data = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut msm_ext_disp_data);
        if (!(!(ext_disp_data).is_null())) {
            { {
}
_printk(((b"\x013%s: Invalid drvdata\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_select_audio_codec\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        ext_disp = { {
}
(((((((ext_disp_data) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_ext_disp) };
        mutex_lock((((&raw mut (*(ext_disp)).lock)) as *mut mutex));
        if (!(!((*(ext_disp)).ops).is_null())) {
            { {
}
_printk(((b"\x014%s: Codec is not registered\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_select_audio_codec\0".as_ptr()) as *const u8)) };
            (*(ext_disp)).update_audio = ((1 as i32)) != 0;
            (*(ext_disp)).current_codec = (*(codec));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        ret = msm_ext_disp_update_audio_ops(ext_disp, codec);
    } // label: end
    mutex_unlock((((&raw mut (*(ext_disp)).lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 452
unsafe extern "C" fn msm_ext_disp_validate_intf(mut init_data: *mut msm_ext_disp_init_data) -> i32 {
    let mut ops: *mut msm_ext_disp_audio_codec_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_audio_codec_ops);
    if (!(!(init_data).is_null())) {
        { {
}
_printk(((b"\x013%s: Invalid init_data\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_validate_intf\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(init_data)).pdev).is_null())) {
        { {
}
_printk(((b"\x013%s: Invalid display intf pdev\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_validate_intf\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((((*(init_data)).codec).r#type) >= ((4294967295 as u32)))) || (((((((*(init_data)).codec).ctrl_id) != ((0 as i32)))) && (((((*(init_data)).codec).ctrl_id) != ((1 as i32)))))))) || (((((*(init_data)).codec).stream_id) >= ((2 as i32))))) {
        { {
}
_printk(((b"\x013%s: Invalid codec info type(%d), ctrl(%d) stream(%d)\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_validate_intf\0".as_ptr()) as *const u8), ((*(init_data)).codec).r#type, ((*(init_data)).codec).ctrl_id, ((*(init_data)).codec).stream_id) };
        return ((22 as i32)).wrapping_neg();
    }
    ops = (((&raw mut (*(init_data)).codec_ops)) as *mut msm_ext_disp_audio_codec_ops);
    if (((((((((((((!(((*(ops)).audio_info_setup).is_some()))) || ((!(((*(ops)).get_audio_edid_blk).is_some()))))) || ((!(((*(ops)).cable_status).is_some()))))) || ((!(((*(ops)).get_intf_id).is_some()))))) || ((!(((*(ops)).teardown_done).is_some()))))) || ((!(((*(ops)).acknowledge).is_some()))))) || ((!(((*(ops)).ready).is_some())))) {
        { {
}
_printk(((b"\x013%s: Invalid codec operation pointers\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_validate_intf\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 490
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_ext_disp_register_intf(mut pdev: *mut platform_device, mut init_data: *mut msm_ext_disp_init_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut data: *mut msm_ext_disp_init_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_init_data);
    let mut ext_disp: *mut msm_ext_disp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp);
    let mut ext_disp_data: *mut msm_ext_disp_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_data);
    '__lbl_end: {
        ret = (0 as i32);
        data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_init_data);
        ext_disp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp);
        ext_disp_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_data);
        if (((!(!(pdev).is_null()))) || ((!(!(init_data).is_null())))) {
            { {
}
_printk(((b"\x013%s: Invalid params\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_register_intf\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        ext_disp_data = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut msm_ext_disp_data);
        if (!(!(ext_disp_data).is_null())) {
            { {
}
_printk(((b"\x013%s: Invalid drvdata\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_register_intf\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        ext_disp = { {
}
(((((((ext_disp_data) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_ext_disp) };
        mutex_lock((((&raw mut (*(ext_disp)).lock)) as *mut mutex));
        ret = msm_ext_disp_validate_intf(init_data);
        if (ret) != 0 {
            break '__lbl_end;
        }
        ret = msm_ext_disp_get_intf_data(ext_disp, (((&raw mut (*(init_data)).codec)) as *mut msm_ext_disp_codec_id), (((&raw mut (data))) as *mut *mut msm_ext_disp_init_data));
        if (!((ret) != 0)) {
            { {
}
_printk(((b"\x013%s: %s already registered. ctrl(%d) stream(%d)\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_register_intf\0".as_ptr()) as *const u8), msm_ext_disp_name(((*(init_data)).codec).r#type), ((*(init_data)).codec).ctrl_id, ((*(init_data)).codec).stream_id) };
            break '__lbl_end;
        }
        ret = msm_ext_disp_add_intf_data(ext_disp, init_data);
        if (ret) != 0 {
            break '__lbl_end;
        }
        ((*(init_data)).intf_ops).audio_config = Some(msm_ext_disp_audio_config);
        ((*(init_data)).intf_ops).audio_notify = Some(msm_ext_disp_audio_notify);
        (0 as i32);
    } // label: end
    mutex_unlock((((&raw mut (*(ext_disp)).lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 544
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_ext_disp_deregister_intf(mut pdev: *mut platform_device, mut init_data: *mut msm_ext_disp_init_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut ext_disp: *mut msm_ext_disp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp);
    let mut ext_disp_data: *mut msm_ext_disp_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_data);
    '__lbl_end: {
        ret = (0 as i32);
        ext_disp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp);
        ext_disp_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_data);
        if (((!(!(pdev).is_null()))) || ((!(!(init_data).is_null())))) {
            { {
}
_printk(((b"\x013%s: Invalid params\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_deregister_intf\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        ext_disp_data = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut msm_ext_disp_data);
        if (!(!(ext_disp_data).is_null())) {
            { {
}
_printk(((b"\x013%s: Invalid drvdata\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_deregister_intf\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        ext_disp = { {
}
(((((((ext_disp_data) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_ext_disp) };
        mutex_lock((((&raw mut (*(ext_disp)).lock)) as *mut mutex));
        ret = msm_ext_disp_remove_intf_data(ext_disp, init_data);
        if (ret) != 0 {
            break '__lbl_end;
        }
        ((*(init_data)).intf_ops).audio_config = (Option::<unsafe extern "C" fn(*mut platform_device, *mut msm_ext_disp_codec_id, u32) -> i32>::None);
        ((*(init_data)).intf_ops).audio_notify = (Option::<unsafe extern "C" fn(*mut platform_device, *mut msm_ext_disp_codec_id, u32) -> i32>::None);
        (0 as i32);
    } // label: end
    mutex_unlock((((&raw mut (*(ext_disp)).lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 583
unsafe extern "C" fn msm_ext_disp_probe(mut pdev: *mut platform_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut id: i32 = 0 as i32;
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut ext_disp: *mut msm_ext_disp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_end: {
        '__lbl_child_node_failure: {
            ret = (0 as i32);
            of_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
            ext_disp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp);
            if (!(!(pdev).is_null())) {
                { {
}
_printk(((b"\x013%s: No platform device found\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_probe\0".as_ptr()) as *const u8)) };
                ret = ((19 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            of_node = ((*(pdev)).dev).of_node;
            if (!(!(of_node).is_null())) {
                { {
}
_printk(((b"\x013%s: No device node found\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_probe\0".as_ptr()) as *const u8)) };
                ret = ((19 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            ext_disp = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (120u64), (3264 as u32))) as *mut msm_ext_disp);
            if (!(!(ext_disp).is_null())) {
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            platform_set_drvdata(pdev, (((((&raw mut (*(ext_disp)).ext_disp_data)) as *mut msm_ext_disp_data)) as *mut core::ffi::c_void));
            (*(ext_disp)).pdev = pdev;
            {
                id = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
                    if !(((id) < ((2 as i32)))) { break '__kf_loop_1; }
                    ret = msm_ext_disp_extcon_register(ext_disp, id);
                    if (ret) != 0 {
                        break '__lbl_child_node_failure;
                    }
                }
            }
            ret = of_platform_populate(of_node, (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id), (core::ptr::null_mut::<core::ffi::c_void>() as *const of_dev_auxdata), (((&raw mut (*(pdev)).dev)) as *mut device));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013%s: Failed to add child devices. Error = %d\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_probe\0".as_ptr()) as *const u8), ret) };
                break '__lbl_child_node_failure;
            } else {
                (0 as i32);
            }
            {
                __mutex_init((((&raw mut (*(ext_disp)).lock)) as *mut mutex), ((b"&ext_disp->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            INIT_LIST_HEAD((((&raw mut (*(ext_disp)).display_list)) as *mut list_head));
            ((*(ext_disp)).current_codec).r#type = (4294967295 as u32);
            (*(ext_disp)).update_audio = ((0 as i32)) != 0;
            return ret;
        } // label: child_node_failure
        {
            id = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
                if !(((id) < ((2 as i32)))) { break '__kf_loop_2; }
                msm_ext_disp_extcon_unregister(ext_disp, id);
            }
        }
        devm_kfree((((&raw mut (*((*(ext_disp)).pdev)).dev)) as *mut device), ((ext_disp) as *const core::ffi::c_void));
    } // label: end
    return ret;
    0 as i32
}

// source line 642
unsafe extern "C" fn msm_ext_disp_remove(mut pdev: *mut platform_device) {
    let mut ret: i32 = 0 as i32;
    let mut id: i32 = 0 as i32;
    let mut ext_disp: *mut msm_ext_disp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp);
    let mut ext_disp_data: *mut msm_ext_disp_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_data);
    '__lbl_end: {
        ret = (0 as i32);
        ext_disp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp);
        ext_disp_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_data);
        if (!(!(pdev).is_null())) {
            { {
}
_printk(((b"\x013%s: No platform device\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_remove\0".as_ptr()) as *const u8)) };
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        ext_disp_data = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut msm_ext_disp_data);
        if (!(!(ext_disp_data).is_null())) {
            { {
}
_printk(((b"\x013%s: No drvdata found\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_remove\0".as_ptr()) as *const u8)) };
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        ext_disp = { {
}
(((((((ext_disp_data) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_ext_disp) };
        {
            id = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
                if !(((id) < ((2 as i32)))) { break '__kf_loop_1; }
                msm_ext_disp_extcon_unregister(ext_disp, id);
            }
        }
        mutex_destroy((((&raw mut (*(ext_disp)).lock)) as *mut mutex));
        devm_kfree((((&raw mut (*((*(ext_disp)).pdev)).dev)) as *mut device), ((ext_disp) as *const core::ffi::c_void));
    } // label: end
    return;
}

// source line 689
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn msm_ext_disp_init() -> i32 {
    let mut ret: i32 = (0 as i32);
    ret = __platform_driver_register((((&raw mut (this_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"msm_ext_display\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013%s: failed, ret = %d\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_init\0".as_ptr()) as *const u8), ret) };
    }
    return ret;
}

