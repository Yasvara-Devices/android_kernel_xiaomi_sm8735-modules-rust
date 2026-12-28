// ===========================================================================
// LAYER 1: Module Core Logic — sde_vm_event
// Source: qcom/opensource/display-drivers/msm/sde_vm_event.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_register_vm_event: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_register_vm_event ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_unregister_vm_event: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_unregister_vm_event ; .previous");

// source line 10
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_register_vm_event(mut dev: *mut device, mut client_dev: *mut device, mut ops: *mut msm_vm_ops, mut priv_data: *mut core::ffi::c_void) -> i32 {
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    let mut ddev: *mut drm_device = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut drm_device);
    let mut r#priv: *mut msm_drm_private = (((*(ddev)).dev_private) as *mut msm_drm_private);
    let mut client_entry: *mut msm_vm_client_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vm_client_entry);
    if (((!(!(client_dev).is_null()))) || ((!(!(ops).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    client_entry = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut msm_vm_client_entry);
    if (!(!(client_entry).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(r#priv)).vm_client_lock)) as *mut mutex));
    memcpy((((((&raw mut (*(client_entry)).ops)) as *mut msm_vm_ops)) as *mut core::ffi::c_void), ((ops) as *const core::ffi::c_void), (32u64));
    (*(client_entry)).dev = client_dev;
    (*(client_entry)).data = priv_data;
    list_add((((&raw mut (*(client_entry)).list)) as *mut list_head), (((&raw mut (*(r#priv)).vm_client_list)) as *mut list_head));
    mutex_unlock((((&raw mut (*(r#priv)).vm_client_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 39
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_unregister_vm_event(mut dev: *mut device, mut client_dev: *mut device) {
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    let mut ddev: *mut drm_device = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut drm_device);
    let mut r#priv: *mut msm_drm_private = (((*(ddev)).dev_private) as *mut msm_drm_private);
    let mut client_entry: *mut msm_vm_client_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vm_client_entry);
    let mut tmp: *mut msm_vm_client_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vm_client_entry);
    mutex_lock((((&raw mut (*(r#priv)).vm_client_lock)) as *mut mutex));
    {
        { { let __v: *mut msm_vm_client_entry = { {
}
((((((((*((((&raw mut (*(r#priv)).vm_client_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vm_client_entry) }; client_entry = __v; __v }; { let __v: *mut msm_vm_client_entry = { {
}
(((((((((*(client_entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vm_client_entry) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_vm_client_entry = tmp; client_entry = __v; __v }; { let __v: *mut msm_vm_client_entry = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vm_client_entry) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(client_entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(r#priv)).vm_client_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(client_entry)).dev) == (client_dev)) {
                list_del((((&raw mut (*(client_entry)).list)) as *mut list_head));
                kfree(((client_entry) as *const core::ffi::c_void));
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (*(r#priv)).vm_client_lock)) as *mut mutex));
}

