// ===========================================================================
// LAYER 1: Module Core Logic — wlan_objmgr_psoc_obj
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/src/wlan_objmgr_psoc_obj.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_t51_string_from_dbgid"]
    fn string_from_dbgid(id: u32) -> *const u8;
}

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_psoc_obj_create: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_psoc_obj_create ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_psoc_obj_delete: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_psoc_obj_delete ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_psoc_component_obj_attach: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_psoc_component_obj_attach ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_psoc_component_obj_detach: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_psoc_component_obj_detach ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_iterate_obj_list: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_iterate_obj_list ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_iterate_obj_list_all: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_iterate_obj_list_all ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_get_pdev_by_id: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_get_pdev_by_id ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_get_vdev_by_id_from_psoc: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_get_vdev_by_id_from_psoc ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_get_vdev_by_id_from_psoc_no_state: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_get_vdev_by_id_from_psoc_no_state ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_get_vdev_by_id_from_psoc_not_log_del: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_get_vdev_by_id_from_psoc_not_log_del ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_get_vdev_by_macaddr_from_psoc: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_get_vdev_by_macaddr_from_psoc ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_get_vdev_by_macaddr_from_psoc_no_state: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_get_vdev_by_macaddr_from_psoc_no_state ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_get_peer: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_get_peer ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_get_peer_by_mac: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_get_peer_by_mac ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_get_peer_by_mac_n_vdev_no_state: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_get_peer_by_mac_n_vdev_no_state ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_get_peer_by_mac_n_vdev: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_get_peer_by_mac_n_vdev ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_get_peer_nolock: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_get_peer_nolock ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_get_peer_no_state: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_get_peer_no_state ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_populate_logically_deleted_peerlist_by_mac_n_vdev: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_populate_logically_deleted_peerlist_by_mac_n_vdev ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_psoc_get_comp_private_obj: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_psoc_get_comp_private_obj ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_psoc_get_ref: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_psoc_get_ref ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_psoc_try_get_ref: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_psoc_try_get_ref ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_psoc_release_ref: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_psoc_release_ref ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_print_ref_all_objects_per_psoc: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_print_ref_all_objects_per_psoc ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_psoc_check_for_pdev_leaks: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_psoc_check_for_pdev_leaks ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_psoc_check_for_vdev_leaks: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_psoc_check_for_vdev_leaks ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_psoc_check_for_peer_leaks: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_psoc_check_for_peer_leaks ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_psoc_check_for_leaks: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_psoc_check_for_leaks ; .previous");

// source line 42
unsafe extern "C" fn wlan_objmgr_psoc_object_status(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut id: u8 = 0 as u8;
    let mut status: u32 = (0 as u32);
    wlan_psoc_obj_lock(psoc);
    {
        id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
            if !(((((id) as i32)) < ((54 as i32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(psoc)).obj_status)) as *mut u32)).wrapping_offset((id) as isize))) == ((((39 as i32)) as u32))) {
                continue '__kf_loop_1;
            } else {
                if (((*((((&raw mut (*(psoc)).obj_status)) as *mut u32)).wrapping_offset((id) as isize))) == ((((40 as i32)) as u32))) {
                    if (!(!((*((((&raw mut (*(psoc)).soc_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize))).is_null())) {
                        status = (((40 as i32)) as u32);
                        break '__kf_loop_1;
                    }
                } else {
                    if (((((*((((&raw mut (*(psoc)).obj_status)) as *mut u32)).wrapping_offset((id) as isize))) == ((((2 as i32)) as u32)))) || ((((*((((&raw mut (*(psoc)).obj_status)) as *mut u32)).wrapping_offset((id) as isize))) == ((((16 as i32)) as u32))))) {
                        status = (((16 as i32)) as u32);
                        break '__kf_loop_1;
                    }
                }
            }
        }
    }
    wlan_psoc_obj_unlock(psoc);
    return status;
}

