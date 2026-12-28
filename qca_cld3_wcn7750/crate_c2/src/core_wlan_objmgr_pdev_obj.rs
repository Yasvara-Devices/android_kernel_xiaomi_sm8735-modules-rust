// ===========================================================================
// LAYER 1: Module Core Logic — wlan_objmgr_pdev_obj
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/src/wlan_objmgr_pdev_obj.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_pdev_obj_create: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_pdev_obj_create ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_pdev_obj_delete: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_pdev_obj_delete ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_pdev_component_obj_attach: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_pdev_component_obj_attach ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_pdev_component_obj_detach: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_pdev_component_obj_detach ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_pdev_iterate_obj_list: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_pdev_iterate_obj_list ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_pdev_get_comp_private_obj: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_pdev_get_comp_private_obj ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_pdev_get_ref: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_pdev_get_ref ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_pdev_try_get_ref: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_pdev_try_get_ref ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_pdev_release_ref: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_pdev_release_ref ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_pdev_get_first_vdev: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_pdev_get_first_vdev ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_get_vdev_by_id_from_pdev: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_get_vdev_by_id_from_pdev ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_get_vdev_by_id_from_pdev_no_state: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_get_vdev_by_id_from_pdev_no_state ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_get_vdev_by_macaddr_from_pdev: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_get_vdev_by_macaddr_from_pdev ; .previous");

// source line 40
unsafe extern "C" fn wlan_objmgr_pdev_object_status(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut id: u8 = 0 as u8;
    let mut status: u32 = (0 as u32);
    wlan_pdev_obj_lock(pdev);
    {
        id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
            if !(((((id) as i32)) < ((54 as i32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(pdev)).obj_status)) as *mut u32)).wrapping_offset((id) as isize))) == ((((39 as i32)) as u32))) {
                continue '__kf_loop_1;
            } else {
                if (((*((((&raw mut (*(pdev)).obj_status)) as *mut u32)).wrapping_offset((id) as isize))) == ((((40 as i32)) as u32))) {
                    if (!(!((*((((&raw mut (*(pdev)).pdev_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize))).is_null())) {
                        status = (((40 as i32)) as u32);
                        break '__kf_loop_1;
                    }
                } else {
                    if (((((*((((&raw mut (*(pdev)).obj_status)) as *mut u32)).wrapping_offset((id) as isize))) == ((((2 as i32)) as u32)))) || ((((*((((&raw mut (*(pdev)).obj_status)) as *mut u32)).wrapping_offset((id) as isize))) == ((((16 as i32)) as u32))))) {
                        status = (((16 as i32)) as u32);
                        break '__kf_loop_1;
                    }
                }
            }
        }
    }
    wlan_pdev_obj_unlock(pdev);
    return status;
}

// source line 71
unsafe extern "C" fn wlan_objmgr_pdev_obj_free(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut pdev_id: u8 = 0 as u8;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev obj is NULL\0".as_ptr()) as *const u8), ((b"wlan_objmgr_pdev_obj_free\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
    if ((wlan_objmgr_psoc_pdev_detach(((*(pdev)).pdev_objmgr).wlan_psoc, pdev)) == ((((16 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC PDEV detach failed: pdev-id: %d\0".as_ptr()) as *const u8), ((b"wlan_objmgr_pdev_obj_free\0".as_ptr()) as *const u8), ((pdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    qdf_spinlock_destroy((((&raw mut (*(pdev)).pdev_lock)) as *mut qdf_spinlock));
    wlan_delayed_peer_obj_free_deinit(((pdev) as *mut core::ffi::c_void));
    __qdf_mem_free(((pdev) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 97
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_pdev_obj_create(mut psoc: *mut wlan_objmgr_psoc, mut osdev_priv: *mut pdev_osif_priv) -> *mut wlan_objmgr_pdev {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut id: u8 = 0 as u8;
    let mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>::None);
    let mut s_handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void, u32)> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void, u32)>::None);
    let mut arg: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut obj_status: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"wlan_objmgr_pdev_obj_create\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    }
    pdev = ((__qdf_mem_malloc((1360u64), ((b"wlan_objmgr_pdev_obj_create\0".as_ptr()) as *const u8), (((113 as i32)) as u32))) as *mut wlan_objmgr_pdev);
    if (!(!(pdev).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    }
    (*(pdev)).obj_state = (0 as u32);
    qdf_spinlock_create((((&raw mut (*(pdev)).pdev_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_pdev_obj_create\0".as_ptr()) as *const u8), (119 as i32));
    wlan_delayed_peer_obj_free_init(((pdev) as *mut core::ffi::c_void));
    if ((wlan_objmgr_psoc_pdev_attach(psoc, pdev)) != ((0 as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev psoc attach failed\0".as_ptr()) as *const u8), ((b"wlan_objmgr_pdev_obj_create\0".as_ptr()) as *const u8));
        qdf_spinlock_destroy((((&raw mut (*(pdev)).pdev_lock)) as *mut qdf_spinlock));
        __qdf_mem_free(((pdev) as *mut core::ffi::c_void));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    }
    wlan_minidump_log(((pdev) as *mut core::ffi::c_void), (1360u64), ((psoc) as *mut core::ffi::c_void), (((51 as i32)) as u32), ((b"wlan_objmgr_pdev\0".as_ptr()) as *const u8));
    wlan_pdev_set_psoc(pdev, psoc);
    qdf_list_create((((&raw mut ((*(pdev)).pdev_objmgr).wlan_vdev_list)) as *mut qdf_list_s), (((6 as i32)) as u32));
    ((*(pdev)).pdev_objmgr).wlan_vdev_count = (0 as u8);
    ((*(pdev)).pdev_objmgr).max_vdev_count = (((6 as i32)) as u8);
    ((*(pdev)).pdev_objmgr).wlan_peer_count = (0 as u16);
    ((*(pdev)).pdev_objmgr).temp_peer_count = (0 as u16);
    ((*(pdev)).pdev_objmgr).max_peer_count = wlan_psoc_get_max_peer_count(psoc);
    wlan_pdev_init_mlo_vdev_count(pdev);
    wlan_pdev_init_mlo_bridge_vdev_count(pdev);
    ((*(pdev)).pdev_nif).pdev_ospriv = osdev_priv;
    qdf_atomic_init((((&raw mut ((*(pdev)).pdev_objmgr).ref_cnt)) as *mut atomic_t));
    ((*(pdev)).pdev_objmgr).print_cnt = (0 as u8);
    wlan_objmgr_pdev_get_ref(pdev, (0 as u32));
    {
        id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
            if !(((((id) as i32)) < ((54 as i32)))) { break '__kf_loop_1; }
            handler = (*((((&raw mut (*(g_umac_glb_obj)).pdev_create_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize));
            arg = (*((((&raw mut (*(g_umac_glb_obj)).pdev_create_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize));
            if (handler).is_some() {
                (*((((&raw mut (*(pdev)).obj_status)) as *mut u32)).wrapping_offset((id) as isize)) = ((handler).unwrap_unchecked())(pdev, arg);
            } else {
                (*((((&raw mut (*(pdev)).obj_status)) as *mut u32)).wrapping_offset((id) as isize)) = (((39 as i32)) as u32);
            }
        }
    }
    obj_status = wlan_objmgr_pdev_object_status(pdev);
    if ((obj_status) == ((0 as u32))) {
        (*(pdev)).obj_state = (((1 as i32)) as u32);
        {
            id = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
                if !(((((id) as i32)) < ((54 as i32)))) { break '__kf_loop_2; }
                s_handler = (*((((&raw mut (*(g_umac_glb_obj)).pdev_status_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void, u32)>)).wrapping_offset((id) as isize));
                arg = (*((((&raw mut (*(g_umac_glb_obj)).pdev_status_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize));
                if (s_handler).is_some() {
                    ((s_handler).unwrap_unchecked())(pdev, arg, (0 as u32));
                }
            }
        }
    } else {
        if ((obj_status) == ((((40 as i32)) as u32))) {
            (*(pdev)).obj_state = (((3 as i32)) as u32);
        } else {
            if ((obj_status) == ((((16 as i32)) as u32))) {
                qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV component objects allocation failed\0".as_ptr()) as *const u8), ((b"wlan_objmgr_pdev_obj_create\0".as_ptr()) as *const u8));
                wlan_objmgr_pdev_obj_delete(pdev);
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
            }
        }
    }
    __qdf_trace_noop((((87 as i32)) as u32), ((b"Created pdev %d\0".as_ptr()) as *const u8), ((((*(pdev)).pdev_objmgr).wlan_pdev_id) as i32));
    return pdev;
}

// source line 191
unsafe extern "C" fn wlan_objmgr_pdev_obj_destroy(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut id: u8 = 0 as u8;
    let mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>::None);
    let mut obj_status: u32 = 0 as u32;
    let mut arg: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut pdev_id: u8 = 0 as u8;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_objmgr_pdev_obj_destroy\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wlan_objmgr_notify_destroy(((pdev) as *mut core::ffi::c_void), (((1 as i32)) as u32));
    pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
    wlan_print_pdev_info(pdev);
    __qdf_trace_noop((((87 as i32)) as u32), ((b"Physically deleting pdev %d\0".as_ptr()) as *const u8), ((pdev_id) as i32));
    if (((*(pdev)).obj_state) != ((((6 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV object delete is not invoked pdevid:%d objstate:%d\0".as_ptr()) as *const u8), ((b"wlan_objmgr_pdev_obj_destroy\0".as_ptr()) as *const u8), ((pdev_id) as i32), (*(pdev)).obj_state);
    }
    wlan_minidump_remove(((pdev) as *mut core::ffi::c_void), (1360u64), ((wlan_pdev_get_psoc(pdev)) as *mut core::ffi::c_void), (((51 as i32)) as u32), ((b"wlan_objmgr_pdev\0".as_ptr()) as *const u8));
    {
        id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
            if !(((((id) as i32)) < ((54 as i32)))) { break '__kf_loop_1; }
            handler = (*((((&raw mut (*(g_umac_glb_obj)).pdev_destroy_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize));
            arg = (*((((&raw mut (*(g_umac_glb_obj)).pdev_destroy_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize));
            if (((handler).is_some()) && ((((((*((((&raw mut (*(pdev)).obj_status)) as *mut u32)).wrapping_offset((id) as isize))) == ((0 as u32)))) || ((((*((((&raw mut (*(pdev)).obj_status)) as *mut u32)).wrapping_offset((id) as isize))) == ((((40 as i32)) as u32))))))) {
                (*((((&raw mut (*(pdev)).obj_status)) as *mut u32)).wrapping_offset((id) as isize)) = ((handler).unwrap_unchecked())(pdev, arg);
            } else {
                (*((((&raw mut (*(pdev)).obj_status)) as *mut u32)).wrapping_offset((id) as isize)) = (((39 as i32)) as u32);
            }
        }
    }
    obj_status = wlan_objmgr_pdev_object_status(pdev);
    if ((obj_status) == ((((16 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV component objects destroy failed: pdev-id:%d\0".as_ptr()) as *const u8), ((b"wlan_objmgr_pdev_obj_destroy\0".as_ptr()) as *const u8), ((pdev_id) as i32));
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    if ((obj_status) == ((((40 as i32)) as u32))) {
        (*(pdev)).obj_state = (((4 as i32)) as u32);
        return (((40 as i32)) as u32);
    }
    return wlan_objmgr_pdev_obj_free(pdev);
}

// source line 250
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_pdev_obj_delete(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut print_idx: u8 = 0 as u8;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_objmgr_pdev_obj_delete\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((87 as i32)) as u32), ((b"Logically deleting pdev %d\0".as_ptr()) as *const u8), ((((*(pdev)).pdev_objmgr).wlan_pdev_id) as i32));
    print_idx = ((qdf_get_pidx()) as u8);
    wlan_objmgr_print_ref_ids((((&raw mut ((*(pdev)).pdev_objmgr).ref_id_dbg)) as *mut atomic_t), (((8 as i32)) as u32));
    wlan_pdev_obj_lock(pdev);
    (*(pdev)).obj_state = (((6 as i32)) as u32);
    wlan_pdev_obj_unlock(pdev);
    wlan_objmgr_notify_log_delete(((pdev) as *mut core::ffi::c_void), (((1 as i32)) as u32));
    wlan_objmgr_pdev_release_ref(pdev, (0 as u32));
    return (0 as u32);
}

// source line 282
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_pdev_component_obj_attach(mut pdev: *mut wlan_objmgr_pdev, mut id: u32, mut comp_priv_obj: *mut core::ffi::c_void, mut status: u32) -> u32 {
    let mut i: u8 = 0 as u8;
    let mut s_hlr: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void, u32)> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void, u32)>::None);
    let mut a: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut obj_status: u32 = 0 as u32;
    if ((id) >= ((((54 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: component-id %d is not supported\0".as_ptr()) as *const u8), ((b"wlan_objmgr_pdev_component_obj_attach\0".as_ptr()) as *const u8), id);
        return (((38 as i32)) as u32);
    }
    wlan_pdev_obj_lock(pdev);
    if !((*((((&raw mut (*(pdev)).pdev_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize))).is_null() {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: component-%d already have valid pointer\0".as_ptr()) as *const u8), ((b"wlan_objmgr_pdev_component_obj_attach\0".as_ptr()) as *const u8), id);
        wlan_pdev_obj_unlock(pdev);
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(pdev)).pdev_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = comp_priv_obj;
    (*((((&raw mut (*(pdev)).obj_status)) as *mut u32)).wrapping_offset((id) as isize)) = status;
    wlan_pdev_obj_unlock(pdev);
    if (((*(pdev)).obj_state) != ((((3 as i32)) as u32))) {
        return (0 as u32);
    }
    obj_status = wlan_objmgr_pdev_object_status(pdev);
    if ((obj_status) == ((0 as u32))) {
        (*(pdev)).obj_state = (((1 as i32)) as u32);
    } else {
        if ((obj_status) == ((((16 as i32)) as u32))) {
            (*(pdev)).obj_state = (((7 as i32)) as u32);
        }
    }
    if ((((obj_status) == ((0 as u32)))) || (((obj_status) == ((((16 as i32)) as u32))))) {
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((54 as i32)))) { break '__kf_loop_1; }
                s_hlr = (*((((&raw mut (*(g_umac_glb_obj)).pdev_status_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void, u32)>)).wrapping_offset((i) as isize));
                a = (*((((&raw mut (*(g_umac_glb_obj)).pdev_status_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize));
                if (s_hlr).is_some() {
                    ((s_hlr).unwrap_unchecked())(pdev, a, obj_status);
                }
            }
        }
    }
    return (0 as u32);
}

// source line 342
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_pdev_component_obj_detach(mut pdev: *mut wlan_objmgr_pdev, mut id: u32, mut comp_priv_obj: *mut core::ffi::c_void) -> u32 {
    let mut obj_status: u32 = 0 as u32;
    if ((id) >= ((((54 as i32)) as u32))) {
        return (((38 as i32)) as u32);
    }
    wlan_pdev_obj_lock(pdev);
    if (((*((((&raw mut (*(pdev)).pdev_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize))) != (comp_priv_obj)) {
        (*((((&raw mut (*(pdev)).obj_status)) as *mut u32)).wrapping_offset((id) as isize)) = (((16 as i32)) as u32);
        wlan_pdev_obj_unlock(pdev);
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(pdev)).pdev_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*((((&raw mut (*(pdev)).obj_status)) as *mut u32)).wrapping_offset((id) as isize)) = (0 as u32);
    wlan_pdev_obj_unlock(pdev);
    if (((((*(pdev)).obj_state) == ((((4 as i32)) as u32)))) || ((((*(pdev)).obj_state) == ((((5 as i32)) as u32))))) {
        obj_status = wlan_objmgr_pdev_object_status(pdev);
        if ((obj_status) == ((0 as u32))) {
            if (((*(pdev)).obj_state) == ((((4 as i32)) as u32))) {
                (*(pdev)).obj_state = (((2 as i32)) as u32);
            }
            if (((*(pdev)).obj_state) == ((((5 as i32)) as u32))) {
                (*(pdev)).obj_state = (((1 as i32)) as u32);
            }
        } else {
            if ((obj_status) == ((((16 as i32)) as u32))) {
                if (((*(pdev)).obj_state) == ((((4 as i32)) as u32))) {
                    (*(pdev)).obj_state = (((8 as i32)) as u32);
                }
                if (((*(pdev)).obj_state) == ((((5 as i32)) as u32))) {
                    (*(pdev)).obj_state = (((1 as i32)) as u32);
                }
            }
        }
        if ((((obj_status) == ((0 as u32)))) && ((((*(pdev)).obj_state) == ((((2 as i32)) as u32))))) {
            return wlan_objmgr_pdev_obj_free(pdev);
        }
    }
    return (0 as u32);
}

// source line 413
unsafe extern "C" fn wlan_objmgr_pdev_vdev_iterate_peers(mut pdev: *mut wlan_objmgr_pdev, mut vdev: *mut wlan_objmgr_vdev, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void, *mut core::ffi::c_void)>, mut arg: *mut core::ffi::c_void, mut lock_free_op: u8, mut dbg_id: u32) {
    let mut peer_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_next: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    peer_list = (((&raw mut ((*(vdev)).vdev_objmgr).wlan_peer_list)) as *mut qdf_list_s);
    if !(peer_list).is_null() {
        peer = wlan_vdev_peer_list_peek_active_head(vdev, peer_list, dbg_id);
        '__kf_loop_1: while !(peer).is_null() {
            ((handler).unwrap_unchecked())(pdev, ((peer) as *mut core::ffi::c_void), arg);
            peer_next = wlan_peer_get_next_active_peer_of_vdev(vdev, peer_list, peer, dbg_id);
            wlan_objmgr_peer_release_ref(peer, dbg_id);
            peer = peer_next;
        }
    }
}

// source line 442
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_pdev_iterate_obj_list(mut pdev: *mut wlan_objmgr_pdev, mut obj_type: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void, *mut core::ffi::c_void)>, mut arg: *mut core::ffi::c_void, mut lock_free_op: u8, mut dbg_id: u32) -> u32 {
    let mut objmgr: *mut wlan_objmgr_pdev_objmgr = (((&raw mut (*(pdev)).pdev_objmgr)) as *mut wlan_objmgr_pdev_objmgr);
    let mut vdev_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_next: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    vdev_list = (((&raw mut (*(objmgr)).wlan_vdev_list)) as *mut qdf_list_s);
    match ((obj_type) as i128) {
        2 => '__kf_sw_1: {
            vdev = wlan_pdev_vdev_list_peek_active_head(pdev, vdev_list, dbg_id);
            '__kf_loop_2: while !(vdev).is_null() {
                ((handler).unwrap_unchecked())(pdev, ((vdev) as *mut core::ffi::c_void), arg);
                vdev_next = wlan_vdev_get_next_active_vdev_of_pdev(pdev, vdev_list, vdev, dbg_id);
                wlan_objmgr_vdev_release_ref(vdev, dbg_id);
                vdev = vdev_next;
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            vdev = wlan_pdev_vdev_list_peek_active_head(pdev, vdev_list, dbg_id);
            '__kf_loop_3: while !(vdev).is_null() {
                wlan_objmgr_pdev_vdev_iterate_peers(pdev, vdev, handler, arg, lock_free_op, dbg_id);
                vdev_next = wlan_vdev_get_next_active_vdev_of_pdev(pdev, vdev_list, vdev, dbg_id);
                wlan_objmgr_vdev_release_ref(vdev, dbg_id);
                vdev = vdev_next;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 493
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_trigger_pdev_comp_priv_object_creation(mut pdev: *mut wlan_objmgr_pdev, mut id: u32) -> u32 {
    let mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>::None);
    let mut arg: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut obj_status: u32 = (0 as u32);
    if ((id) >= ((((54 as i32)) as u32))) {
        return (((38 as i32)) as u32);
    }
    wlan_pdev_obj_lock(pdev);
    if !((*((((&raw mut (*(pdev)).pdev_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize))).is_null() {
        wlan_pdev_obj_unlock(pdev);
        return (((16 as i32)) as u32);
    }
    wlan_pdev_obj_unlock(pdev);
    handler = (*((((&raw mut (*(g_umac_glb_obj)).pdev_create_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize));
    arg = (*((((&raw mut (*(g_umac_glb_obj)).pdev_create_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize));
    if (handler).is_some() {
        (*((((&raw mut (*(pdev)).obj_status)) as *mut u32)).wrapping_offset((id) as isize)) = ((handler).unwrap_unchecked())(pdev, arg);
    } else {
        return (((16 as i32)) as u32);
    }
    if (((*(pdev)).obj_state) == ((((1 as i32)) as u32))) {
        obj_status = wlan_objmgr_pdev_object_status(pdev);
        if ((obj_status) == ((((40 as i32)) as u32))) {
            (*(pdev)).obj_state = (((3 as i32)) as u32);
        }
    }
    return obj_status;
}

// source line 534
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_trigger_pdev_comp_priv_object_deletion(mut pdev: *mut wlan_objmgr_pdev, mut id: u32) -> u32 {
    let mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>::None);
    let mut arg: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut obj_status: u32 = (0 as u32);
    if ((id) >= ((((54 as i32)) as u32))) {
        return (((38 as i32)) as u32);
    }
    wlan_pdev_obj_lock(pdev);
    if (!(!((*((((&raw mut (*(pdev)).pdev_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize))).is_null())) {
        wlan_pdev_obj_unlock(pdev);
        return (((16 as i32)) as u32);
    }
    wlan_pdev_obj_unlock(pdev);
    handler = (*((((&raw mut (*(g_umac_glb_obj)).pdev_destroy_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize));
    arg = (*((((&raw mut (*(g_umac_glb_obj)).pdev_destroy_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize));
    if (handler).is_some() {
        (*((((&raw mut (*(pdev)).obj_status)) as *mut u32)).wrapping_offset((id) as isize)) = ((handler).unwrap_unchecked())(pdev, arg);
    } else {
        return (((16 as i32)) as u32);
    }
    if (((*(pdev)).obj_state) == ((((1 as i32)) as u32))) {
        obj_status = wlan_objmgr_pdev_object_status(pdev);
        if ((obj_status) == ((((40 as i32)) as u32))) {
            (*(pdev)).obj_state = (((5 as i32)) as u32);
        }
    }
    return obj_status;
}

// source line 572
unsafe extern "C" fn wlan_obj_pdev_vdevlist_add_tail(mut obj_list: *mut qdf_list_s, mut obj: *mut wlan_objmgr_vdev) {
    qdf_list_insert_back(obj_list, (((&raw mut (*(obj)).vdev_node)) as *mut list_head));
}

// source line 578
unsafe extern "C" fn wlan_obj_pdev_vdevlist_remove_vdev(mut obj_list: *mut qdf_list_s, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut vdev_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    if (!(!(vdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    vdev_node = (((&raw mut (*(vdev)).vdev_node)) as *mut list_head);
    if ((qdf_list_remove_node(obj_list, vdev_node)) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 595
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_pdev_vdev_attach(mut pdev: *mut wlan_objmgr_pdev, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut objmgr: *mut wlan_objmgr_pdev_objmgr = (((&raw mut (*(pdev)).pdev_objmgr)) as *mut wlan_objmgr_pdev_objmgr);
    wlan_pdev_obj_lock(pdev);
    if (((((*(objmgr)).wlan_vdev_count) as i32)) >= ((((*(objmgr)).max_vdev_count) as i32))) {
        wlan_pdev_obj_unlock(pdev);
        return (((16 as i32)) as u32);
    }
    wlan_obj_pdev_vdevlist_add_tail((((&raw mut (*(objmgr)).wlan_vdev_list)) as *mut qdf_list_s), vdev);
    wlan_objmgr_pdev_get_ref(pdev, (0 as u32));
    { let __lp = ((&raw mut (*(objmgr)).wlan_vdev_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    wlan_pdev_obj_unlock(pdev);
    return (0 as u32);
}

// source line 617
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_pdev_vdev_detach(mut pdev: *mut wlan_objmgr_pdev, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut objmgr: *mut wlan_objmgr_pdev_objmgr = (((&raw mut (*(pdev)).pdev_objmgr)) as *mut wlan_objmgr_pdev_objmgr);
    wlan_pdev_obj_lock(pdev);
    if (((((*(objmgr)).wlan_vdev_count) as i32)) == ((0 as i32))) {
        wlan_pdev_obj_unlock(pdev);
        return (((16 as i32)) as u32);
    }
    wlan_obj_pdev_vdevlist_remove_vdev((((&raw mut (*(objmgr)).wlan_vdev_list)) as *mut qdf_list_s), vdev);
    { let __lp = ((&raw mut (*(objmgr)).wlan_vdev_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    wlan_pdev_obj_unlock(pdev);
    wlan_objmgr_pdev_release_ref(pdev, (0 as u32));
    return (0 as u32);
}

// source line 638
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_pdev_get_comp_private_obj(mut pdev: *mut wlan_objmgr_pdev, mut id: u32) -> *mut core::ffi::c_void {
    let mut comp_priv_obj: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if ((id) >= ((((54 as i32)) as u32))) {
        {
            {
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    if (!(!(pdev).is_null())) {
        {
            {
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    comp_priv_obj = (*((((&raw mut (*(pdev)).pdev_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize));
    return comp_priv_obj;
}

// source line 662
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_pdev_get_ref(mut pdev: *mut wlan_objmgr_pdev, mut id: u32) {
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev obj is NULL\0".as_ptr()) as *const u8), ((b"wlan_objmgr_pdev_get_ref\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return;
    }
    qdf_atomic_inc((((&raw mut ((*(pdev)).pdev_objmgr).ref_cnt)) as *mut atomic_t));
    qdf_atomic_inc((((((((&raw mut ((*(pdev)).pdev_objmgr).ref_id_dbg)) as *mut atomic_t)).wrapping_offset((id) as isize))) as *mut atomic_t));
}

// source line 676
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_pdev_try_get_ref(mut pdev: *mut wlan_objmgr_pdev, mut id: u32) -> u32 {
    let mut pdev_id: u8 = 0 as u8;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev obj is NULL\0".as_ptr()) as *const u8), ((b"wlan_objmgr_pdev_try_get_ref\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    wlan_pdev_obj_lock(pdev);
    pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
    if (((*(pdev)).obj_state) != ((((1 as i32)) as u32))) {
        wlan_pdev_obj_unlock(pdev);
        if (((({ let __lp = ((&raw mut ((*(pdev)).pdev_objmgr).print_cnt)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as i32)) <= ((0 as i32))) {
            qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: [Ref id: %d] pdev [%d] is not in Created(st:%d)\0".as_ptr()) as *const u8), ((b"wlan_objmgr_pdev_try_get_ref\0".as_ptr()) as *const u8), id, ((pdev_id) as i32), (*(pdev)).obj_state);
        }
        return (((1 as i32)) as u32);
    }
    wlan_objmgr_pdev_get_ref(pdev, id);
    wlan_pdev_obj_unlock(pdev);
    return (0 as u32);
}

// source line 707
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_pdev_release_ref(mut pdev: *mut wlan_objmgr_pdev, mut id: u32) {
    let mut pdev_id: u8 = 0 as u8;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev obj is NULL\0".as_ptr()) as *const u8), ((b"wlan_objmgr_pdev_release_ref\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return;
    }
    pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
    if (!((qdf_atomic_read((((((((&raw mut ((*(pdev)).pdev_objmgr).ref_id_dbg)) as *mut atomic_t)).wrapping_offset((id) as isize))) as *mut atomic_t))) != 0)) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev (id:%d)ref cnt was not taken by %d\0".as_ptr()) as *const u8), ((b"wlan_objmgr_pdev_release_ref\0".as_ptr()) as *const u8), ((pdev_id) as i32), id);
        wlan_objmgr_print_ref_ids((((&raw mut ((*(pdev)).pdev_objmgr).ref_id_dbg)) as *mut atomic_t), (((1 as i32)) as u32));
        return;
    }
    if (!((qdf_atomic_read((((&raw mut ((*(pdev)).pdev_objmgr).ref_cnt)) as *mut atomic_t))) != 0)) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev ref cnt is 0: pdev-id:%d\0".as_ptr()) as *const u8), ((b"wlan_objmgr_pdev_release_ref\0".as_ptr()) as *const u8), ((pdev_id) as i32));
        return;
    }
    qdf_atomic_dec((((((((&raw mut ((*(pdev)).pdev_objmgr).ref_id_dbg)) as *mut atomic_t)).wrapping_offset((id) as isize))) as *mut atomic_t));
    if (qdf_atomic_dec_and_test((((&raw mut ((*(pdev)).pdev_objmgr).ref_cnt)) as *mut atomic_t))) != 0 {
        wlan_objmgr_pdev_obj_destroy(pdev);
    }
}

// source line 785
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_pdev_get_first_vdev(mut pdev: *mut wlan_objmgr_pdev, mut dbg_id: u32) -> *mut wlan_objmgr_vdev {
    let mut objmgr: *mut wlan_objmgr_pdev_objmgr = (((&raw mut (*(pdev)).pdev_objmgr)) as *mut wlan_objmgr_pdev_objmgr);
    let mut vdev_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut prev_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    wlan_pdev_obj_lock(pdev);
    vdev_list = (((&raw mut (*(objmgr)).wlan_vdev_list)) as *mut qdf_list_s);
    if ((qdf_list_peek_front(vdev_list, (((&raw mut (node))) as *mut *mut list_head))) != ((0 as u32))) {
        wlan_pdev_obj_unlock(pdev);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            vdev = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_objmgr_vdev) };
            if ((wlan_objmgr_vdev_try_get_ref(vdev, dbg_id)) == ((0 as u32))) {
                wlan_pdev_obj_unlock(pdev);
                return vdev;
            }
            prev_node = node;
        }
        if !(((qdf_list_peek_next(vdev_list, prev_node, (((&raw mut (node))) as *mut *mut list_head))) == ((0 as u32)))) { break '__kf_loop_1; }
    }
    wlan_pdev_obj_unlock(pdev);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
}

// source line 825
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_pdev_get_roam_vdev(mut pdev: *mut wlan_objmgr_pdev, mut dbg_id: u32) -> *mut wlan_objmgr_vdev {
    let mut objmgr: *mut wlan_objmgr_pdev_objmgr = (((&raw mut (*(pdev)).pdev_objmgr)) as *mut wlan_objmgr_pdev_objmgr);
    let mut vdev_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut prev_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    wlan_pdev_obj_lock(pdev);
    vdev_list = (((&raw mut (*(objmgr)).wlan_vdev_list)) as *mut qdf_list_s);
    if ((qdf_list_peek_front(vdev_list, (((&raw mut (node))) as *mut *mut list_head))) != ((0 as u32))) {
        wlan_pdev_obj_unlock(pdev);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            vdev = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_objmgr_vdev) };
            if ((wlan_objmgr_vdev_try_get_ref(vdev, dbg_id)) == ((0 as u32))) {
                if wlan_cm_is_vdev_roaming(vdev) {
                    wlan_pdev_obj_unlock(pdev);
                    return vdev;
                }
                wlan_objmgr_vdev_release_ref(vdev, dbg_id);
            }
            prev_node = node;
        }
        if !(((qdf_list_peek_next(vdev_list, prev_node, (((&raw mut (node))) as *mut *mut list_head))) == ((0 as u32)))) { break '__kf_loop_1; }
    }
    wlan_pdev_obj_unlock(pdev);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
}

// source line 907
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_get_vdev_by_id_from_pdev(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut dbg_id: u32) -> *mut wlan_objmgr_vdev {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_next: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut objmgr: *mut wlan_objmgr_pdev_objmgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev_objmgr);
    let mut vdev_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    wlan_pdev_obj_lock(pdev);
    objmgr = (((&raw mut (*(pdev)).pdev_objmgr)) as *mut wlan_objmgr_pdev_objmgr);
    vdev_list = (((&raw mut (*(objmgr)).wlan_vdev_list)) as *mut qdf_list_s);
    vdev = wlan_pdev_vdev_list_peek_head(vdev_list);
    '__kf_loop_1: while !(vdev).is_null() {
        if ((((wlan_vdev_get_id(vdev)) as i32)) == (((vdev_id) as i32))) {
            if ((wlan_objmgr_vdev_try_get_ref(vdev, dbg_id)) != ((0 as u32))) {
                vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
            }
            wlan_pdev_obj_unlock(pdev);
            return vdev;
        }
        vdev_next = wlan_vdev_get_next_vdev_of_pdev(vdev_list, vdev);
        vdev = vdev_next;
    }
    wlan_pdev_obj_unlock(pdev);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
}

// source line 986
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_get_vdev_by_id_from_pdev_no_state(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut dbg_id: u32) -> *mut wlan_objmgr_vdev {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_next: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut objmgr: *mut wlan_objmgr_pdev_objmgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev_objmgr);
    let mut vdev_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    wlan_pdev_obj_lock(pdev);
    objmgr = (((&raw mut (*(pdev)).pdev_objmgr)) as *mut wlan_objmgr_pdev_objmgr);
    vdev_list = (((&raw mut (*(objmgr)).wlan_vdev_list)) as *mut qdf_list_s);
    vdev = wlan_pdev_vdev_list_peek_head(vdev_list);
    '__kf_loop_1: while !(vdev).is_null() {
        if ((((wlan_vdev_get_id(vdev)) as i32)) == (((vdev_id) as i32))) {
            wlan_objmgr_vdev_get_ref(vdev, dbg_id);
            wlan_pdev_obj_unlock(pdev);
            return vdev;
        }
        vdev_next = wlan_vdev_get_next_vdev_of_pdev(vdev_list, vdev);
        vdev = vdev_next;
    }
    wlan_pdev_obj_unlock(pdev);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
}

// source line 1063
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_get_vdev_by_macaddr_from_pdev(mut pdev: *mut wlan_objmgr_pdev, mut macaddr: *const u8, mut dbg_id: u32) -> *mut wlan_objmgr_vdev {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_next: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut objmgr: *mut wlan_objmgr_pdev_objmgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev_objmgr);
    let mut vdev_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    wlan_pdev_obj_lock(pdev);
    objmgr = (((&raw mut (*(pdev)).pdev_objmgr)) as *mut wlan_objmgr_pdev_objmgr);
    vdev_list = (((&raw mut (*(objmgr)).wlan_vdev_list)) as *mut qdf_list_s);
    vdev = wlan_pdev_vdev_list_peek_head(vdev_list);
    '__kf_loop_1: while !(vdev).is_null() {
        if (((0 as i32)) == (qdf_mem_cmp(((wlan_vdev_mlme_get_macaddr(vdev)) as *const core::ffi::c_void), ((macaddr) as *const core::ffi::c_void), (((6 as i32)) as u64)))) {
            if (((0 as u32)) == (wlan_objmgr_vdev_try_get_ref(vdev, dbg_id))) {
                wlan_pdev_obj_unlock(pdev);
                return vdev;
            }
        }
        vdev_next = wlan_vdev_get_next_vdev_of_pdev(vdev_list, vdev);
        vdev = vdev_next;
    }
    wlan_pdev_obj_unlock(pdev);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
}

// source line 1141
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_get_vdev_by_macaddr_from_pdev_no_state(mut pdev: *mut wlan_objmgr_pdev, mut macaddr: *const u8, mut dbg_id: u32) -> *mut wlan_objmgr_vdev {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_next: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut objmgr: *mut wlan_objmgr_pdev_objmgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev_objmgr);
    let mut vdev_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    wlan_pdev_obj_lock(pdev);
    objmgr = (((&raw mut (*(pdev)).pdev_objmgr)) as *mut wlan_objmgr_pdev_objmgr);
    vdev_list = (((&raw mut (*(objmgr)).wlan_vdev_list)) as *mut qdf_list_s);
    vdev = wlan_pdev_vdev_list_peek_head(vdev_list);
    '__kf_loop_1: while !(vdev).is_null() {
        if ((qdf_mem_cmp(((wlan_vdev_mlme_get_macaddr(vdev)) as *const core::ffi::c_void), ((macaddr) as *const core::ffi::c_void), (((6 as i32)) as u64))) == ((0 as i32))) {
            wlan_objmgr_vdev_get_ref(vdev, dbg_id);
            wlan_pdev_obj_unlock(pdev);
            return vdev;
        }
        vdev_next = wlan_vdev_get_next_vdev_of_pdev(vdev_list, vdev);
        vdev = vdev_next;
    }
    wlan_pdev_obj_unlock(pdev);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
}