// source line 77
unsafe extern "C" fn wlan_objmgr_psoc_peer_list_init(mut peer_list: *mut wlan_peer_list) {
    let mut i: u8 = 0 as u8;
    qdf_spinlock_create((((&raw mut (*(peer_list)).peer_list_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_psoc_peer_list_init\0".as_ptr()) as *const u8), (81 as i32));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((64 as i32)))) { break '__kf_loop_1; }
            qdf_list_create((((((((&raw mut (*(peer_list)).peer_hash)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s), (((1670 as i32)) as u32));
        }
    }
}

// source line 88
unsafe extern "C" fn wlan_objmgr_psoc_peer_list_deinit(mut peer_list: *mut wlan_peer_list) {
    let mut i: u8 = 0 as u8;
    qdf_spinlock_destroy((((&raw mut (*(peer_list)).peer_list_lock)) as *mut qdf_spinlock));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((64 as i32)))) { break '__kf_loop_1; }
            qdf_list_destroy((((((((&raw mut (*(peer_list)).peer_hash)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s));
        }
    }
}

// source line 98
unsafe extern "C" fn wlan_objmgr_psoc_obj_free(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    if ((wlan_objmgr_psoc_object_detach(psoc)) == ((((16 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC object detach failed\0".as_ptr()) as *const u8), ((b"wlan_objmgr_psoc_obj_free\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wlan_objmgr_psoc_peer_list_deinit((((&raw mut ((*(psoc)).soc_objmgr).peer_list)) as *mut wlan_peer_list));
    qdf_spinlock_destroy((((&raw mut (*(psoc)).psoc_lock)) as *mut qdf_spinlock));
    __qdf_mem_free(((psoc) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 113
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_psoc_obj_create(mut phy_version: u32, mut dev_type: u32) -> *mut wlan_objmgr_psoc {
    let mut id: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>::None);
    let mut stat_handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void, u32)> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void, u32)>::None);
    let mut objmgr: *mut wlan_objmgr_psoc_objmgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc_objmgr);
    let mut obj_status: u32 = 0 as u32;
    let mut arg: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    psoc = ((__qdf_mem_malloc((2840u64), ((b"wlan_objmgr_psoc_obj_create\0".as_ptr()) as *const u8), (((124 as i32)) as u32))) as *mut wlan_objmgr_psoc);
    if (!(!(psoc).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    }
    (*(psoc)).obj_state = (0 as u32);
    qdf_spinlock_create((((&raw mut (*(psoc)).psoc_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_psoc_obj_create\0".as_ptr()) as *const u8), (129 as i32));
    objmgr = (((&raw mut (*(psoc)).soc_objmgr)) as *mut wlan_objmgr_psoc_objmgr);
    (*(objmgr)).wlan_pdev_count = (0 as u8);
    (*(objmgr)).wlan_vdev_count = (0 as u16);
    (*(objmgr)).max_vdev_count = (((6 as i32)) as u16);
    (*(objmgr)).wlan_peer_count = (0 as u16);
    (*(objmgr)).temp_peer_count = (0 as u16);
    (*(objmgr)).max_peer_count = (((1542 as i32)) as u16);
    qdf_atomic_init((((&raw mut (*(objmgr)).ref_cnt)) as *mut atomic_t));
    (*(objmgr)).print_cnt = (0 as u8);
    wlan_psoc_set_nif_phy_version(psoc, phy_version);
    wlan_psoc_set_dev_type(psoc, dev_type);
    wlan_objmgr_psoc_peer_list_init((((&raw mut (*(objmgr)).peer_list)) as *mut wlan_peer_list));
    wlan_objmgr_psoc_get_ref(psoc, (0 as u32));
    {
        id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
            if !(((((id) as i32)) < ((54 as i32)))) { break '__kf_loop_1; }
            handler = (*((((&raw mut (*(g_umac_glb_obj)).psoc_create_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize));
            arg = (*((((&raw mut (*(g_umac_glb_obj)).psoc_create_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize));
            if (handler).is_some() {
                (*((((&raw mut (*(psoc)).obj_status)) as *mut u32)).wrapping_offset((id) as isize)) = ((handler).unwrap_unchecked())(psoc, arg);
            } else {
                (*((((&raw mut (*(psoc)).obj_status)) as *mut u32)).wrapping_offset((id) as isize)) = (((39 as i32)) as u32);
            }
        }
    }
    obj_status = wlan_objmgr_psoc_object_status(psoc);
    if ((obj_status) == ((0 as u32))) {
        (*(psoc)).obj_state = (((1 as i32)) as u32);
        {
            id = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
                if !(((((id) as i32)) < ((54 as i32)))) { break '__kf_loop_2; }
                stat_handler = (*((((&raw mut (*(g_umac_glb_obj)).psoc_status_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void, u32)>)).wrapping_offset((id) as isize));
                arg = (*((((&raw mut (*(g_umac_glb_obj)).psoc_status_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize));
                if (stat_handler).is_some() {
                    ((stat_handler).unwrap_unchecked())(psoc, arg, (0 as u32));
                }
            }
        }
    } else {
        if ((obj_status) == ((((40 as i32)) as u32))) {
            (*(psoc)).obj_state = (((3 as i32)) as u32);
        } else {
            if ((obj_status) == ((((16 as i32)) as u32))) {
                qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC component objects allocation failed\0".as_ptr()) as *const u8), ((b"wlan_objmgr_psoc_obj_create\0".as_ptr()) as *const u8));
                wlan_objmgr_psoc_obj_delete(psoc);
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
            }
        }
    }
    if ((wlan_objmgr_psoc_object_attach(psoc)) != ((0 as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC object attach failed\0".as_ptr()) as *const u8), ((b"wlan_objmgr_psoc_obj_create\0".as_ptr()) as *const u8));
        wlan_objmgr_psoc_obj_delete(psoc);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    }
    wlan_minidump_log(((psoc) as *mut core::ffi::c_void), (2840u64), ((psoc) as *mut core::ffi::c_void), (((47 as i32)) as u32), ((b"wlan_objmgr_psoc\0".as_ptr()) as *const u8));
    wlan_minidump_log(((g_umac_glb_obj) as *mut core::ffi::c_void), (11736u64), ((psoc) as *mut core::ffi::c_void), (((45 as i32)) as u32), ((b"wlan_objmgr_global\0".as_ptr()) as *const u8));
    qdf_trace_msg((((87 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Created psoc %d\0".as_ptr()) as *const u8), ((b"wlan_objmgr_psoc_obj_create\0".as_ptr()) as *const u8), ((((*(psoc)).soc_objmgr).psoc_id) as i32));
    return psoc;
}

// source line 200
unsafe extern "C" fn wlan_objmgr_psoc_obj_destroy(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut id: u8 = 0 as u8;
    let mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>::None);
    let mut obj_status: u32 = 0 as u32;
    let mut arg: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"wlan_objmgr_psoc_obj_destroy\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wlan_objmgr_notify_destroy(((psoc) as *mut core::ffi::c_void), (0 as u32));
    wlan_print_psoc_info(psoc);
    qdf_trace_msg((((87 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Physically deleting psoc %d\0".as_ptr()) as *const u8), ((b"wlan_objmgr_psoc_obj_destroy\0".as_ptr()) as *const u8), ((((*(psoc)).soc_objmgr).psoc_id) as i32));
    if (((*(psoc)).obj_state) != ((((6 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC object delete is not invoked obj_state:%d\0".as_ptr()) as *const u8), ((b"wlan_objmgr_psoc_obj_destroy\0".as_ptr()) as *const u8), (*(psoc)).obj_state);
    }
    wlan_minidump_remove(((psoc) as *mut core::ffi::c_void), (2840u64), ((psoc) as *mut core::ffi::c_void), (((47 as i32)) as u32), ((b"wlan_objmgr_psoc\0".as_ptr()) as *const u8));
    wlan_minidump_remove(((g_umac_glb_obj) as *mut core::ffi::c_void), (11736u64), ((psoc) as *mut core::ffi::c_void), (((45 as i32)) as u32), ((b"wlan_objmgr_global\0".as_ptr()) as *const u8));
    {
        id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
            if !(((((id) as i32)) < ((54 as i32)))) { break '__kf_loop_1; }
            handler = (*((((&raw mut (*(g_umac_glb_obj)).psoc_destroy_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize));
            arg = (*((((&raw mut (*(g_umac_glb_obj)).psoc_destroy_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize));
            if (((handler).is_some()) && ((((((*((((&raw mut (*(psoc)).obj_status)) as *mut u32)).wrapping_offset((id) as isize))) == ((0 as u32)))) || ((((*((((&raw mut (*(psoc)).obj_status)) as *mut u32)).wrapping_offset((id) as isize))) == ((((40 as i32)) as u32))))))) {
                (*((((&raw mut (*(psoc)).obj_status)) as *mut u32)).wrapping_offset((id) as isize)) = ((handler).unwrap_unchecked())(psoc, arg);
            } else {
                (*((((&raw mut (*(psoc)).obj_status)) as *mut u32)).wrapping_offset((id) as isize)) = (((39 as i32)) as u32);
            }
        }
    }
    obj_status = wlan_objmgr_psoc_object_status(psoc);
    if ((obj_status) == ((((16 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC component object free failed\0".as_ptr()) as *const u8), ((b"wlan_objmgr_psoc_obj_destroy\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    if ((obj_status) == ((((40 as i32)) as u32))) {
        (*(psoc)).obj_state = (((4 as i32)) as u32);
        return (((40 as i32)) as u32);
    }
    return wlan_objmgr_psoc_obj_free(psoc);
}

// source line 261
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_psoc_obj_delete(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut print_idx: u8 = 0 as u8;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"wlan_objmgr_psoc_obj_delete\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_trace_msg((((87 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Logically deleting psoc %d\0".as_ptr()) as *const u8), ((b"wlan_objmgr_psoc_obj_delete\0".as_ptr()) as *const u8), ((((*(psoc)).soc_objmgr).psoc_id) as i32));
    print_idx = ((qdf_get_pidx()) as u8);
    wlan_objmgr_print_ref_ids((((&raw mut ((*(psoc)).soc_objmgr).ref_id_dbg)) as *mut atomic_t), (((8 as i32)) as u32));
    wlan_psoc_obj_lock(psoc);
    (*(psoc)).obj_state = (((6 as i32)) as u32);
    wlan_psoc_obj_unlock(psoc);
    wlan_objmgr_notify_log_delete(((psoc) as *mut core::ffi::c_void), (0 as u32));
    wlan_objmgr_psoc_release_ref(psoc, (0 as u32));
    return (0 as u32);
}

// source line 289
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_psoc_component_obj_attach(mut psoc: *mut wlan_objmgr_psoc, mut id: u32, mut comp_priv_obj: *mut core::ffi::c_void, mut status: u32) -> u32 {
    let mut stat_handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void, u32)> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void, u32)>::None);
    let mut arg: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut obj_status: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    if ((id) >= ((((54 as i32)) as u32))) {
        return (((38 as i32)) as u32);
    }
    wlan_psoc_obj_lock(psoc);
    if !((*((((&raw mut (*(psoc)).soc_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize))).is_null() {
        wlan_psoc_obj_unlock(psoc);
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(psoc)).soc_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = comp_priv_obj;
    (*((((&raw mut (*(psoc)).obj_status)) as *mut u32)).wrapping_offset((id) as isize)) = status;
    wlan_psoc_obj_unlock(psoc);
    if (((*(psoc)).obj_state) != ((((3 as i32)) as u32))) {
        return (0 as u32);
    }
    obj_status = wlan_objmgr_psoc_object_status(psoc);
    if ((obj_status) == ((0 as u32))) {
        (*(psoc)).obj_state = (((1 as i32)) as u32);
    } else {
        if ((obj_status) == ((((16 as i32)) as u32))) {
            (*(psoc)).obj_state = (((7 as i32)) as u32);
        }
    }
    if ((((obj_status) == ((0 as u32)))) || (((obj_status) == ((((16 as i32)) as u32))))) {
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((54 as i32)))) { break '__kf_loop_1; }
                stat_handler = (*((((&raw mut (*(g_umac_glb_obj)).psoc_status_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void, u32)>)).wrapping_offset((i) as isize));
                arg = (*((((&raw mut (*(g_umac_glb_obj)).psoc_status_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize));
                if (stat_handler).is_some() {
                    ((stat_handler).unwrap_unchecked())(psoc, arg, obj_status);
                }
            }
        }
    }
    return (0 as u32);
}

// source line 349
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_psoc_component_obj_detach(mut psoc: *mut wlan_objmgr_psoc, mut id: u32, mut comp_priv_obj: *mut core::ffi::c_void) -> u32 {
    let mut obj_status: u32 = 0 as u32;
    if ((id) >= ((((54 as i32)) as u32))) {
        return (((38 as i32)) as u32);
    }
    wlan_psoc_obj_lock(psoc);
    if (((*((((&raw mut (*(psoc)).soc_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize))) != (comp_priv_obj)) {
        (*((((&raw mut (*(psoc)).obj_status)) as *mut u32)).wrapping_offset((id) as isize)) = (((16 as i32)) as u32);
        wlan_psoc_obj_unlock(psoc);
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(psoc)).soc_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*((((&raw mut (*(psoc)).obj_status)) as *mut u32)).wrapping_offset((id) as isize)) = (0 as u32);
    wlan_psoc_obj_unlock(psoc);
    if (((((*(psoc)).obj_state) == ((((4 as i32)) as u32)))) || ((((*(psoc)).obj_state) == ((((5 as i32)) as u32))))) {
        obj_status = wlan_objmgr_psoc_object_status(psoc);
        if ((obj_status) == ((0 as u32))) {
            if (((*(psoc)).obj_state) == ((((4 as i32)) as u32))) {
                (*(psoc)).obj_state = (((2 as i32)) as u32);
            }
            if (((*(psoc)).obj_state) == ((((5 as i32)) as u32))) {
                (*(psoc)).obj_state = (((1 as i32)) as u32);
            }
        } else {
            if ((obj_status) == ((((16 as i32)) as u32))) {
                if (((*(psoc)).obj_state) == ((((4 as i32)) as u32))) {
                    (*(psoc)).obj_state = (((8 as i32)) as u32);
                }
                if (((*(psoc)).obj_state) == ((((5 as i32)) as u32))) {
                    (*(psoc)).obj_state = (((1 as i32)) as u32);
                }
            }
        }
        if ((((obj_status) == ((0 as u32)))) && ((((*(psoc)).obj_state) == ((((2 as i32)) as u32))))) {
            return wlan_objmgr_psoc_obj_free(psoc);
        }
    }
    return (0 as u32);
}

// source line 421
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_iterate_obj_list(mut psoc: *mut wlan_objmgr_psoc, mut obj_type: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void, *mut core::ffi::c_void)>, mut arg: *mut core::ffi::c_void, mut lock_free_op: u8, mut dbg_id: u32) -> u32 {
    let mut obj_id: u16 = 0 as u16;
    let mut i: u8 = 0 as u8;
    let mut objmgr: *mut wlan_objmgr_psoc_objmgr = (((&raw mut (*(psoc)).soc_objmgr)) as *mut wlan_objmgr_psoc_objmgr);
    let mut peer_list: *mut wlan_peer_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_peer_list);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_next: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut max_vdev_cnt: u16 = 0 as u16;
    match ((obj_type) as i128) {
        1 => '__kf_sw_1: {
            {
                obj_id = (0 as u16);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = obj_id; let __nv = (__old).wrapping_add(1); obj_id = __nv; __old }; }
                    if !(((((obj_id) as i32)) < ((1 as i32)))) { break '__kf_loop_2; }
                    pdev = wlan_objmgr_get_pdev_by_id(psoc, ((obj_id) as u8), dbg_id);
                    if !(pdev).is_null() {
                        ((handler).unwrap_unchecked())(psoc, ((pdev) as *mut core::ffi::c_void), arg);
                        wlan_objmgr_pdev_release_ref(pdev, dbg_id);
                    }
                }
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            max_vdev_cnt = wlan_psoc_get_max_vdev_count(psoc);
            {
                obj_id = (0 as u16);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = obj_id; let __nv = (__old).wrapping_add(1); obj_id = __nv; __old }; }
                    if !(((((obj_id) as i32)) < (((max_vdev_cnt) as i32)))) { break '__kf_loop_3; }
                    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, ((obj_id) as u8), dbg_id);
                    if !(vdev).is_null() {
                        ((handler).unwrap_unchecked())(psoc, ((vdev) as *mut core::ffi::c_void), arg);
                        wlan_objmgr_vdev_release_ref(vdev, dbg_id);
                    }
                }
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            peer_list = (((&raw mut (*(objmgr)).peer_list)) as *mut wlan_peer_list);
            {
                i = (0 as u8);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((64 as i32)))) { break '__kf_loop_4; }
                    peer = wlan_psoc_peer_list_peek_active_head(peer_list, i, dbg_id);
                    '__kf_loop_5: while !(peer).is_null() {
                        ((handler).unwrap_unchecked())(psoc, ((peer) as *mut core::ffi::c_void), arg);
                        peer_next = wlan_peer_get_next_active_peer_of_psoc(peer_list, i, peer, dbg_id);
                        wlan_objmgr_peer_release_ref(peer, dbg_id);
                        peer = peer_next;
                    }
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 487
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_iterate_obj_list_all(mut psoc: *mut wlan_objmgr_psoc, mut obj_type: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void, *mut core::ffi::c_void)>, mut arg: *mut core::ffi::c_void, mut lock_free_op: u8, mut dbg_id: u32) -> u32 {
    let mut obj_id: u16 = 0 as u16;
    let mut i: u8 = 0 as u8;
    let mut objmgr: *mut wlan_objmgr_psoc_objmgr = (((&raw mut (*(psoc)).soc_objmgr)) as *mut wlan_objmgr_psoc_objmgr);
    let mut peer_list: *mut wlan_peer_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_peer_list);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_next: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut max_vdev_cnt: u16 = 0 as u16;
    match ((obj_type) as i128) {
        1 => '__kf_sw_1: {
            {
                obj_id = (0 as u16);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = obj_id; let __nv = (__old).wrapping_add(1); obj_id = __nv; __old }; }
                    if !(((((obj_id) as i32)) < ((1 as i32)))) { break '__kf_loop_2; }
                    pdev = wlan_objmgr_get_pdev_by_id_no_state(psoc, ((obj_id) as u8), dbg_id);
                    if !(pdev).is_null() {
                        ((handler).unwrap_unchecked())(psoc, ((pdev) as *mut core::ffi::c_void), arg);
                        wlan_objmgr_pdev_release_ref(pdev, dbg_id);
                    }
                }
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            max_vdev_cnt = wlan_psoc_get_max_vdev_count(psoc);
            {
                obj_id = (0 as u16);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = obj_id; let __nv = (__old).wrapping_add(1); obj_id = __nv; __old }; }
                    if !(((((obj_id) as i32)) < (((max_vdev_cnt) as i32)))) { break '__kf_loop_3; }
                    vdev = wlan_objmgr_get_vdev_by_id_from_psoc_no_state(psoc, ((obj_id) as u8), dbg_id);
                    if !(vdev).is_null() {
                        ((handler).unwrap_unchecked())(psoc, ((vdev) as *mut core::ffi::c_void), arg);
                        wlan_objmgr_vdev_release_ref(vdev, dbg_id);
                    }
                }
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            peer_list = (((&raw mut (*(objmgr)).peer_list)) as *mut wlan_peer_list);
            {
                i = (0 as u8);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((64 as i32)))) { break '__kf_loop_4; }
                    peer = wlan_psoc_peer_list_peek_head_ref(peer_list, i, dbg_id);
                    '__kf_loop_5: while !(peer).is_null() {
                        ((handler).unwrap_unchecked())(psoc, ((peer) as *mut core::ffi::c_void), arg);
                        peer_next = wlan_peer_get_next_peer_of_psoc_ref(peer_list, i, peer, dbg_id);
                        wlan_objmgr_peer_release_ref(peer, dbg_id);
                        peer = peer_next;
                    }
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 573
unsafe extern "C" fn wlan_objmgr_iterate_obj_list_all_noref(mut psoc: *mut wlan_objmgr_psoc, mut obj_type: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void, *mut core::ffi::c_void)>, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut obj_id: u16 = 0 as u16;
    let mut i: u8 = 0 as u8;
    let mut objmgr: *mut wlan_objmgr_psoc_objmgr = (((&raw mut (*(psoc)).soc_objmgr)) as *mut wlan_objmgr_psoc_objmgr);
    let mut peer_list: *mut wlan_peer_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_peer_list);
    let mut obj_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_next: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut max_vdev_cnt: u16 = 0 as u16;
    wlan_psoc_obj_lock(psoc);
    match ((obj_type) as i128) {
        1 => '__kf_sw_1: {
            {
                obj_id = (0 as u16);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = obj_id; let __nv = (__old).wrapping_add(1); obj_id = __nv; __old }; }
                    if !(((((obj_id) as i32)) < ((1 as i32)))) { break '__kf_loop_2; }
                    pdev = (*((((&raw mut (*(objmgr)).wlan_pdev_list)) as *mut *mut wlan_objmgr_pdev)).wrapping_offset((obj_id) as isize));
                    if !(pdev).is_null() {
                        ((handler).unwrap_unchecked())(psoc, ((pdev) as *mut core::ffi::c_void), arg);
                    }
                }
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            max_vdev_cnt = wlan_psoc_get_max_vdev_count(psoc);
            {
                obj_id = (0 as u16);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = obj_id; let __nv = (__old).wrapping_add(1); obj_id = __nv; __old }; }
                    if !(((((obj_id) as i32)) < (((max_vdev_cnt) as i32)))) { break '__kf_loop_3; }
                    vdev = (*((((&raw mut (*(objmgr)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((obj_id) as isize));
                    if !(vdev).is_null() {
                        ((handler).unwrap_unchecked())(psoc, ((vdev) as *mut core::ffi::c_void), arg);
                    }
                }
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            peer_list = (((&raw mut (*(objmgr)).peer_list)) as *mut wlan_peer_list);
            qdf_spin_lock_bh((((&raw mut (*(peer_list)).peer_list_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_iterate_obj_list_all_noref\0".as_ptr()) as *const u8));
            {
                i = (0 as u8);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((64 as i32)))) { break '__kf_loop_4; }
                    obj_list = (((((((&raw mut (*(peer_list)).peer_hash)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s);
                    peer = wlan_psoc_peer_list_peek_head(obj_list);
                    '__kf_loop_5: while !(peer).is_null() {
                        peer_next = wlan_peer_get_next_peer_of_psoc(obj_list, peer);
                        ((handler).unwrap_unchecked())(psoc, ((peer) as *mut core::ffi::c_void), arg);
                        peer = peer_next;
                    }
                }
            }
            qdf_spin_unlock_bh((((&raw mut (*(peer_list)).peer_list_lock)) as *mut qdf_spinlock));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    wlan_psoc_obj_unlock(psoc);
    return (0 as u32);
}

// source line 640
unsafe extern "C" fn wlan_objmgr_psoc_peer_delete(mut psoc: *mut wlan_objmgr_psoc, mut obj: *mut core::ffi::c_void, mut args: *mut core::ffi::c_void) {
    let mut peer: *mut wlan_objmgr_peer = ((obj) as *mut wlan_objmgr_peer);
    wlan_objmgr_peer_obj_delete(peer);
}

// source line 648
unsafe extern "C" fn wlan_objmgr_psoc_vdev_delete(mut psoc: *mut wlan_objmgr_psoc, mut obj: *mut core::ffi::c_void, mut args: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((obj) as *mut wlan_objmgr_vdev);
    wlan_objmgr_vdev_obj_delete(vdev);
}

// source line 656
unsafe extern "C" fn wlan_objmgr_psoc_pdev_delete(mut psoc: *mut wlan_objmgr_psoc, mut obj: *mut core::ffi::c_void, mut args: *mut core::ffi::c_void) {
    let mut pdev: *mut wlan_objmgr_pdev = ((obj) as *mut wlan_objmgr_pdev);
    wlan_objmgr_pdev_obj_delete(pdev);
}

// source line 664
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_free_all_objects_per_psoc(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    wlan_objmgr_iterate_obj_list(psoc, (((3 as i32)) as u32), Some(wlan_objmgr_psoc_peer_delete), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((1 as i32)) as u8), (0 as u32));
    wlan_objmgr_iterate_obj_list(psoc, (((2 as i32)) as u32), Some(wlan_objmgr_psoc_vdev_delete), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((1 as i32)) as u8), (0 as u32));
    wlan_objmgr_iterate_obj_list(psoc, (((1 as i32)) as u32), Some(wlan_objmgr_psoc_pdev_delete), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((1 as i32)) as u8), (0 as u32));
    return (0 as u32);
}

// source line 683
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_trigger_psoc_comp_priv_object_creation(mut psoc: *mut wlan_objmgr_psoc, mut id: u32) -> u32 {
    let mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>::None);
    let mut arg: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut obj_status: u32 = (0 as u32);
    if ((id) >= ((((54 as i32)) as u32))) {
        return (((38 as i32)) as u32);
    }
    wlan_psoc_obj_lock(psoc);
    if !((*((((&raw mut (*(psoc)).soc_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize))).is_null() {
        wlan_psoc_obj_unlock(psoc);
        return (((16 as i32)) as u32);
    }
    wlan_psoc_obj_unlock(psoc);
    handler = (*((((&raw mut (*(g_umac_glb_obj)).psoc_create_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize));
    arg = (*((((&raw mut (*(g_umac_glb_obj)).psoc_create_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize));
    if (handler).is_some() {
        (*((((&raw mut (*(psoc)).obj_status)) as *mut u32)).wrapping_offset((id) as isize)) = ((handler).unwrap_unchecked())(psoc, arg);
    } else {
        return (((16 as i32)) as u32);
    }
    if (((*(psoc)).obj_state) == ((((1 as i32)) as u32))) {
        obj_status = wlan_objmgr_psoc_object_status(psoc);
        if ((obj_status) == ((((40 as i32)) as u32))) {
            (*(psoc)).obj_state = (((3 as i32)) as u32);
        }
    }
    return obj_status;
}

// source line 726
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_trigger_psoc_comp_priv_object_deletion(mut psoc: *mut wlan_objmgr_psoc, mut id: u32) -> u32 {
    let mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>::None);
    let mut arg: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut obj_status: u32 = (0 as u32);
    if ((id) >= ((((54 as i32)) as u32))) {
        return (((38 as i32)) as u32);
    }
    wlan_psoc_obj_lock(psoc);
    if (!(!((*((((&raw mut (*(psoc)).soc_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize))).is_null())) {
        wlan_psoc_obj_unlock(psoc);
        return (((16 as i32)) as u32);
    }
    wlan_psoc_obj_unlock(psoc);
    handler = (*((((&raw mut (*(g_umac_glb_obj)).psoc_destroy_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize));
    arg = (*((((&raw mut (*(g_umac_glb_obj)).psoc_destroy_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize));
    if (handler).is_some() {
        (*((((&raw mut (*(psoc)).obj_status)) as *mut u32)).wrapping_offset((id) as isize)) = ((handler).unwrap_unchecked())(psoc, arg);
    } else {
        return (((16 as i32)) as u32);
    }
    if (((*(psoc)).obj_state) == ((((1 as i32)) as u32))) {
        obj_status = wlan_objmgr_psoc_object_status(psoc);
        if ((obj_status) == ((((40 as i32)) as u32))) {
            (*(psoc)).obj_state = (((5 as i32)) as u32);
        }
    }
    return obj_status;
}

// source line 766
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_psoc_pdev_attach(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut objmgr: *mut wlan_objmgr_psoc_objmgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc_objmgr);
    let mut id: u8 = (0 as u8);
    let mut status: u32 = 0 as u32;
    wlan_psoc_obj_lock(psoc);
    objmgr = (((&raw mut (*(psoc)).soc_objmgr)) as *mut wlan_objmgr_psoc_objmgr);
    '__kf_loop_1: while ((((((id) as i32)) < ((1 as i32)))) && (((((((*(objmgr)).wlan_pdev_id_map) as i32)) & ((((1 as i32)) << ((((id) as i32)) as u32))))) != 0)) {
        { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old };
    }
    if ((((id) as i32)) == ((1 as i32))) {
        status = (((16 as i32)) as u32);
    } else {
        { let __lp = ((&raw mut (*(objmgr)).wlan_pdev_id_map)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((((id) as i32)) as u32))) as u8))); *__lp = __nv; __nv };
        (*((((&raw mut (*(objmgr)).wlan_pdev_list)) as *mut *mut wlan_objmgr_pdev)).wrapping_offset((id) as isize)) = pdev;
        { let __lp = ((&raw mut (*(objmgr)).wlan_pdev_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        ((*(pdev)).pdev_objmgr).wlan_pdev_id = id;
        status = (0 as u32);
        wlan_objmgr_psoc_get_ref(psoc, (0 as u32));
    }
    wlan_psoc_obj_unlock(psoc);
    return status;
}

// source line 803
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_psoc_pdev_detach(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut objmgr: *mut wlan_objmgr_psoc_objmgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc_objmgr);
    let mut id: u8 = ((*(pdev)).pdev_objmgr).wlan_pdev_id;
    if ((((id) as i32)) >= ((1 as i32))) {
        return (((16 as i32)) as u32);
    }
    wlan_psoc_obj_lock(psoc);
    objmgr = (((&raw mut (*(psoc)).soc_objmgr)) as *mut wlan_objmgr_psoc_objmgr);
    { let __lp = ((&raw mut (*(objmgr)).wlan_pdev_id_map)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((((id) as i32)) as u32))))) as u8))); *__lp = __nv; __nv };
    (*((((&raw mut (*(objmgr)).wlan_pdev_list)) as *mut *mut wlan_objmgr_pdev)).wrapping_offset((id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    { let __lp = ((&raw mut (*(objmgr)).wlan_pdev_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    ((*(pdev)).pdev_objmgr).wlan_pdev_id = (((255 as i32)) as u8);
    wlan_psoc_obj_unlock(psoc);
    wlan_objmgr_psoc_release_ref(psoc, (0 as u32));
    return (0 as u32);
}

// source line 828
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_get_pdev_by_id(mut psoc: *mut wlan_objmgr_psoc, mut id: u8, mut dbg_id: u32) -> *mut wlan_objmgr_pdev {
    let mut objmgr: *mut wlan_objmgr_psoc_objmgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc_objmgr);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    if ((((id) as i32)) >= ((1 as i32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    }
    wlan_psoc_obj_lock(psoc);
    objmgr = (((&raw mut (*(psoc)).soc_objmgr)) as *mut wlan_objmgr_psoc_objmgr);
    pdev = (*((((&raw mut (*(objmgr)).wlan_pdev_list)) as *mut *mut wlan_objmgr_pdev)).wrapping_offset((id) as isize));
    if !(pdev).is_null() {
        if ((wlan_objmgr_pdev_try_get_ref(pdev, dbg_id)) != ((0 as u32))) {
            pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
        }
    }
    wlan_psoc_obj_unlock(psoc);
    return pdev;
}

// source line 856
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_get_pdev_by_id_no_state(mut psoc: *mut wlan_objmgr_psoc, mut id: u8, mut dbg_id: u32) -> *mut wlan_objmgr_pdev {
    let mut objmgr: *mut wlan_objmgr_psoc_objmgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc_objmgr);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    if ((((id) as i32)) >= ((1 as i32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    }
    wlan_psoc_obj_lock(psoc);
    objmgr = (((&raw mut (*(psoc)).soc_objmgr)) as *mut wlan_objmgr_psoc_objmgr);
    pdev = (*((((&raw mut (*(objmgr)).wlan_pdev_list)) as *mut *mut wlan_objmgr_pdev)).wrapping_offset((id) as isize));
    if !(pdev).is_null() {
        wlan_objmgr_pdev_get_ref(pdev, dbg_id);
    }
    wlan_psoc_obj_unlock(psoc);
    return pdev;
}

// source line 879
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_psoc_vdev_attach(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut objmgr: *mut wlan_objmgr_psoc_objmgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc_objmgr);
    let mut id: u8 = (0 as u8);
    let mut status: u32 = 0 as u32;
    wlan_psoc_obj_lock(psoc);
    objmgr = (((&raw mut (*(psoc)).soc_objmgr)) as *mut wlan_objmgr_psoc_objmgr);
    '__kf_loop_1: while ((((id) as i32)) < ((((*(objmgr)).max_vdev_count) as i32))) {
        if __qdf_test_bit(((id) as u32), (((&raw mut (*(objmgr)).wlan_vdev_id_map)) as *mut u64)) {
            { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old };
            continue '__kf_loop_1;
        }
        break '__kf_loop_1;
    }
    if ((((id) as i32)) < ((((*(objmgr)).max_vdev_count) as i32))) {
        __qdf_set_bit(((id) as u32), (((&raw mut (*(objmgr)).wlan_vdev_id_map)) as *mut u64));
        (*((((&raw mut (*(objmgr)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((id) as isize)) = vdev;
        { let __lp = ((&raw mut (*(objmgr)).wlan_vdev_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        ((*(vdev)).vdev_objmgr).vdev_id = id;
        status = (0 as u32);
    } else {
        status = (((16 as i32)) as u32);
    }
    wlan_psoc_obj_unlock(psoc);
    return status;
}

// source line 916
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_psoc_vdev_detach(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut objmgr: *mut wlan_objmgr_psoc_objmgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc_objmgr);
    let mut id: u8 = (0 as u8);
    id = ((*(vdev)).vdev_objmgr).vdev_id;
    if ((((id) as i32)) >= (((wlan_psoc_get_max_vdev_count(psoc)) as i32))) {
        return (((16 as i32)) as u32);
    }
    wlan_psoc_obj_lock(psoc);
    objmgr = (((&raw mut (*(psoc)).soc_objmgr)) as *mut wlan_objmgr_psoc_objmgr);
    __qdf_clear_bit(((id) as u32), (((&raw mut (*(objmgr)).wlan_vdev_id_map)) as *mut u64));
    (*((((&raw mut (*(objmgr)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    { let __lp = ((&raw mut (*(objmgr)).wlan_vdev_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    ((*(vdev)).vdev_objmgr).vdev_id = (((255 as i32)) as u8);
    wlan_psoc_obj_unlock(psoc);
    return (0 as u32);
}

// source line 972
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_get_vdev_by_id_from_psoc(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut dbg_id: u32) -> *mut wlan_objmgr_vdev {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!(!(psoc).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    if ((((vdev_id) as i32)) >= (((wlan_psoc_get_max_vdev_count(psoc)) as i32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    wlan_psoc_obj_lock(psoc);
    vdev = (*((((&raw mut ((*(psoc)).soc_objmgr).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((vdev_id) as isize));
    if !(vdev).is_null() {
        if ((wlan_objmgr_vdev_try_get_ref(vdev, dbg_id)) != ((0 as u32))) {
            vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        }
    }
    wlan_psoc_obj_unlock(psoc);
    return vdev;
}

// source line 1029
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_get_vdev_by_id_from_psoc_no_state(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut dbg_id: u32) -> *mut wlan_objmgr_vdev {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!(!(psoc).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    if ((((vdev_id) as i32)) >= (((wlan_psoc_get_max_vdev_count(psoc)) as i32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    wlan_psoc_obj_lock(psoc);
    vdev = (*((((&raw mut ((*(psoc)).soc_objmgr).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((vdev_id) as isize));
    if !(vdev).is_null() {
        wlan_objmgr_vdev_get_ref(vdev, dbg_id);
    }
    wlan_psoc_obj_unlock(psoc);
    return vdev;
}

// source line 1085
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_get_vdev_by_id_from_psoc_not_log_del(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut dbg_id: u32) -> *mut wlan_objmgr_vdev {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!(!(psoc).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    if ((((vdev_id) as i32)) >= (((wlan_psoc_get_max_vdev_count(psoc)) as i32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    wlan_psoc_obj_lock(psoc);
    vdev = (*((((&raw mut ((*(psoc)).soc_objmgr).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((vdev_id) as isize));
    if ((!(vdev).is_null()) && ((((*(vdev)).obj_state) != ((((6 as i32)) as u32))))) {
        wlan_objmgr_vdev_get_ref(vdev, dbg_id);
    } else {
        vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    wlan_psoc_obj_unlock(psoc);
    return vdev;
}

// source line 1157
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_get_vdev_by_opmode_from_psoc(mut psoc: *mut wlan_objmgr_psoc, mut opmode: u32, mut dbg_id: u32) -> *mut wlan_objmgr_vdev {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_cnt: i32 = (0 as i32);
    let mut max_vdev_cnt: u16 = 0 as u16;
    if (!(!(psoc).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    wlan_psoc_obj_lock(psoc);
    max_vdev_cnt = wlan_psoc_get_max_vdev_count(psoc);
    '__kf_loop_1: while ((vdev_cnt) < (((max_vdev_cnt) as i32))) {
        vdev = (*((((&raw mut ((*(psoc)).soc_objmgr).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((vdev_cnt) as isize));
        { let __old = vdev_cnt; let __nv = (__old).wrapping_add(1); vdev_cnt = __nv; __old };
        if (!(!(vdev).is_null())) {
            continue '__kf_loop_1;
        }
        wlan_vdev_obj_lock(vdev);
        if ((((*(vdev)).vdev_mlme).vdev_opmode) == (opmode)) {
            wlan_vdev_obj_unlock(vdev);
            if ((wlan_objmgr_vdev_try_get_ref(vdev, dbg_id)) != ((0 as u32))) {
                vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
                continue '__kf_loop_1;
            }
            break '__kf_loop_1;
        }
        wlan_vdev_obj_unlock(vdev);
        vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    wlan_psoc_obj_unlock(psoc);
    return vdev;
}

// source line 1229
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_get_vdev_by_macaddr_from_psoc(mut psoc: *mut wlan_objmgr_psoc, mut pdev_id: u8, mut macaddr: *const u8, mut dbg_id: u32) -> *mut wlan_objmgr_vdev {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    if (!(!(psoc).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    if (!(!(macaddr).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    pdev = wlan_objmgr_get_pdev_by_id(psoc, pdev_id, dbg_id);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"wlan_objmgr_get_vdev_by_macaddr_from_psoc\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    vdev = wlan_objmgr_get_vdev_by_macaddr_from_pdev(pdev, macaddr, dbg_id);
    wlan_objmgr_pdev_release_ref(pdev, dbg_id);
    return vdev;
}

// source line 1291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_get_vdev_by_macaddr_from_psoc_no_state(mut psoc: *mut wlan_objmgr_psoc, mut pdev_id: u8, mut macaddr: *const u8, mut dbg_id: u32) -> *mut wlan_objmgr_vdev {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    if (!(!(psoc).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    if (!(!(macaddr).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    pdev = wlan_objmgr_get_pdev_by_id(psoc, pdev_id, dbg_id);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"wlan_objmgr_get_vdev_by_macaddr_from_psoc_no_state\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    vdev = wlan_objmgr_get_vdev_by_macaddr_from_pdev_no_state(pdev, macaddr, dbg_id);
    wlan_objmgr_pdev_release_ref(pdev, dbg_id);
    return vdev;
}

// source line 1319
unsafe extern "C" fn wlan_obj_psoc_peerlist_add_tail(mut obj_list: *mut qdf_list_s, mut obj: *mut wlan_objmgr_peer) {
    qdf_list_insert_back(obj_list, (((&raw mut (*(obj)).psoc_peer)) as *mut list_head));
}

// source line 1325
unsafe extern "C" fn wlan_obj_psoc_peerlist_remove_peer(mut obj_list: *mut qdf_list_s, mut peer: *mut wlan_objmgr_peer) -> u32 {
    let mut psoc_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    if (!(!(peer).is_null())) {
        return (((16 as i32)) as u32);
    }
    psoc_node = (((&raw mut (*(peer)).psoc_peer)) as *mut list_head);
    if ((qdf_list_remove_node(obj_list, psoc_node)) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1342
unsafe extern "C" fn wlan_peer_bssid_match(mut peer: *mut wlan_objmgr_peer, mut bssid: *mut u8) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = wlan_peer_get_vdev(peer);
    let mut peer_bssid: *mut u8 = wlan_vdev_mlme_get_macaddr(vdev);
    if ((qdf_mem_cmp(((peer_bssid) as *const core::ffi::c_void), ((bssid) as *const core::ffi::c_void), (((6 as i32)) as u64))) == ((0 as i32))) {
        return (0 as u32);
    } else {
        return (((16 as i32)) as u32);
    }
    0 as u32
}

// source line 1414
unsafe extern "C" fn wlan_obj_psoc_peerlist_get_peer_by_pdev_id(mut obj_list: *mut qdf_list_s, mut macaddr: *const u8, mut pdev_id: u8, mut dbg_id: u32) -> *mut wlan_objmgr_peer {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_temp: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    peer = wlan_psoc_peer_list_peek_head(obj_list);
    '__kf_loop_1: while !(peer).is_null() {
        if ((((qdf_mem_cmp(((wlan_peer_get_macaddr(peer)) as *const core::ffi::c_void), ((macaddr) as *const core::ffi::c_void), (((6 as i32)) as u64))) == ((0 as i32)))) && (((((wlan_peer_get_pdev_id(peer)) as i32)) == (((pdev_id) as i32))))) {
            if ((wlan_objmgr_peer_try_get_ref(peer, dbg_id)) == ((0 as u32))) {
                return peer;
            }
        }
        peer_temp = peer;
        peer = wlan_peer_get_next_peer_of_psoc(obj_list, peer_temp);
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
}

// source line 1497
unsafe extern "C" fn wlan_obj_psoc_peerlist_get_peer(mut obj_list: *mut qdf_list_s, mut macaddr: *mut u8, mut dbg_id: u32) -> *mut wlan_objmgr_peer {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_temp: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    peer = wlan_psoc_peer_list_peek_head(obj_list);
    '__kf_loop_1: while !(peer).is_null() {
        if ((qdf_mem_cmp(((wlan_peer_get_macaddr(peer)) as *const core::ffi::c_void), ((macaddr) as *const core::ffi::c_void), (((6 as i32)) as u64))) == ((0 as i32))) {
            if ((wlan_objmgr_peer_try_get_ref(peer, dbg_id)) == ((0 as u32))) {
                return peer;
            }
        }
        peer_temp = peer;
        peer = wlan_peer_get_next_peer_of_psoc(obj_list, peer_temp);
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
}

// source line 1587
unsafe extern "C" fn wlan_obj_psoc_peerlist_get_peer_logically_deleted(mut obj_list: *mut qdf_list_s, mut macaddr: *mut u8, mut dbg_id: u32) -> *mut wlan_objmgr_peer {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_temp: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    peer = wlan_psoc_peer_list_peek_head(obj_list);
    '__kf_loop_1: while !(peer).is_null() {
        if ((qdf_mem_cmp(((wlan_peer_get_macaddr(peer)) as *const core::ffi::c_void), ((macaddr) as *const core::ffi::c_void), (((6 as i32)) as u64))) == ((0 as i32))) {
            if (((*(peer)).obj_state) == ((((6 as i32)) as u32))) {
                wlan_objmgr_peer_get_ref(peer, dbg_id);
                return peer;
            }
        }
        peer_temp = peer;
        peer = wlan_peer_get_next_peer_of_psoc(obj_list, peer_temp);
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
}

// source line 1660
unsafe extern "C" fn wlan_obj_psoc_peerlist_get_peer_by_mac_n_bssid_no_state(mut obj_list: *mut qdf_list_s, mut macaddr: *mut u8, mut bssid: *mut u8, mut pdev_id: u8, mut dbg_id: u32) -> *mut wlan_objmgr_peer {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_temp: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    peer = wlan_psoc_peer_list_peek_head(obj_list);
    '__kf_loop_1: while !(peer).is_null() {
        if ((qdf_mem_cmp(((wlan_peer_get_macaddr(peer)) as *const core::ffi::c_void), ((macaddr) as *const core::ffi::c_void), (((6 as i32)) as u64))) == ((0 as i32))) {
            if ((((wlan_peer_bssid_match(peer, bssid)) == ((0 as u32)))) && (((((wlan_peer_get_pdev_id(peer)) as i32)) == (((pdev_id) as i32))))) {
                wlan_objmgr_peer_get_ref(peer, dbg_id);
                return peer;
            }
        }
        peer_temp = peer;
        peer = wlan_peer_get_next_peer_of_psoc(obj_list, peer_temp);
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
}

// source line 1776
unsafe extern "C" fn wlan_obj_psoc_peerlist_get_peer_by_mac_n_bssid(mut obj_list: *mut qdf_list_s, mut macaddr: *mut u8, mut bssid: *mut u8, mut pdev_id: u8, mut dbg_id: u32) -> *mut wlan_objmgr_peer {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_temp: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    peer = wlan_psoc_peer_list_peek_head(obj_list);
    '__kf_loop_1: while !(peer).is_null() {
        if ((qdf_mem_cmp(((wlan_peer_get_macaddr(peer)) as *const core::ffi::c_void), ((macaddr) as *const core::ffi::c_void), (((6 as i32)) as u64))) == ((0 as i32))) {
            if ((((wlan_peer_bssid_match(peer, bssid)) == ((0 as u32)))) && (((((wlan_peer_get_pdev_id(peer)) as i32)) == (((pdev_id) as i32))))) {
                if ((wlan_objmgr_peer_try_get_ref(peer, dbg_id)) == ((0 as u32))) {
                    return peer;
                }
            }
        }
        peer_temp = peer;
        peer = wlan_peer_get_next_peer_of_psoc(obj_list, peer_temp);
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
}

// source line 1843
unsafe extern "C" fn wlan_obj_psoc_peerlist_get_peer_no_state(mut obj_list: *mut qdf_list_s, mut macaddr: *mut u8, mut pdev_id: u8, mut dbg_id: u32) -> *mut wlan_objmgr_peer {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_temp: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    peer = wlan_psoc_peer_list_peek_head(obj_list);
    '__kf_loop_1: while !(peer).is_null() {
        if ((((qdf_mem_cmp(((wlan_peer_get_macaddr(peer)) as *const core::ffi::c_void), ((macaddr) as *const core::ffi::c_void), (((6 as i32)) as u64))) == ((0 as i32)))) && (((((wlan_peer_get_pdev_id(peer)) as i32)) == (((pdev_id) as i32))))) {
            wlan_objmgr_peer_get_ref(peer, dbg_id);
            return peer;
        }
        peer_temp = peer;
        peer = wlan_peer_get_next_peer_of_psoc(obj_list, peer_temp);
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
}

// source line 2000
unsafe extern "C" fn wlan_obj_psoc_populate_logically_del_peerlist_by_mac_n_bssid(mut obj_list: *mut qdf_list_s, mut macaddr: *mut u8, mut bssid: *mut u8, mut pdev_id: u8, mut dbg_id: u32) -> *mut qdf_list_s {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_temp: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_list: *mut wlan_logically_del_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_logically_del_peer);
    let mut logical_del_peer_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut lock_released: bool = ((0 as i32)) != 0;
    logical_del_peer_list = ((__qdf_mem_malloc((24u64), ((b"wlan_obj_psoc_populate_logically_del_peerlist_by_mac_n_bssid\0".as_ptr()) as *const u8), (((2011 as i32)) as u32))) as *mut qdf_list_s);
    if (!(!(logical_del_peer_list).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    }
    qdf_list_create(logical_del_peer_list, (((1542 as i32)) as u32));
    peer = wlan_psoc_peer_list_peek_head(obj_list);
    '__kf_loop_1: while !(peer).is_null() {
        wlan_peer_obj_lock(peer);
        if ((((qdf_mem_cmp(((wlan_peer_get_macaddr(peer)) as *const core::ffi::c_void), ((macaddr) as *const core::ffi::c_void), (((6 as i32)) as u64))) == ((0 as i32)))) && (((((wlan_peer_get_pdev_id(peer)) as i32)) == (((pdev_id) as i32))))) {
            if (((!(!(bssid).is_null()))) || (((wlan_peer_bssid_match(peer, bssid)) == ((0 as u32))))) {
                if (((((*(peer)).obj_state) == ((((6 as i32)) as u32)))) && ((qdf_atomic_read((((&raw mut ((*(peer)).peer_objmgr).ref_cnt)) as *mut atomic_t))) != 0)) {
                    wlan_objmgr_peer_get_ref(peer, dbg_id);
                    wlan_peer_obj_unlock(peer);
                    lock_released = ((1 as i32)) != 0;
                    peer_list = ((__qdf_mem_malloc((24u64), ((b"wlan_obj_psoc_populate_logically_del_peerlist_by_mac_n_bssid\0".as_ptr()) as *const u8), (((2045 as i32)) as u32))) as *mut wlan_logically_del_peer);
                    if (!(!(peer_list).is_null())) {
                        wlan_objmgr_peer_release_ref(peer, dbg_id);
                        break '__kf_loop_1;
                    }
                    (*(peer_list)).peer = peer;
                    qdf_list_insert_front(logical_del_peer_list, (((&raw mut (*(peer_list)).list)) as *mut list_head));
                }
            }
        }
        if (!(lock_released)) {
            wlan_peer_obj_unlock(peer);
        }
        peer_temp = peer;
        peer = wlan_peer_get_next_peer_of_psoc(obj_list, peer_temp);
        lock_released = ((0 as i32)) != 0;
    }
    if qdf_list_empty(logical_del_peer_list) {
        __qdf_mem_free(((logical_del_peer_list) as *mut core::ffi::c_void));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    } else {
        return logical_del_peer_list;
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s)
}

// source line 2081
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_psoc_peer_attach(mut psoc: *mut wlan_objmgr_psoc, mut peer: *mut wlan_objmgr_peer) -> u32 {
    let mut objmgr: *mut wlan_objmgr_psoc_objmgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc_objmgr);
    let mut hash_index: u8 = 0 as u8;
    let mut peer_list: *mut wlan_peer_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_peer_list);
    wlan_psoc_obj_lock(psoc);
    objmgr = (((&raw mut (*(psoc)).soc_objmgr)) as *mut wlan_objmgr_psoc_objmgr);
    if ((((((*(peer)).peer_mlme).peer_type) == ((((8 as i32)) as u32)))) || (((((*(peer)).peer_mlme).peer_type) == ((((11 as i32)) as u32))))) {
        if (((((*(objmgr)).temp_peer_count) as i32)) >= ((128 as i32))) {
            wlan_psoc_obj_unlock(psoc);
            return (((16 as i32)) as u32);
        }
    } else {
        if (((((*(objmgr)).wlan_peer_count) as i32)) >= (((wlan_psoc_get_max_peer_count(psoc)) as i32))) {
            wlan_psoc_obj_unlock(psoc);
            return (((16 as i32)) as u32);
        }
    }
    hash_index = (({ let __a: i32 = (((*((((((&raw mut (*(peer)).macaddr)) as *mut u8)) as *const u8)).wrapping_offset(((5 as i32)) as isize))) as i32); let __b: i32 = (64 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u8);
    peer_list = (((&raw mut (*(objmgr)).peer_list)) as *mut wlan_peer_list);
    qdf_spin_lock_bh((((&raw mut (*(peer_list)).peer_list_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_psoc_peer_attach\0".as_ptr()) as *const u8));
    wlan_obj_psoc_peerlist_add_tail((((((((&raw mut (*(peer_list)).peer_hash)) as *mut qdf_list_s)).wrapping_offset((hash_index) as isize))) as *mut qdf_list_s), peer);
    qdf_spin_unlock_bh((((&raw mut (*(peer_list)).peer_list_lock)) as *mut qdf_spinlock));
    if ((((((*(peer)).peer_mlme).peer_type) == ((((8 as i32)) as u32)))) || (((((*(peer)).peer_mlme).peer_type) == ((((11 as i32)) as u32))))) {
        { let __lp = ((&raw mut (*(objmgr)).temp_peer_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        { let __lp = ((&raw mut (*(objmgr)).wlan_peer_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    wlan_psoc_obj_unlock(psoc);
    return (0 as u32);
}

// source line 2128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_psoc_peer_detach(mut psoc: *mut wlan_objmgr_psoc, mut peer: *mut wlan_objmgr_peer) -> u32 {
    let mut objmgr: *mut wlan_objmgr_psoc_objmgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc_objmgr);
    let mut hash_index: u8 = 0 as u8;
    let mut peer_list: *mut wlan_peer_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_peer_list);
    wlan_psoc_obj_lock(psoc);
    objmgr = (((&raw mut (*(psoc)).soc_objmgr)) as *mut wlan_objmgr_psoc_objmgr);
    if (((((*(objmgr)).wlan_peer_count) as i32)) == ((0 as i32))) {
        wlan_psoc_obj_unlock(psoc);
        return (((16 as i32)) as u32);
    }
    hash_index = (({ let __a: i32 = (((*((((((&raw mut (*(peer)).macaddr)) as *mut u8)) as *const u8)).wrapping_offset(((5 as i32)) as isize))) as i32); let __b: i32 = (64 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u8);
    peer_list = (((&raw mut (*(objmgr)).peer_list)) as *mut wlan_peer_list);
    qdf_spin_lock_bh((((&raw mut (*(peer_list)).peer_list_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_psoc_peer_detach\0".as_ptr()) as *const u8));
    if ((wlan_obj_psoc_peerlist_remove_peer((((((((&raw mut (*(peer_list)).peer_hash)) as *mut qdf_list_s)).wrapping_offset((hash_index) as isize))) as *mut qdf_list_s), peer)) == ((((16 as i32)) as u32))) {
        qdf_spin_unlock_bh((((&raw mut (*(peer_list)).peer_list_lock)) as *mut qdf_spinlock));
        wlan_psoc_obj_unlock(psoc);
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to detach peer\0".as_ptr()) as *const u8), ((b"wlan_objmgr_psoc_peer_detach\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_spin_unlock_bh((((&raw mut (*(peer_list)).peer_list_lock)) as *mut qdf_spinlock));
    if ((((((*(peer)).peer_mlme).peer_type) == ((((8 as i32)) as u32)))) || (((((*(peer)).peer_mlme).peer_type) == ((((11 as i32)) as u32))))) {
        { let __lp = ((&raw mut (*(objmgr)).temp_peer_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    } else {
        { let __lp = ((&raw mut (*(objmgr)).wlan_peer_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    }
    wlan_psoc_obj_unlock(psoc);
    return (0 as u32);
}

// source line 2210
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_get_peer(mut psoc: *mut wlan_objmgr_psoc, mut pdev_id: u8, mut macaddr: *const u8, mut dbg_id: u32) -> *mut wlan_objmgr_peer {
    let mut objmgr: *mut wlan_objmgr_psoc_objmgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc_objmgr);
    let mut hash_index: u8 = 0 as u8;
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_list: *mut wlan_peer_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_peer_list);
    if ((((pdev_id) as i32)) >= ((1 as i32))) {
        {
        }
    }
    if (!(!(macaddr).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    }
    wlan_psoc_obj_lock(psoc);
    objmgr = (((&raw mut (*(psoc)).soc_objmgr)) as *mut wlan_objmgr_psoc_objmgr);
    if (((((*(objmgr)).wlan_peer_count) as i32)) == ((0 as i32))) {
        wlan_psoc_obj_unlock(psoc);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    }
    hash_index = (({ let __a: i32 = (((*(macaddr).wrapping_offset(((5 as i32)) as isize))) as i32); let __b: i32 = (64 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u8);
    peer_list = (((&raw mut (*(objmgr)).peer_list)) as *mut wlan_peer_list);
    qdf_spin_lock_bh((((&raw mut (*(peer_list)).peer_list_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_get_peer\0".as_ptr()) as *const u8));
    peer = wlan_obj_psoc_peerlist_get_peer_by_pdev_id((((((((&raw mut (*(peer_list)).peer_hash)) as *mut qdf_list_s)).wrapping_offset((hash_index) as isize))) as *mut qdf_list_s), macaddr, pdev_id, dbg_id);
    qdf_spin_unlock_bh((((&raw mut (*(peer_list)).peer_list_lock)) as *mut qdf_spinlock));
    wlan_psoc_obj_unlock(psoc);
    return peer;
}

// source line 2289
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_get_peer_by_mac(mut psoc: *mut wlan_objmgr_psoc, mut macaddr: *mut u8, mut dbg_id: u32) -> *mut wlan_objmgr_peer {
    let mut objmgr: *mut wlan_objmgr_psoc_objmgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc_objmgr);
    let mut hash_index: u8 = 0 as u8;
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_list: *mut wlan_peer_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_peer_list);
    if (!(!(macaddr).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    }
    if (!(!(psoc).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    }
    wlan_psoc_obj_lock(psoc);
    objmgr = (((&raw mut (*(psoc)).soc_objmgr)) as *mut wlan_objmgr_psoc_objmgr);
    if (((((*(objmgr)).wlan_peer_count) as i32)) == ((0 as i32))) {
        wlan_psoc_obj_unlock(psoc);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    }
    hash_index = (({ let __a: i32 = (((*(((macaddr) as *const u8)).wrapping_offset(((5 as i32)) as isize))) as i32); let __b: i32 = (64 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u8);
    peer_list = (((&raw mut (*(objmgr)).peer_list)) as *mut wlan_peer_list);
    qdf_spin_lock_bh((((&raw mut (*(peer_list)).peer_list_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_get_peer_by_mac\0".as_ptr()) as *const u8));
    peer = wlan_obj_psoc_peerlist_get_peer((((((((&raw mut (*(peer_list)).peer_hash)) as *mut qdf_list_s)).wrapping_offset((hash_index) as isize))) as *mut qdf_list_s), macaddr, dbg_id);
    qdf_spin_unlock_bh((((&raw mut (*(peer_list)).peer_list_lock)) as *mut qdf_spinlock));
    wlan_psoc_obj_unlock(psoc);
    return peer;
}

// source line 2360
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_get_peer_logically_deleted(mut psoc: *mut wlan_objmgr_psoc, mut macaddr: *mut u8, mut dbg_id: u32) -> *mut wlan_objmgr_peer {
    let mut objmgr: *mut wlan_objmgr_psoc_objmgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc_objmgr);
    let mut hash_index: u8 = 0 as u8;
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_list: *mut wlan_peer_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_peer_list);
    wlan_psoc_obj_lock(psoc);
    objmgr = (((&raw mut (*(psoc)).soc_objmgr)) as *mut wlan_objmgr_psoc_objmgr);
    if (((((*(objmgr)).wlan_peer_count) as i32)) == ((0 as i32))) {
        wlan_psoc_obj_unlock(psoc);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    }
    hash_index = (({ let __a: i32 = (((*(((macaddr) as *const u8)).wrapping_offset(((5 as i32)) as isize))) as i32); let __b: i32 = (64 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u8);
    peer_list = (((&raw mut (*(objmgr)).peer_list)) as *mut wlan_peer_list);
    qdf_spin_lock_bh((((&raw mut (*(peer_list)).peer_list_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_get_peer_logically_deleted\0".as_ptr()) as *const u8));
    peer = wlan_obj_psoc_peerlist_get_peer_logically_deleted((((((((&raw mut (*(peer_list)).peer_hash)) as *mut qdf_list_s)).wrapping_offset((hash_index) as isize))) as *mut qdf_list_s), macaddr, dbg_id);
    qdf_spin_unlock_bh((((&raw mut (*(peer_list)).peer_list_lock)) as *mut qdf_spinlock));
    wlan_psoc_obj_unlock(psoc);
    return peer;
}

// source line 2427
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_get_peer_by_mac_n_vdev_no_state(mut psoc: *mut wlan_objmgr_psoc, mut pdev_id: u8, mut bssid: *mut u8, mut macaddr: *mut u8, mut dbg_id: u32) -> *mut wlan_objmgr_peer {
    let mut objmgr: *mut wlan_objmgr_psoc_objmgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc_objmgr);
    let mut hash_index: u8 = 0 as u8;
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_list: *mut wlan_peer_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_peer_list);
    wlan_psoc_obj_lock(psoc);
    objmgr = (((&raw mut (*(psoc)).soc_objmgr)) as *mut wlan_objmgr_psoc_objmgr);
    if (((((*(objmgr)).wlan_peer_count) as i32)) == ((0 as i32))) {
        wlan_psoc_obj_unlock(psoc);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    }
    hash_index = (({ let __a: i32 = (((*(((macaddr) as *const u8)).wrapping_offset(((5 as i32)) as isize))) as i32); let __b: i32 = (64 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u8);
    peer_list = (((&raw mut (*(objmgr)).peer_list)) as *mut wlan_peer_list);
    qdf_spin_lock_bh((((&raw mut (*(peer_list)).peer_list_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_get_peer_by_mac_n_vdev_no_state\0".as_ptr()) as *const u8));
    peer = wlan_obj_psoc_peerlist_get_peer_by_mac_n_bssid_no_state((((((((&raw mut (*(peer_list)).peer_hash)) as *mut qdf_list_s)).wrapping_offset((hash_index) as isize))) as *mut qdf_list_s), macaddr, bssid, pdev_id, dbg_id);
    qdf_spin_unlock_bh((((&raw mut (*(peer_list)).peer_list_lock)) as *mut qdf_spinlock));
    wlan_psoc_obj_unlock(psoc);
    return peer;
}

// source line 2498
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_get_peer_by_mac_n_vdev(mut psoc: *mut wlan_objmgr_psoc, mut pdev_id: u8, mut bssid: *mut u8, mut macaddr: *mut u8, mut dbg_id: u32) -> *mut wlan_objmgr_peer {
    let mut objmgr: *mut wlan_objmgr_psoc_objmgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc_objmgr);
    let mut hash_index: u8 = 0 as u8;
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_list: *mut wlan_peer_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_peer_list);
    wlan_psoc_obj_lock(psoc);
    objmgr = (((&raw mut (*(psoc)).soc_objmgr)) as *mut wlan_objmgr_psoc_objmgr);
    if (((((*(objmgr)).wlan_peer_count) as i32)) == ((0 as i32))) {
        wlan_psoc_obj_unlock(psoc);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    }
    hash_index = (({ let __a: i32 = (((*(((macaddr) as *const u8)).wrapping_offset(((5 as i32)) as isize))) as i32); let __b: i32 = (64 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u8);
    peer_list = (((&raw mut (*(objmgr)).peer_list)) as *mut wlan_peer_list);
    qdf_spin_lock_bh((((&raw mut (*(peer_list)).peer_list_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_get_peer_by_mac_n_vdev\0".as_ptr()) as *const u8));
    peer = wlan_obj_psoc_peerlist_get_peer_by_mac_n_bssid((((((((&raw mut (*(peer_list)).peer_hash)) as *mut qdf_list_s)).wrapping_offset((hash_index) as isize))) as *mut qdf_list_s), macaddr, bssid, pdev_id, dbg_id);
    qdf_spin_unlock_bh((((&raw mut (*(peer_list)).peer_list_lock)) as *mut qdf_spinlock));
    wlan_psoc_obj_unlock(psoc);
    return peer;
}

// source line 2563
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_get_peer_nolock(mut psoc: *mut wlan_objmgr_psoc, mut pdev_id: u8, mut macaddr: *mut u8, mut dbg_id: u32) -> *mut wlan_objmgr_peer {
    let mut objmgr: *mut wlan_objmgr_psoc_objmgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc_objmgr);
    let mut hash_index: u8 = 0 as u8;
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_list: *mut wlan_peer_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_peer_list);
    objmgr = (((&raw mut (*(psoc)).soc_objmgr)) as *mut wlan_objmgr_psoc_objmgr);
    if (((((*(objmgr)).wlan_peer_count) as i32)) == ((0 as i32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    }
    hash_index = (({ let __a: i32 = (((*(((macaddr) as *const u8)).wrapping_offset(((5 as i32)) as isize))) as i32); let __b: i32 = (64 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u8);
    peer_list = (((&raw mut (*(objmgr)).peer_list)) as *mut wlan_peer_list);
    peer = wlan_obj_psoc_peerlist_get_peer_by_pdev_id((((((((&raw mut (*(peer_list)).peer_hash)) as *mut qdf_list_s)).wrapping_offset((hash_index) as isize))) as *mut qdf_list_s), ((macaddr) as *const u8), pdev_id, dbg_id);
    return peer;
}

// source line 2626
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_get_peer_no_state(mut psoc: *mut wlan_objmgr_psoc, mut pdev_id: u8, mut macaddr: *mut u8, mut dbg_id: u32) -> *mut wlan_objmgr_peer {
    let mut objmgr: *mut wlan_objmgr_psoc_objmgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc_objmgr);
    let mut hash_index: u8 = 0 as u8;
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_list: *mut wlan_peer_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_peer_list);
    wlan_psoc_obj_lock(psoc);
    objmgr = (((&raw mut (*(psoc)).soc_objmgr)) as *mut wlan_objmgr_psoc_objmgr);
    if (((((*(objmgr)).wlan_peer_count) as i32)) == ((0 as i32))) {
        wlan_psoc_obj_unlock(psoc);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    }
    hash_index = (({ let __a: i32 = (((*(((macaddr) as *const u8)).wrapping_offset(((5 as i32)) as isize))) as i32); let __b: i32 = (64 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u8);
    peer_list = (((&raw mut (*(objmgr)).peer_list)) as *mut wlan_peer_list);
    qdf_spin_lock_bh((((&raw mut (*(peer_list)).peer_list_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_get_peer_no_state\0".as_ptr()) as *const u8));
    peer = wlan_obj_psoc_peerlist_get_peer_no_state((((((((&raw mut (*(peer_list)).peer_hash)) as *mut qdf_list_s)).wrapping_offset((hash_index) as isize))) as *mut qdf_list_s), macaddr, pdev_id, dbg_id);
    qdf_spin_unlock_bh((((&raw mut (*(peer_list)).peer_list_lock)) as *mut qdf_spinlock));
    wlan_psoc_obj_unlock(psoc);
    return peer;
}

// source line 2698
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_populate_logically_deleted_peerlist_by_mac_n_vdev(mut psoc: *mut wlan_objmgr_psoc, mut pdev_id: u8, mut bssid: *mut u8, mut macaddr: *mut u8, mut dbg_id: u32) -> *mut qdf_list_s {
    let mut objmgr: *mut wlan_objmgr_psoc_objmgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc_objmgr);
    let mut hash_index: u8 = 0 as u8;
    let mut peer_list: *mut wlan_peer_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_peer_list);
    let mut logical_del_peer_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    wlan_psoc_obj_lock(psoc);
    objmgr = (((&raw mut (*(psoc)).soc_objmgr)) as *mut wlan_objmgr_psoc_objmgr);
    if (((((*(objmgr)).wlan_peer_count) as i32)) == ((0 as i32))) {
        wlan_psoc_obj_unlock(psoc);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    }
    hash_index = (({ let __a: i32 = (((*(((macaddr) as *const u8)).wrapping_offset(((5 as i32)) as isize))) as i32); let __b: i32 = (64 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u8);
    peer_list = (((&raw mut (*(objmgr)).peer_list)) as *mut wlan_peer_list);
    qdf_spin_lock_bh((((&raw mut (*(peer_list)).peer_list_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_populate_logically_deleted_peerlist_by_mac_n_vdev\0".as_ptr()) as *const u8));
    logical_del_peer_list = wlan_obj_psoc_populate_logically_del_peerlist_by_mac_n_bssid((((((((&raw mut (*(peer_list)).peer_hash)) as *mut qdf_list_s)).wrapping_offset((hash_index) as isize))) as *mut qdf_list_s), macaddr, bssid, pdev_id, dbg_id);
    qdf_spin_unlock_bh((((&raw mut (*(peer_list)).peer_list_lock)) as *mut qdf_spinlock));
    wlan_psoc_obj_unlock(psoc);
    return logical_del_peer_list;
}

// source line 2736
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_psoc_get_comp_private_obj(mut psoc: *mut wlan_objmgr_psoc, mut id: u32) -> *mut core::ffi::c_void {
    let mut comp_private_obj: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if ((id) >= ((((54 as i32)) as u32))) {
        {
            {
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    if (!(!(psoc).is_null())) {
        {
            {
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    comp_private_obj = (*((((&raw mut (*(psoc)).soc_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize));
    return comp_private_obj;
}

// source line 2758
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_psoc_get_ref(mut psoc: *mut wlan_objmgr_psoc, mut id: u32) {
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc obj is NULL for id:%d\0".as_ptr()) as *const u8), ((b"wlan_objmgr_psoc_get_ref\0".as_ptr()) as *const u8), id);
        {
            {
            }
        }
        return;
    }
    qdf_atomic_inc((((&raw mut ((*(psoc)).soc_objmgr).ref_cnt)) as *mut atomic_t));
    qdf_atomic_inc((((((((&raw mut ((*(psoc)).soc_objmgr).ref_id_dbg)) as *mut atomic_t)).wrapping_offset((id) as isize))) as *mut atomic_t));
    return;
}

// source line 2773
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_psoc_try_get_ref(mut psoc: *mut wlan_objmgr_psoc, mut id: u32) -> u32 {
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc obj is NULL for id:%d\0".as_ptr()) as *const u8), ((b"wlan_objmgr_psoc_try_get_ref\0".as_ptr()) as *const u8), id);
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    wlan_psoc_obj_lock(psoc);
    if (((*(psoc)).obj_state) != ((((1 as i32)) as u32))) {
        wlan_psoc_obj_unlock(psoc);
        if (((({ let __lp = ((&raw mut ((*(psoc)).soc_objmgr).print_cnt)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as i32)) <= ((0 as i32))) {
            qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: [Ref id: %d] psoc is not in Created state(%d)\0".as_ptr()) as *const u8), ((b"wlan_objmgr_psoc_try_get_ref\0".as_ptr()) as *const u8), id, (*(psoc)).obj_state);
        }
        return (((1 as i32)) as u32);
    }
    wlan_objmgr_psoc_get_ref(psoc, id);
    wlan_psoc_obj_unlock(psoc);
    return (0 as u32);
}

// source line 2802
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_psoc_release_ref(mut psoc: *mut wlan_objmgr_psoc, mut id: u32) {
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc obj is NULL for id:%d\0".as_ptr()) as *const u8), ((b"wlan_objmgr_psoc_release_ref\0".as_ptr()) as *const u8), id);
        {
            {
            }
        }
        return;
    }
    if (!((qdf_atomic_read((((((((&raw mut ((*(psoc)).soc_objmgr).ref_id_dbg)) as *mut atomic_t)).wrapping_offset((id) as isize))) as *mut atomic_t))) != 0)) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc ref cnt was not taken by %d\0".as_ptr()) as *const u8), ((b"wlan_objmgr_psoc_release_ref\0".as_ptr()) as *const u8), id);
        wlan_objmgr_print_ref_ids((((&raw mut ((*(psoc)).soc_objmgr).ref_id_dbg)) as *mut atomic_t), (((1 as i32)) as u32));
    }
    if (!((qdf_atomic_read((((&raw mut ((*(psoc)).soc_objmgr).ref_cnt)) as *mut atomic_t))) != 0)) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc ref cnt is 0\0".as_ptr()) as *const u8), ((b"wlan_objmgr_psoc_release_ref\0".as_ptr()) as *const u8));
        return;
    }
    qdf_atomic_dec((((((((&raw mut ((*(psoc)).soc_objmgr).ref_id_dbg)) as *mut atomic_t)).wrapping_offset((id) as isize))) as *mut atomic_t));
    if (qdf_atomic_dec_and_test((((&raw mut ((*(psoc)).soc_objmgr).ref_cnt)) as *mut atomic_t))) != 0 {
        wlan_objmgr_psoc_obj_destroy(psoc);
    }
    return;
}

// source line 2833
unsafe extern "C" fn wlan_objmgr_psoc_peer_ref_print(mut psoc: *mut wlan_objmgr_psoc, mut obj: *mut core::ffi::c_void, mut args: *mut core::ffi::c_void) {
    let mut peer: *mut wlan_objmgr_peer = ((obj) as *mut wlan_objmgr_peer);
    let mut obj_state: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut macaddr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    wlan_peer_obj_lock(peer);
    macaddr = wlan_peer_get_macaddr(peer);
    obj_state = (*(peer)).obj_state;
    vdev_id = wlan_vdev_get_id(wlan_peer_get_vdev(peer));
    wlan_peer_obj_unlock(peer);
    qdf_trace_msg((((87 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Peer MAC:%pMstate:%d vdev_id:%d\0".as_ptr()) as *const u8), ((b"wlan_objmgr_psoc_peer_ref_print\0".as_ptr()) as *const u8), macaddr, obj_state, ((vdev_id) as i32));
    wlan_objmgr_print_peer_ref_ids(peer, (((1 as i32)) as u32));
}

// source line 2852
unsafe extern "C" fn wlan_objmgr_psoc_vdev_ref_print(mut psoc: *mut wlan_objmgr_psoc, mut obj: *mut core::ffi::c_void, mut args: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((obj) as *mut wlan_objmgr_vdev);
    let mut obj_state: u32 = 0 as u32;
    let mut id: u8 = 0 as u8;
    wlan_vdev_obj_lock(vdev);
    id = wlan_vdev_get_id(vdev);
    obj_state = (*(vdev)).obj_state;
    wlan_vdev_obj_unlock(vdev);
    qdf_trace_msg((((87 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Vdev ID is %d, state %d\0".as_ptr()) as *const u8), ((b"wlan_objmgr_psoc_vdev_ref_print\0".as_ptr()) as *const u8), ((id) as i32), obj_state);
    wlan_objmgr_print_ref_ids((((&raw mut ((*(vdev)).vdev_objmgr).ref_id_dbg)) as *mut atomic_t), (((1 as i32)) as u32));
}

// source line 2869
unsafe extern "C" fn wlan_objmgr_psoc_pdev_ref_print(mut psoc: *mut wlan_objmgr_psoc, mut obj: *mut core::ffi::c_void, mut args: *mut core::ffi::c_void) {
    let mut pdev: *mut wlan_objmgr_pdev = ((obj) as *mut wlan_objmgr_pdev);
    let mut id: u8 = 0 as u8;
    wlan_pdev_obj_lock(pdev);
    id = wlan_objmgr_pdev_get_pdev_id(pdev);
    wlan_pdev_obj_unlock(pdev);
    qdf_trace_msg((((87 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: pdev ID is %d\0".as_ptr()) as *const u8), ((b"wlan_objmgr_psoc_pdev_ref_print\0".as_ptr()) as *const u8), ((id) as i32));
    wlan_objmgr_print_ref_ids((((&raw mut ((*(pdev)).pdev_objmgr).ref_id_dbg)) as *mut atomic_t), (((1 as i32)) as u32));
}

// source line 2884
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_print_ref_all_objects_per_psoc(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    qdf_trace_msg((((87 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Ref counts of PEER\0".as_ptr()) as *const u8), ((b"wlan_objmgr_print_ref_all_objects_per_psoc\0".as_ptr()) as *const u8));
    wlan_objmgr_iterate_obj_list_all_noref(psoc, (((3 as i32)) as u32), Some(wlan_objmgr_psoc_peer_ref_print), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    qdf_trace_msg((((87 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Ref counts of VDEV\0".as_ptr()) as *const u8), ((b"wlan_objmgr_print_ref_all_objects_per_psoc\0".as_ptr()) as *const u8));
    wlan_objmgr_iterate_obj_list_all_noref(psoc, (((2 as i32)) as u32), Some(wlan_objmgr_psoc_vdev_ref_print), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    qdf_trace_msg((((87 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Ref counts of PDEV\0".as_ptr()) as *const u8), ((b"wlan_objmgr_print_ref_all_objects_per_psoc\0".as_ptr()) as *const u8));
    wlan_objmgr_iterate_obj_list_all_noref(psoc, (((1 as i32)) as u32), Some(wlan_objmgr_psoc_pdev_ref_print), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    qdf_trace_msg((((87 as i32)) as u32), (((1 as i32)) as u32), ((b"%s:  Ref counts of PSOC\0".as_ptr()) as *const u8), ((b"wlan_objmgr_print_ref_all_objects_per_psoc\0".as_ptr()) as *const u8));
    wlan_objmgr_print_ref_ids((((&raw mut ((*(psoc)).soc_objmgr).ref_id_dbg)) as *mut atomic_t), (((1 as i32)) as u32));
    return (0 as u32);
}

// source line 2905
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_psoc_set_user_config(mut psoc: *mut wlan_objmgr_psoc, mut user_config_data: *mut wlan_objmgr_psoc_user_config) -> u32 {
    if (!(!(user_config_data).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: user_config_data is NULL\0".as_ptr()) as *const u8), ((b"wlan_objmgr_psoc_set_user_config\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    wlan_psoc_obj_lock(psoc);
    qdf_mem_copy((((((&raw mut ((*(psoc)).soc_nif).user_config)) as *mut wlan_objmgr_psoc_user_config)) as *mut core::ffi::c_void), ((user_config_data) as *const core::ffi::c_void), (((4u64)) as u32));
    wlan_psoc_obj_unlock(psoc);
    return (0 as u32);
}

// source line 2921
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_psoc_check_for_pdev_leaks(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut _psoc: *mut wlan_objmgr_psoc_objmgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc_objmgr);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut pdev_id: i32 = 0 as i32;
    let mut leaks: u32 = (0 as u32);
    {
        if (!(!(psoc).is_null())) {
        }
    }
    if (!(!(psoc).is_null())) {
        return leaks;
    }
    wlan_psoc_obj_lock(psoc);
    _psoc = (((&raw mut (*(psoc)).soc_objmgr)) as *mut wlan_objmgr_psoc_objmgr);
    if (!(((*(_psoc)).wlan_pdev_count) != 0)) {
        wlan_psoc_obj_unlock(psoc);
        return leaks;
    }
    qdf_trace_msg((((87 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: objmgr pdev leaks detected for psoc %u!\0".as_ptr()) as *const u8), ((b"wlan_objmgr_psoc_check_for_pdev_leaks\0".as_ptr()) as *const u8), (((*(_psoc)).psoc_id) as i32));
    qdf_trace_msg((((87 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: ----------------------------------------------------\0".as_ptr()) as *const u8), ((b"wlan_objmgr_psoc_check_for_pdev_leaks\0".as_ptr()) as *const u8));
    qdf_trace_msg((((87 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Pdev Id   Refs   Module\0".as_ptr()) as *const u8), ((b"wlan_objmgr_psoc_check_for_pdev_leaks\0".as_ptr()) as *const u8));
    qdf_trace_msg((((87 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: ----------------------------------------------------\0".as_ptr()) as *const u8), ((b"wlan_objmgr_psoc_check_for_pdev_leaks\0".as_ptr()) as *const u8));
    {
        pdev_id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pdev_id; let __nv = (__old).wrapping_add(1); pdev_id = __nv; __old }; }
            if !(((pdev_id) < ((1 as i32)))) { break '__kf_loop_1; }
            if !({ let __v: *mut wlan_objmgr_pdev = (*((((&raw mut ((*(psoc)).soc_objmgr).wlan_pdev_list)) as *mut *mut wlan_objmgr_pdev)).wrapping_offset((pdev_id) as isize)); pdev = __v; __v }).is_null() {
                let mut ref_id_dbg: *mut atomic_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut atomic_t);
                let mut ref_id: i32 = 0 as i32;
                let mut refs: i32 = 0 as i32;
                wlan_pdev_obj_lock(pdev);
                ref_id_dbg = (((&raw mut ((*(pdev)).pdev_objmgr).ref_id_dbg)) as *mut atomic_t);
                {
                    ref_id = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = ref_id; let __nv = (__old).wrapping_add(1); ref_id = __nv; __old }; }
                        if !(((ref_id) < ((108 as i32)))) { break '__kf_loop_2; }
                        if (({ let __v: i32 = qdf_atomic_read(((((ref_id_dbg).wrapping_offset((ref_id) as isize))) as *mut atomic_t)); refs = __v; __v }) > ((0 as i32))) {
                            { let __old = leaks; let __nv = (__old).wrapping_add(1); leaks = __nv; __old };
                            qdf_trace_msg((((87 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: %7u   %4u   %s(%d)\0".as_ptr()) as *const u8), ((b"wlan_objmgr_psoc_check_for_pdev_leaks\0".as_ptr()) as *const u8), pdev_id, refs, string_from_dbgid(((ref_id) as u32)), ref_id);
                        }
                    }
                }
                wlan_pdev_obj_unlock(pdev);
            }
        }
    }
    wlan_psoc_obj_unlock(psoc);
    return leaks;
}

// source line 2966
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_psoc_check_for_vdev_leaks(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut _psoc: *mut wlan_objmgr_psoc_objmgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc_objmgr);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_id: i32 = 0 as i32;
    let mut leaks: u32 = (0 as u32);
    {
        if (!(!(psoc).is_null())) {
        }
    }
    if (!(!(psoc).is_null())) {
        return leaks;
    }
    wlan_psoc_obj_lock(psoc);
    _psoc = (((&raw mut (*(psoc)).soc_objmgr)) as *mut wlan_objmgr_psoc_objmgr);
    if (!(((*(_psoc)).wlan_vdev_count) != 0)) {
        wlan_psoc_obj_unlock(psoc);
        return leaks;
    }
    qdf_trace_msg((((87 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: objmgr vdev leaks detected for psoc %u!\0".as_ptr()) as *const u8), ((b"wlan_objmgr_psoc_check_for_vdev_leaks\0".as_ptr()) as *const u8), (((*(_psoc)).psoc_id) as i32));
    qdf_trace_msg((((87 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: ----------------------------------------------------\0".as_ptr()) as *const u8), ((b"wlan_objmgr_psoc_check_for_vdev_leaks\0".as_ptr()) as *const u8));
    qdf_trace_msg((((87 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Vdev Id   Refs   Module\0".as_ptr()) as *const u8), ((b"wlan_objmgr_psoc_check_for_vdev_leaks\0".as_ptr()) as *const u8));
    qdf_trace_msg((((87 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: ----------------------------------------------------\0".as_ptr()) as *const u8), ((b"wlan_objmgr_psoc_check_for_vdev_leaks\0".as_ptr()) as *const u8));
    {
        vdev_id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = vdev_id; let __nv = (__old).wrapping_add(1); vdev_id = __nv; __old }; }
            if !(((vdev_id) < ((6 as i32)))) { break '__kf_loop_1; }
            if !({ let __v: *mut wlan_objmgr_vdev = (*((((&raw mut ((*(psoc)).soc_objmgr).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((vdev_id) as isize)); vdev = __v; __v }).is_null() {
                let mut ref_id_dbg: *mut atomic_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut atomic_t);
                let mut ref_id: i32 = 0 as i32;
                let mut refs: i32 = 0 as i32;
                wlan_vdev_obj_lock(vdev);
                ref_id_dbg = (((&raw mut ((*(vdev)).vdev_objmgr).ref_id_dbg)) as *mut atomic_t);
                {
                    ref_id = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = ref_id; let __nv = (__old).wrapping_add(1); ref_id = __nv; __old }; }
                        if !(((ref_id) < ((108 as i32)))) { break '__kf_loop_2; }
                        if (({ let __v: i32 = qdf_atomic_read(((((ref_id_dbg).wrapping_offset((ref_id) as isize))) as *mut atomic_t)); refs = __v; __v }) > ((0 as i32))) {
                            { let __old = leaks; let __nv = (__old).wrapping_add(1); leaks = __nv; __old };
                            qdf_trace_msg((((87 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: %7u   %4u   %s(%d)\0".as_ptr()) as *const u8), ((b"wlan_objmgr_psoc_check_for_vdev_leaks\0".as_ptr()) as *const u8), vdev_id, refs, string_from_dbgid(((ref_id) as u32)), ref_id);
                        }
                    }
                }
                wlan_vdev_obj_unlock(vdev);
            }
        }
    }
    wlan_psoc_obj_unlock(psoc);
    return leaks;
}

// source line 3030
#[inline(always)]
unsafe extern "C" fn wlan_objmgr_print_peer_ref_leaks(mut peer: *mut wlan_objmgr_peer, mut vdev_id: i32) {
    qdf_trace_msg((((87 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: %pM %7u   %4u   %s\0".as_ptr()) as *const u8), ((b"wlan_objmgr_print_peer_ref_leaks\0".as_ptr()) as *const u8), (((&raw mut (*(peer)).macaddr)) as *mut u8), vdev_id, qdf_atomic_read((((&raw mut ((*(peer)).peer_objmgr).ref_cnt)) as *mut atomic_t)), ((b"TOTAL_REF_COUNT\0".as_ptr()) as *mut u8));
}

// source line 3040
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_psoc_check_for_peer_leaks(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut _psoc: *mut wlan_objmgr_psoc_objmgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc_objmgr);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_id: i32 = 0 as i32;
    let mut leaks: u32 = (0 as u32);
    {
        if (!(!(psoc).is_null())) {
        }
    }
    if (!(!(psoc).is_null())) {
        return leaks;
    }
    wlan_psoc_obj_lock(psoc);
    _psoc = (((&raw mut (*(psoc)).soc_objmgr)) as *mut wlan_objmgr_psoc_objmgr);
    if (((!(((*(_psoc)).temp_peer_count) != 0))) && ((!(((*(_psoc)).wlan_peer_count) != 0)))) {
        wlan_psoc_obj_unlock(psoc);
        return leaks;
    }
    qdf_trace_msg((((87 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: objmgr peer leaks detected for psoc %u!\0".as_ptr()) as *const u8), ((b"wlan_objmgr_psoc_check_for_peer_leaks\0".as_ptr()) as *const u8), (((*(_psoc)).psoc_id) as i32));
    qdf_trace_msg((((87 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: ----------------------------------------------------\0".as_ptr()) as *const u8), ((b"wlan_objmgr_psoc_check_for_peer_leaks\0".as_ptr()) as *const u8));
    qdf_trace_msg((((87 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Peer MAC          Vdev Id   Refs   Module\0".as_ptr()) as *const u8), ((b"wlan_objmgr_psoc_check_for_peer_leaks\0".as_ptr()) as *const u8));
    qdf_trace_msg((((87 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: ----------------------------------------------------\0".as_ptr()) as *const u8), ((b"wlan_objmgr_psoc_check_for_peer_leaks\0".as_ptr()) as *const u8));
    {
        vdev_id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = vdev_id; let __nv = (__old).wrapping_add(1); vdev_id = __nv; __old }; }
            if !(((vdev_id) < ((6 as i32)))) { break '__kf_loop_1; }
            if !({ let __v: *mut wlan_objmgr_vdev = (*((((&raw mut ((*(psoc)).soc_objmgr).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((vdev_id) as isize)); vdev = __v; __v }).is_null() {
                let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
                wlan_vdev_obj_lock(vdev);
                {
                    peer = { {
}
((((((((*((((&raw mut (*((((&raw mut ((*(vdev)).vdev_objmgr).wlan_peer_list)) as *mut qdf_list_s))).anchor)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_objmgr_peer) };
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut wlan_objmgr_peer = { {
}
(((((((((*(peer)).vdev_peer).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_objmgr_peer) }; peer = __v; __v }; }
                        if !((!((list_is_head((((((&raw mut (*(peer)).vdev_peer)) as *mut list_head)) as *const list_head), (((((&raw mut (*((((&raw mut ((*(vdev)).vdev_objmgr).wlan_peer_list)) as *mut qdf_list_s))).anchor)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                        wlan_peer_obj_lock(peer);
                        { let __old = leaks; let __nv = __old.wrapping_add(((qdf_atomic_read((((&raw mut ((*(peer)).peer_objmgr).ref_cnt)) as *mut atomic_t))) as u32)); leaks = __nv; __nv };
                        wlan_objmgr_print_peer_ref_leaks(peer, vdev_id);
                        wlan_peer_obj_unlock(peer);
                    }
                }
                wlan_vdev_obj_unlock(vdev);
            }
        }
    }
    wlan_psoc_obj_unlock(psoc);
    return leaks;
}

// source line 3082
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_psoc_check_for_leaks(mut psoc: *mut wlan_objmgr_psoc) {
    let mut _psoc: *mut wlan_objmgr_psoc_objmgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc_objmgr);
    let mut peer_leaks: u32 = (0 as u32);
    let mut vdev_leaks: u32 = (0 as u32);
    let mut pdev_leaks: u32 = (0 as u32);
    _psoc = (((&raw mut (*(psoc)).soc_objmgr)) as *mut wlan_objmgr_psoc_objmgr);
    peer_leaks = wlan_objmgr_psoc_check_for_peer_leaks(psoc);
    vdev_leaks = wlan_objmgr_psoc_check_for_vdev_leaks(psoc);
    pdev_leaks = wlan_objmgr_psoc_check_for_pdev_leaks(psoc);
    if (((((peer_leaks) != 0) || ((vdev_leaks) != 0))) || ((pdev_leaks) != 0)) {
        {
        }
    }
}

