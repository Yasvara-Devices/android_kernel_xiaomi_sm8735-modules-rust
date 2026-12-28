// ===========================================================================
// LAYER 1: Module Core Logic — wlan_objmgr_vdev_obj
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/src/wlan_objmgr_vdev_obj.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_vdev_obj_create: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_vdev_obj_create ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_vdev_mlo_dev_ctxt_attach: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_vdev_mlo_dev_ctxt_attach ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_vdev_mlo_dev_ctxt_detach: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_vdev_mlo_dev_ctxt_detach ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_vdev_obj_delete: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_vdev_obj_delete ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_vdev_component_obj_attach: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_vdev_component_obj_attach ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_vdev_component_obj_detach: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_vdev_component_obj_detach ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_iterate_peerobj_list: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_iterate_peerobj_list ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_vdev_find_peer_by_mac: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_vdev_find_peer_by_mac ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_vdev_get_comp_private_obj: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_vdev_get_comp_private_obj ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_vdev_get_ref: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_vdev_get_ref ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_vdev_try_get_ref: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_vdev_try_get_ref ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_vdev_release_ref: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_vdev_release_ref ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_vdev_get_bss_peer_mac: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_vdev_get_bss_peer_mac ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_vdev_mlme_is_tdls_vdev: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_vdev_mlme_is_tdls_vdev ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_vdev_mlme_is_mlo_vdev: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_vdev_mlme_is_mlo_vdev ; .previous");

// source line 41
unsafe extern "C" fn wlan_objmgr_vdev_object_status(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut id: u8 = 0 as u8;
    let mut status: u32 = (0 as u32);
    wlan_vdev_obj_lock(vdev);
    {
        id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
            if !(((((id) as i32)) < ((54 as i32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(vdev)).obj_status)) as *mut u32)).wrapping_offset((id) as isize))) == ((((39 as i32)) as u32))) {
                continue '__kf_loop_1;
            } else {
                if (((*((((&raw mut (*(vdev)).obj_status)) as *mut u32)).wrapping_offset((id) as isize))) == ((((40 as i32)) as u32))) {
                    if (!(!((*((((&raw mut (*(vdev)).vdev_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize))).is_null())) {
                        status = (((40 as i32)) as u32);
                        break '__kf_loop_1;
                    }
                } else {
                    if (((((*((((&raw mut (*(vdev)).obj_status)) as *mut u32)).wrapping_offset((id) as isize))) == ((((2 as i32)) as u32)))) || ((((*((((&raw mut (*(vdev)).obj_status)) as *mut u32)).wrapping_offset((id) as isize))) == ((((16 as i32)) as u32))))) {
                        status = (((16 as i32)) as u32);
                        break '__kf_loop_1;
                    }
                }
            }
        }
    }
    wlan_vdev_obj_unlock(vdev);
    return status;
}

// source line 78
unsafe extern "C" fn wlan_objmgr_vdev_obj_free(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_objmgr_vdev_obj_free\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL for vdev-id: %d\0".as_ptr()) as *const u8), ((b"wlan_objmgr_vdev_obj_free\0".as_ptr()) as *const u8), ((((*(vdev)).vdev_objmgr).vdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL in pdev\0".as_ptr()) as *const u8), ((b"wlan_objmgr_vdev_obj_free\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((wlan_objmgr_pdev_vdev_detach(pdev, vdev)) == ((((16 as i32)) as u32))) {
        return (((16 as i32)) as u32);
    }
    if ((wlan_objmgr_psoc_vdev_detach(psoc, vdev)) == ((((16 as i32)) as u32))) {
        return (((16 as i32)) as u32);
    }
    wlan_objmgr_vdev_trace_del_ref_list(vdev);
    wlan_objmgr_vdev_trace_deinit_lock(vdev);
    qdf_spinlock_destroy((((&raw mut (*(vdev)).vdev_lock)) as *mut qdf_spinlock));
    wlan_destroy_vdev_mlo_lock(vdev);
    __qdf_mem_free(((((*(vdev)).vdev_mlme).bss_chan) as *mut core::ffi::c_void));
    __qdf_mem_free(((((*(vdev)).vdev_mlme).des_chan) as *mut core::ffi::c_void));
    __qdf_mem_free(((vdev) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 124
unsafe extern "C" fn wlan_objmgr_vdev_get_osif_priv(mut vdev: *mut wlan_objmgr_vdev) -> *mut vdev_osif_priv {
    let mut osif_priv: *mut vdev_osif_priv = (((vdev).wrapping_offset(((1 as i32)) as isize)) as *mut vdev_osif_priv);
    return osif_priv;
}

// source line 151
#[inline(always)]
unsafe extern "C" fn wlan_vdev_mlme_set_wfd_mode(mut vdev: *mut wlan_objmgr_vdev, mut params: *mut wlan_vdev_create_params) {
}

// source line 157
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_vdev_obj_create(mut pdev: *mut wlan_objmgr_pdev, mut params: *mut wlan_vdev_create_params) -> *mut wlan_objmgr_vdev {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut id: u8 = 0 as u8;
    let mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>::None);
    let mut stat_handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void, u32)> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void, u32)>::None);
    let mut arg: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut obj_status: u32 = 0 as u32;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_objmgr_vdev_obj_create\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL for pdev-id:%d\0".as_ptr()) as *const u8), ((b"wlan_objmgr_vdev_obj_create\0".as_ptr()) as *const u8), ((((*(pdev)).pdev_objmgr).wlan_pdev_id) as i32));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    vdev = ((__qdf_mem_malloc((((1400u64)).wrapping_add((*(params)).size_vdev_priv)), ((b"wlan_objmgr_vdev_obj_create\0".as_ptr()) as *const u8), (((181 as i32)) as u32))) as *mut wlan_objmgr_vdev);
    if (!(!(vdev).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    (*(vdev)).obj_state = (0 as u32);
    ((*(vdev)).vdev_mlme).bss_chan = ((__qdf_mem_malloc((40u64), ((b"wlan_objmgr_vdev_obj_create\0".as_ptr()) as *const u8), (((186 as i32)) as u32))) as *mut wlan_channel);
    if (!(!(((*(vdev)).vdev_mlme).bss_chan).is_null())) {
        __qdf_mem_free(((vdev) as *mut core::ffi::c_void));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    ((*(vdev)).vdev_mlme).des_chan = ((__qdf_mem_malloc((40u64), ((b"wlan_objmgr_vdev_obj_create\0".as_ptr()) as *const u8), (((192 as i32)) as u32))) as *mut wlan_channel);
    if (!(!(((*(vdev)).vdev_mlme).des_chan).is_null())) {
        __qdf_mem_free(((((*(vdev)).vdev_mlme).bss_chan) as *mut core::ffi::c_void));
        __qdf_mem_free(((vdev) as *mut core::ffi::c_void));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    wlan_create_vdev_mlo_lock(vdev);
    wlan_objmgr_vdev_trace_init_lock(vdev);
    qdf_spinlock_create((((&raw mut (*(vdev)).vdev_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_vdev_obj_create\0".as_ptr()) as *const u8), (203 as i32));
    if ((wlan_objmgr_psoc_vdev_attach(psoc, vdev)) != ((0 as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc vdev attach failed for vdev-id:%d\0".as_ptr()) as *const u8), ((b"wlan_objmgr_vdev_obj_create\0".as_ptr()) as *const u8), ((((*(vdev)).vdev_objmgr).vdev_id) as i32));
        __qdf_mem_free(((((*(vdev)).vdev_mlme).bss_chan) as *mut core::ffi::c_void));
        __qdf_mem_free(((((*(vdev)).vdev_mlme).des_chan) as *mut core::ffi::c_void));
        wlan_destroy_vdev_mlo_lock(vdev);
        qdf_spinlock_destroy((((&raw mut (*(vdev)).vdev_lock)) as *mut qdf_spinlock));
        wlan_objmgr_vdev_trace_deinit_lock(vdev);
        __qdf_mem_free(((vdev) as *mut core::ffi::c_void));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    wlan_vdev_set_pdev(vdev, pdev);
    if ((wlan_objmgr_pdev_vdev_attach(pdev, vdev)) != ((0 as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev vdev attach failed for vdev-id:%d\0".as_ptr()) as *const u8), ((b"wlan_objmgr_vdev_obj_create\0".as_ptr()) as *const u8), ((((*(vdev)).vdev_objmgr).vdev_id) as i32));
        wlan_objmgr_psoc_vdev_detach(psoc, vdev);
        __qdf_mem_free(((((*(vdev)).vdev_mlme).bss_chan) as *mut core::ffi::c_void));
        __qdf_mem_free(((((*(vdev)).vdev_mlme).des_chan) as *mut core::ffi::c_void));
        wlan_destroy_vdev_mlo_lock(vdev);
        qdf_spinlock_destroy((((&raw mut (*(vdev)).vdev_lock)) as *mut qdf_spinlock));
        wlan_objmgr_vdev_trace_deinit_lock(vdev);
        __qdf_mem_free(((vdev) as *mut core::ffi::c_void));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    wlan_vdev_mlme_set_opmode(vdev, (*(params)).opmode);
    wlan_vdev_mlme_set_macaddr(vdev, (((&raw mut (*(params)).macaddr)) as *mut u8));
    wlan_vdev_mlme_set_mataddr(vdev, (((&raw mut (*(params)).mataddr)) as *mut u8));
    wlan_vdev_mlme_set_mldaddr(vdev, (((&raw mut (*(params)).mldaddr)) as *mut u8));
    wlan_vdev_mlme_set_linkaddr(vdev, (((&raw mut (*(params)).macaddr)) as *mut u8));
    wlan_vdev_mlme_set_mlo_sap_sync_disable(vdev, (*(params)).mlo_sap_sync_disable);
    ((*(vdev)).vdev_objmgr).c_flags = (*(params)).flags;
    ((*(vdev)).vdev_nif).osdev = wlan_objmgr_vdev_get_osif_priv(vdev);
    wlan_vdev_mlme_set_wfd_mode(vdev, params);
    ((*(vdev)).vdev_objmgr).wlan_peer_count = (0 as u16);
    wlan_objmgr_vdev_init_ml_peer_count(vdev);
    qdf_atomic_init((((&raw mut ((*(vdev)).vdev_objmgr).ref_cnt)) as *mut atomic_t));
    ((*(vdev)).vdev_objmgr).print_cnt = (0 as u8);
    wlan_objmgr_vdev_get_ref(vdev, (0 as u32));
    if ((wlan_vdev_mlme_get_opmode(vdev)) == ((0 as u32))) {
        ((*(vdev)).vdev_objmgr).max_peer_count = (((2 as i32)) as u16);
    } else {
        ((*(vdev)).vdev_objmgr).max_peer_count = wlan_pdev_get_max_peer_count(pdev);
    }
    wlan_vdev_init_skip_pumac_cnt(vdev);
    if !((*(params)).legacy_osif).is_null() {
        (*(((*(vdev)).vdev_nif).osdev)).legacy_osif_priv = (*(params)).legacy_osif;
    }
    qdf_list_create((((&raw mut ((*(vdev)).vdev_objmgr).wlan_peer_list)) as *mut qdf_list_s), ((((((((*(vdev)).vdev_objmgr).max_peer_count) as i32)).wrapping_add((128 as i32)))) as u32));
    {
        id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
            if !(((((id) as i32)) < ((54 as i32)))) { break '__kf_loop_1; }
            handler = (*((((&raw mut (*(g_umac_glb_obj)).vdev_create_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize));
            arg = (*((((&raw mut (*(g_umac_glb_obj)).vdev_create_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize));
            if (handler).is_some() {
                (*((((&raw mut (*(vdev)).obj_status)) as *mut u32)).wrapping_offset((id) as isize)) = ((handler).unwrap_unchecked())(vdev, arg);
            } else {
                (*((((&raw mut (*(vdev)).obj_status)) as *mut u32)).wrapping_offset((id) as isize)) = (((39 as i32)) as u32);
            }
        }
    }
    obj_status = wlan_objmgr_vdev_object_status(vdev);
    if ((obj_status) == ((0 as u32))) {
        (*(vdev)).obj_state = (((1 as i32)) as u32);
        {
            id = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
                if !(((((id) as i32)) < ((54 as i32)))) { break '__kf_loop_2; }
                stat_handler = (*((((&raw mut (*(g_umac_glb_obj)).vdev_status_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void, u32)>)).wrapping_offset((id) as isize));
                arg = (*((((&raw mut (*(g_umac_glb_obj)).vdev_status_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize));
                if (stat_handler).is_some() {
                    ((stat_handler).unwrap_unchecked())(vdev, arg, (0 as u32));
                }
            }
        }
    } else {
        if ((obj_status) == ((((40 as i32)) as u32))) {
            (*(vdev)).obj_state = (((3 as i32)) as u32);
        } else {
            if ((obj_status) == ((((16 as i32)) as u32))) {
                qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV comp objects creation failed for vdev-id:%d\0".as_ptr()) as *const u8), ((b"wlan_objmgr_vdev_obj_create\0".as_ptr()) as *const u8), ((((*(vdev)).vdev_objmgr).vdev_id) as i32));
                wlan_objmgr_vdev_obj_delete(vdev);
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
            }
        }
    }
    wlan_minidump_log(((vdev) as *mut core::ffi::c_void), (1400u64), ((psoc) as *mut core::ffi::c_void), (((56 as i32)) as u32), ((b"wlan_objmgr_vdev\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((87 as i32)) as u32), ((b"Created vdev %d\0".as_ptr()) as *const u8), ((((*(vdev)).vdev_objmgr).vdev_id) as i32));
    obj_status = wlan_objmgr_vdev_mlo_dev_ctxt_attach(vdev);
    if ((obj_status) != ((0 as u32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    return vdev;
}

// source line 329
unsafe extern "C" fn wlan_objmgr_vdev_obj_destroy(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut id: i8 = 0 as i8;
    let mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>::None);
    let mut obj_status: u32 = 0 as u32;
    let mut arg: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut vdev_id: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_objmgr_vdev_obj_destroy\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get psoc\0".as_ptr()) as *const u8), ((b"wlan_objmgr_vdev_obj_destroy\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wlan_objmgr_notify_destroy(((vdev) as *mut core::ffi::c_void), (((2 as i32)) as u32));
    vdev_id = wlan_vdev_get_id(vdev);
    __qdf_trace_noop((((87 as i32)) as u32), ((b"Physically deleting vdev %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    if (((*(vdev)).obj_state) != ((((6 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: VDEV object delete is not invoked vdevid:%d objstate:%d\0".as_ptr()) as *const u8), ((b"wlan_objmgr_vdev_obj_destroy\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), (*(vdev)).obj_state);
        return (((16 as i32)) as u32);
    }
    wlan_minidump_remove(((vdev) as *mut core::ffi::c_void), (1400u64), ((wlan_vdev_get_psoc(vdev)) as *mut core::ffi::c_void), (((56 as i32)) as u32), ((b"wlan_objmgr_vdev\0".as_ptr()) as *const u8));
    obj_status = wlan_objmgr_vdev_mlo_dev_ctxt_detach(vdev);
    if ((obj_status) != ((0 as u32))) {
        return obj_status;
    }
    {
        id = (((53 as i32)) as i8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = (__old).wrapping_sub(1); id = __nv; __old }; }
            if !(((((id) as i32)) >= ((0 as i32)))) { break '__kf_loop_1; }
            handler = (*((((&raw mut (*(g_umac_glb_obj)).vdev_destroy_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize));
            arg = (*((((&raw mut (*(g_umac_glb_obj)).vdev_destroy_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize));
            if (((handler).is_some()) && ((((((*((((&raw mut (*(vdev)).obj_status)) as *mut u32)).wrapping_offset((id) as isize))) == ((0 as u32)))) || ((((*((((&raw mut (*(vdev)).obj_status)) as *mut u32)).wrapping_offset((id) as isize))) == ((((40 as i32)) as u32))))))) {
                (*((((&raw mut (*(vdev)).obj_status)) as *mut u32)).wrapping_offset((id) as isize)) = ((handler).unwrap_unchecked())(vdev, arg);
            } else {
                (*((((&raw mut (*(vdev)).obj_status)) as *mut u32)).wrapping_offset((id) as isize)) = (((39 as i32)) as u32);
            }
        }
    }
    obj_status = wlan_objmgr_vdev_object_status(vdev);
    if ((obj_status) == ((((16 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV object deletion failed: vdev-id: %d\0".as_ptr()) as *const u8), ((b"wlan_objmgr_vdev_obj_destroy\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    if ((obj_status) == ((((40 as i32)) as u32))) {
        (*(vdev)).obj_state = (((4 as i32)) as u32);
        return (((40 as i32)) as u32);
    }
    return wlan_objmgr_vdev_obj_free(vdev);
}

// source line 405
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_vdev_mlo_dev_ctxt_attach(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = (0 as u32);
    let mut mld_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get psoc\0".as_ptr()) as *const u8), ((b"wlan_objmgr_vdev_mlo_dev_ctxt_attach\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    mld_addr = ((wlan_vdev_mlme_get_mldaddr(vdev)) as *mut qdf_mac_addr);
    if qdf_is_macaddr_zero(((mld_addr) as *const qdf_mac_addr)) {
        return status;
    }
    status = cdp_mlo_dev_ctxt_attach(((wlan_psoc_get_dp_handle(psoc)) as *mut cdp_soc_t), wlan_vdev_get_id(vdev), ((mld_addr) as *mut u8));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Fail to attach vdev to DP MLO Dev ctxt\0".as_ptr()) as *const u8), ((b"wlan_objmgr_vdev_mlo_dev_ctxt_attach\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_obj_delete(vdev);
        return status;
    }
    return status;
}

// source line 470
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_vdev_mlo_dev_ctxt_detach(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    return (0 as u32);
}

// source line 478
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_vdev_obj_delete(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut print_idx: u8 = 0 as u8;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_objmgr_vdev_obj_delete\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((87 as i32)) as u32), ((b"Logically deleting vdev %d\0".as_ptr()) as *const u8), ((((*(vdev)).vdev_objmgr).vdev_id) as i32));
    print_idx = ((qdf_get_pidx()) as u8);
    wlan_objmgr_print_ref_ids((((&raw mut ((*(vdev)).vdev_objmgr).ref_id_dbg)) as *mut atomic_t), (((8 as i32)) as u32));
    wlan_vdev_obj_lock(vdev);
    (*(vdev)).obj_state = (((6 as i32)) as u32);
    wlan_vdev_obj_unlock(vdev);
    wlan_objmgr_notify_log_delete(((vdev) as *mut core::ffi::c_void), (((2 as i32)) as u32));
    wlan_objmgr_vdev_release_ref(vdev, (0 as u32));
    return (0 as u32);
}

// source line 509
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_vdev_component_obj_attach(mut vdev: *mut wlan_objmgr_vdev, mut id: u32, mut comp_priv_obj: *mut core::ffi::c_void, mut status: u32) -> u32 {
    let mut stat_handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void, u32)> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void, u32)>::None);
    let mut arg: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut i: u8 = 0 as u8;
    let mut obj_status: u32 = 0 as u32;
    if ((id) >= ((((54 as i32)) as u32))) {
        return (((38 as i32)) as u32);
    }
    wlan_vdev_obj_lock(vdev);
    if !((*((((&raw mut (*(vdev)).vdev_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize))).is_null() {
        wlan_vdev_obj_unlock(vdev);
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(vdev)).vdev_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = comp_priv_obj;
    (*((((&raw mut (*(vdev)).obj_status)) as *mut u32)).wrapping_offset((id) as isize)) = status;
    wlan_vdev_obj_unlock(vdev);
    if (((*(vdev)).obj_state) != ((((3 as i32)) as u32))) {
        return (0 as u32);
    }
    obj_status = wlan_objmgr_vdev_object_status(vdev);
    if ((obj_status) == ((0 as u32))) {
        (*(vdev)).obj_state = (((1 as i32)) as u32);
    } else {
        if ((obj_status) == ((((16 as i32)) as u32))) {
            (*(vdev)).obj_state = (((7 as i32)) as u32);
        }
    }
    if ((((obj_status) == ((0 as u32)))) || (((obj_status) == ((((16 as i32)) as u32))))) {
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((54 as i32)))) { break '__kf_loop_1; }
                stat_handler = (*((((&raw mut (*(g_umac_glb_obj)).vdev_status_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void, u32)>)).wrapping_offset((i) as isize));
                arg = (*((((&raw mut (*(g_umac_glb_obj)).vdev_status_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize));
                if (stat_handler).is_some() {
                    ((stat_handler).unwrap_unchecked())(vdev, arg, obj_status);
                }
            }
        }
    }
    return (0 as u32);
}

// source line 566
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_vdev_component_obj_detach(mut vdev: *mut wlan_objmgr_vdev, mut id: u32, mut comp_priv_obj: *mut core::ffi::c_void) -> u32 {
    let mut obj_status: u32 = 0 as u32;
    if ((id) >= ((((54 as i32)) as u32))) {
        return (((38 as i32)) as u32);
    }
    wlan_vdev_obj_lock(vdev);
    if (((*((((&raw mut (*(vdev)).vdev_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize))) != (comp_priv_obj)) {
        (*((((&raw mut (*(vdev)).obj_status)) as *mut u32)).wrapping_offset((id) as isize)) = (((16 as i32)) as u32);
        wlan_vdev_obj_unlock(vdev);
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(vdev)).vdev_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*((((&raw mut (*(vdev)).obj_status)) as *mut u32)).wrapping_offset((id) as isize)) = (0 as u32);
    wlan_vdev_obj_unlock(vdev);
    if (((((*(vdev)).obj_state) == ((((4 as i32)) as u32)))) || ((((*(vdev)).obj_state) == ((((5 as i32)) as u32))))) {
        obj_status = wlan_objmgr_vdev_object_status(vdev);
        if ((obj_status) == ((0 as u32))) {
            if (((*(vdev)).obj_state) == ((((4 as i32)) as u32))) {
                (*(vdev)).obj_state = (((2 as i32)) as u32);
            } else {
                if (((*(vdev)).obj_state) == ((((5 as i32)) as u32))) {
                    (*(vdev)).obj_state = (((1 as i32)) as u32);
                }
            }
        } else {
            if ((obj_status) == ((((16 as i32)) as u32))) {
                if (((*(vdev)).obj_state) == ((((4 as i32)) as u32))) {
                    (*(vdev)).obj_state = (((8 as i32)) as u32);
                } else {
                    if (((*(vdev)).obj_state) == ((((5 as i32)) as u32))) {
                        (*(vdev)).obj_state = (((1 as i32)) as u32);
                    }
                }
            }
        }
        if ((((obj_status) == ((0 as u32)))) && ((((*(vdev)).obj_state) == ((((2 as i32)) as u32))))) {
            return wlan_objmgr_vdev_obj_free(vdev);
        }
    }
    return (0 as u32);
}

// source line 642
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_iterate_peerobj_list(mut vdev: *mut wlan_objmgr_vdev, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void, *mut core::ffi::c_void)>, mut arg: *mut core::ffi::c_void, mut dbg_id: u32) -> u32 {
    let mut peer_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_next: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut vdev_id: u8 = 0 as u8;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is NULL\0".as_ptr()) as *const u8), ((b"wlan_objmgr_iterate_peerobj_list\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wlan_vdev_obj_lock(vdev);
    vdev_id = wlan_vdev_get_id(vdev);
    if (((*(vdev)).obj_state) != ((((1 as i32)) as u32))) {
        wlan_vdev_obj_unlock(vdev);
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is not in create state:%d: vdev-id:%d\0".as_ptr()) as *const u8), ((b"wlan_objmgr_iterate_peerobj_list\0".as_ptr()) as *const u8), (*(vdev)).obj_state, ((vdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    wlan_objmgr_vdev_get_ref(vdev, dbg_id);
    peer_list = (((&raw mut ((*(vdev)).vdev_objmgr).wlan_peer_list)) as *mut qdf_list_s);
    if !(peer_list).is_null() {
        peer = wlan_vdev_peer_list_peek_head(peer_list);
        '__kf_loop_1: while !(peer).is_null() {
            peer_next = wlan_peer_get_next_peer_of_vdev(peer_list, peer);
            if ((wlan_objmgr_peer_try_get_ref(peer, dbg_id)) == ((0 as u32))) {
                ((handler).unwrap_unchecked())(vdev, ((peer) as *mut core::ffi::c_void), arg);
                wlan_objmgr_peer_release_ref(peer, dbg_id);
            }
            peer = peer_next;
        }
    }
    wlan_objmgr_vdev_release_ref(vdev, dbg_id);
    wlan_vdev_obj_unlock(vdev);
    return (0 as u32);
}

// source line 693
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_vdev_find_peer_by_mac(mut vdev: *mut wlan_objmgr_vdev, mut peer_mac: *mut u8, mut dbg_id: u32) -> *mut wlan_objmgr_peer {
    let mut peer_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_next: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut vdev_id: u8 = 0 as u8;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is NULL\0".as_ptr()) as *const u8), ((b"wlan_objmgr_vdev_find_peer_by_mac\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    }
    wlan_vdev_obj_lock(vdev);
    vdev_id = wlan_vdev_get_id(vdev);
    if (((*(vdev)).obj_state) != ((((1 as i32)) as u32))) {
        wlan_vdev_obj_unlock(vdev);
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is not in create state:%d: vdev-id:%d\0".as_ptr()) as *const u8), ((b"wlan_objmgr_vdev_find_peer_by_mac\0".as_ptr()) as *const u8), (*(vdev)).obj_state, ((vdev_id) as i32));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    }
    wlan_objmgr_vdev_get_ref(vdev, dbg_id);
    peer_list = (((&raw mut ((*(vdev)).vdev_objmgr).wlan_peer_list)) as *mut qdf_list_s);
    peer = wlan_vdev_peer_list_peek_head(peer_list);
    '__kf_loop_1: while !(peer).is_null() {
        peer_next = wlan_peer_get_next_peer_of_vdev(peer_list, peer);
        if ((wlan_objmgr_peer_try_get_ref(peer, dbg_id)) == ((0 as u32))) {
            if (!((qdf_mem_cmp(((peer_mac) as *const core::ffi::c_void), ((wlan_peer_get_macaddr(peer)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)) {
                wlan_objmgr_vdev_release_ref(vdev, dbg_id);
                wlan_vdev_obj_unlock(vdev);
                return peer;
            }
            wlan_objmgr_peer_release_ref(peer, dbg_id);
        }
        peer = peer_next;
    }
    wlan_objmgr_vdev_release_ref(vdev, dbg_id);
    wlan_vdev_obj_unlock(vdev);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
}

// source line 757
unsafe extern "C" fn wlan_obj_vdev_populate_logically_del_peerlist(mut obj_list: *mut qdf_list_s, mut vdev_obj: *mut wlan_objmgr_vdev_objmgr, mut dbg_id: u32) -> *mut qdf_list_s {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_next: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_list: *mut wlan_logically_del_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_logically_del_peer);
    let mut logical_del_peerlist: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut lock_released: bool = ((0 as i32)) != 0;
    logical_del_peerlist = ((__qdf_mem_malloc((24u64), ((b"wlan_obj_vdev_populate_logically_del_peerlist\0".as_ptr()) as *const u8), (((768 as i32)) as u32))) as *mut qdf_list_s);
    if (!(!(logical_del_peerlist).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    }
    qdf_list_create(logical_del_peerlist, (((*(vdev_obj)).max_peer_count) as u32));
    peer = wlan_vdev_peer_list_peek_head(obj_list);
    '__kf_loop_1: while !(peer).is_null() {
        wlan_peer_obj_lock(peer);
        peer_next = wlan_peer_get_next_peer_of_vdev(obj_list, peer);
        if (((((*(peer)).obj_state) == ((((6 as i32)) as u32)))) && ((qdf_atomic_read((((&raw mut ((*(peer)).peer_objmgr).ref_cnt)) as *mut atomic_t))) != 0)) {
            wlan_objmgr_peer_get_ref(peer, dbg_id);
            wlan_peer_obj_unlock(peer);
            lock_released = ((1 as i32)) != 0;
            peer_list = ((__qdf_mem_malloc((24u64), ((b"wlan_obj_vdev_populate_logically_del_peerlist\0".as_ptr()) as *const u8), (((784 as i32)) as u32))) as *mut wlan_logically_del_peer);
            if (!(!(peer_list).is_null())) {
                wlan_objmgr_peer_release_ref(peer, dbg_id);
                break '__kf_loop_1;
            }
            (*(peer_list)).peer = peer;
            qdf_list_insert_front(logical_del_peerlist, (((&raw mut (*(peer_list)).list)) as *mut list_head));
        }
        if (!(lock_released)) {
            wlan_peer_obj_unlock(peer);
        }
        peer = peer_next;
        lock_released = ((0 as i32)) != 0;
    }
    if qdf_list_empty(logical_del_peerlist) {
        __qdf_mem_free(((logical_del_peerlist) as *mut core::ffi::c_void));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    }
    return logical_del_peerlist;
}

// source line 812
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_vdev_get_log_del_peer_list(mut vdev: *mut wlan_objmgr_vdev, mut dbg_id: u32) -> *mut qdf_list_s {
    let mut peer_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut log_del_peer_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    if (((*(vdev)).obj_state) != ((((1 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid state vdev:%d state:%d\0".as_ptr()) as *const u8), ((b"wlan_objmgr_vdev_get_log_del_peer_list\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), (*(vdev)).obj_state);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    }
    wlan_vdev_obj_lock(vdev);
    if ((((((*(vdev)).vdev_objmgr).wlan_peer_count) as i32)) == ((0 as i32))) {
        wlan_vdev_obj_unlock(vdev);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    }
    wlan_objmgr_vdev_get_ref(vdev, dbg_id);
    peer_list = (((&raw mut ((*(vdev)).vdev_objmgr).wlan_peer_list)) as *mut qdf_list_s);
    if !(peer_list).is_null() {
        log_del_peer_list = wlan_obj_vdev_populate_logically_del_peerlist(peer_list, (((&raw mut (*(vdev)).vdev_objmgr)) as *mut wlan_objmgr_vdev_objmgr), dbg_id);
    }
    wlan_objmgr_vdev_release_ref(vdev, dbg_id);
    wlan_vdev_obj_unlock(vdev);
    return log_del_peer_list;
}

// source line 846
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_trigger_vdev_comp_priv_object_creation(mut vdev: *mut wlan_objmgr_vdev, mut id: u32) -> u32 {
    let mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>::None);
    let mut arg: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut obj_status: u32 = (0 as u32);
    if ((id) >= ((((54 as i32)) as u32))) {
        return (((38 as i32)) as u32);
    }
    wlan_vdev_obj_lock(vdev);
    if !((*((((&raw mut (*(vdev)).vdev_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize))).is_null() {
        wlan_vdev_obj_unlock(vdev);
        return (((16 as i32)) as u32);
    }
    wlan_vdev_obj_unlock(vdev);
    handler = (*((((&raw mut (*(g_umac_glb_obj)).vdev_create_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize));
    arg = (*((((&raw mut (*(g_umac_glb_obj)).vdev_create_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize));
    if (handler).is_some() {
        (*((((&raw mut (*(vdev)).obj_status)) as *mut u32)).wrapping_offset((id) as isize)) = ((handler).unwrap_unchecked())(vdev, arg);
    } else {
        return (((16 as i32)) as u32);
    }
    if (((*(vdev)).obj_state) == ((((1 as i32)) as u32))) {
        obj_status = wlan_objmgr_vdev_object_status(vdev);
        if ((obj_status) == ((((40 as i32)) as u32))) {
            (*(vdev)).obj_state = (((3 as i32)) as u32);
        }
    }
    return obj_status;
}

// source line 890
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_trigger_vdev_comp_priv_object_deletion(mut vdev: *mut wlan_objmgr_vdev, mut id: u32) -> u32 {
    let mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>::None);
    let mut arg: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut obj_status: u32 = (0 as u32);
    if ((id) >= ((((54 as i32)) as u32))) {
        return (((38 as i32)) as u32);
    }
    wlan_vdev_obj_lock(vdev);
    if (!(!((*((((&raw mut (*(vdev)).vdev_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize))).is_null())) {
        wlan_vdev_obj_unlock(vdev);
        return (((16 as i32)) as u32);
    }
    wlan_vdev_obj_unlock(vdev);
    handler = (*((((&raw mut (*(g_umac_glb_obj)).vdev_destroy_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize));
    arg = (*((((&raw mut (*(g_umac_glb_obj)).vdev_destroy_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize));
    if (handler).is_some() {
        (*((((&raw mut (*(vdev)).obj_status)) as *mut u32)).wrapping_offset((id) as isize)) = ((handler).unwrap_unchecked())(vdev, arg);
    } else {
        return (((16 as i32)) as u32);
    }
    if (((*(vdev)).obj_state) == ((((1 as i32)) as u32))) {
        obj_status = wlan_objmgr_vdev_object_status(vdev);
        if ((obj_status) == ((((40 as i32)) as u32))) {
            (*(vdev)).obj_state = (((5 as i32)) as u32);
        }
    }
    return obj_status;
}

// source line 930
unsafe extern "C" fn wlan_obj_vdev_peerlist_add_tail(mut obj_list: *mut qdf_list_s, mut obj: *mut wlan_objmgr_peer) {
    qdf_list_insert_back(obj_list, (((&raw mut (*(obj)).vdev_peer)) as *mut list_head));
}

// source line 936
unsafe extern "C" fn wlan_obj_vdev_peerlist_remove_peer(mut obj_list: *mut qdf_list_s, mut peer: *mut wlan_objmgr_peer) -> u32 {
    let mut vdev_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    if (!(!(peer).is_null())) {
        return (((16 as i32)) as u32);
    }
    vdev_node = (((&raw mut (*(peer)).vdev_peer)) as *mut list_head);
    if ((qdf_list_remove_node(obj_list, vdev_node)) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 952
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_vdev_peer_attach(mut vdev: *mut wlan_objmgr_vdev, mut peer: *mut wlan_objmgr_peer) -> u32 {
    let mut objmgr: *mut wlan_objmgr_vdev_objmgr = (((&raw mut (*(vdev)).vdev_objmgr)) as *mut wlan_objmgr_vdev_objmgr);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut opmode: u32 = 0 as u32;
    wlan_vdev_obj_lock(vdev);
    pdev = wlan_vdev_get_pdev(vdev);
    if ((((((*(peer)).peer_mlme).peer_type) != ((((8 as i32)) as u32)))) && (((((*(peer)).peer_mlme).peer_type) != ((((11 as i32)) as u32))))) {
        if (((((*(objmgr)).wlan_peer_count) as i32)) >= ((((*(objmgr)).max_peer_count) as i32))) {
            wlan_vdev_obj_unlock(vdev);
            return (((16 as i32)) as u32);
        }
    }
    wlan_vdev_obj_unlock(vdev);
    wlan_pdev_obj_lock(pdev);
    if ((((((*(peer)).peer_mlme).peer_type) == ((((8 as i32)) as u32)))) || (((((*(peer)).peer_mlme).peer_type) == ((((11 as i32)) as u32))))) {
        if ((((wlan_pdev_get_temp_peer_count(pdev)) as i32)) >= ((128 as i32))) {
            wlan_pdev_obj_unlock(pdev);
            return (((16 as i32)) as u32);
        }
    } else {
        if ((((wlan_pdev_get_peer_count(pdev)) as i32)) >= (((wlan_pdev_get_max_peer_count(pdev)) as i32))) {
            wlan_pdev_obj_unlock(pdev);
            return (((16 as i32)) as u32);
        }
    }
    if ((((((*(peer)).peer_mlme).peer_type) == ((((8 as i32)) as u32)))) || (((((*(peer)).peer_mlme).peer_type) == ((((11 as i32)) as u32))))) {
        wlan_pdev_incr_temp_peer_count(wlan_vdev_get_pdev(vdev));
    } else {
        wlan_pdev_incr_peer_count(wlan_vdev_get_pdev(vdev));
    }
    wlan_pdev_obj_unlock(pdev);
    wlan_vdev_obj_lock(vdev);
    wlan_obj_vdev_peerlist_add_tail((((&raw mut (*(objmgr)).wlan_peer_list)) as *mut qdf_list_s), peer);
    { let __lp = ((&raw mut (*(objmgr)).wlan_peer_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if ((qdf_mem_cmp(((wlan_peer_get_macaddr(peer)) as *const core::ffi::c_void), ((wlan_vdev_mlme_get_macaddr(vdev)) as *const core::ffi::c_void), (((6 as i32)) as u64))) == ((0 as i32))) {
        wlan_vdev_set_selfpeer(vdev, peer);
        opmode = wlan_vdev_mlme_get_opmode(vdev);
        if ((((((((opmode) == ((((1 as i32)) as u32)))) || (((opmode) == ((((3 as i32)) as u32)))))) || (((opmode) == ((((11 as i32)) as u32)))))) || (((opmode) == ((((17 as i32)) as u32))))) {
            wlan_vdev_set_bsspeer(vdev, peer);
        }
    }
    if ((((((wlan_vdev_mlme_get_opmode(vdev)) == ((0 as u32)))) || (((wlan_vdev_mlme_get_opmode(vdev)) == ((((2 as i32)) as u32)))))) && (((((wlan_peer_get_peer_type(peer)) == ((((2 as i32)) as u32)))) || (((wlan_peer_get_peer_type(peer)) == ((((3 as i32)) as u32))))))) {
        wlan_vdev_set_bsspeer(vdev, peer);
    }
    wlan_objmgr_vdev_get_ref(vdev, (0 as u32));
    wlan_vdev_obj_unlock(vdev);
    return (0 as u32);
}

// source line 1029
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_vdev_peer_detach(mut vdev: *mut wlan_objmgr_vdev, mut peer: *mut wlan_objmgr_peer) -> u32 {
    let mut objmgr: *mut wlan_objmgr_vdev_objmgr = (((&raw mut (*(vdev)).vdev_objmgr)) as *mut wlan_objmgr_vdev_objmgr);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    wlan_vdev_obj_lock(vdev);
    if (((((*(objmgr)).wlan_peer_count) as i32)) == ((0 as i32))) {
        wlan_vdev_obj_unlock(vdev);
        return (((16 as i32)) as u32);
    }
    if ((wlan_vdev_get_selfpeer(vdev)) == (peer)) {
        wlan_vdev_set_selfpeer(vdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer));
    }
    if ((wlan_vdev_get_bsspeer(vdev)) == (peer)) {
        wlan_vdev_set_bsspeer(vdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer));
    }
    if ((wlan_obj_vdev_peerlist_remove_peer((((&raw mut (*(objmgr)).wlan_peer_list)) as *mut qdf_list_s), peer)) == ((((16 as i32)) as u32))) {
        wlan_vdev_obj_unlock(vdev);
        return (((16 as i32)) as u32);
    }
    { let __lp = ((&raw mut (*(objmgr)).wlan_peer_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    pdev = wlan_vdev_get_pdev(vdev);
    wlan_vdev_obj_unlock(vdev);
    wlan_pdev_obj_lock(pdev);
    if ((((((*(peer)).peer_mlme).peer_type) == ((((8 as i32)) as u32)))) || (((((*(peer)).peer_mlme).peer_type) == ((((11 as i32)) as u32))))) {
        wlan_pdev_decr_temp_peer_count(pdev);
    } else {
        wlan_pdev_decr_peer_count(pdev);
    }
    wlan_pdev_obj_unlock(pdev);
    wlan_objmgr_vdev_release_ref(vdev, (0 as u32));
    return (0 as u32);
}

// source line 1089
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_vdev_try_get_bsspeer(mut vdev: *mut wlan_objmgr_vdev, mut id: u32) -> *mut wlan_objmgr_peer {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut status: u32 = (((13 as i32)) as u32);
    if (!(!(vdev).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    }
    wlan_vdev_obj_lock(vdev);
    peer = wlan_vdev_get_bsspeer(vdev);
    if !(peer).is_null() {
        status = wlan_objmgr_peer_try_get_ref(peer, id);
    }
    wlan_vdev_obj_unlock(vdev);
    if (((0 as u32)) == (status)) {
        return peer;
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
}

// source line 1111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_vdev_get_comp_private_obj(mut vdev: *mut wlan_objmgr_vdev, mut id: u32) -> *mut core::ffi::c_void {
    let mut comp_priv_obj: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if ((id) >= ((((54 as i32)) as u32))) {
        {
            {
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    if (!(!(vdev).is_null())) {
        {
            {
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    comp_priv_obj = (*((((&raw mut (*(vdev)).vdev_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize));
    return comp_priv_obj;
}

// source line 1184
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_vdev_get_ref(mut vdev: *mut wlan_objmgr_vdev, mut id: u32) {
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev obj is NULL for id:%d\0".as_ptr()) as *const u8), ((b"wlan_objmgr_vdev_get_ref\0".as_ptr()) as *const u8), id);
        {
            {
            }
        }
        return;
    }
    qdf_atomic_inc((((&raw mut ((*(vdev)).vdev_objmgr).ref_cnt)) as *mut atomic_t));
    qdf_atomic_inc((((((((&raw mut ((*(vdev)).vdev_objmgr).ref_id_dbg)) as *mut atomic_t)).wrapping_offset((id) as isize))) as *mut atomic_t));
}

// source line 1235
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_vdev_try_get_ref(mut vdev: *mut wlan_objmgr_vdev, mut id: u32) -> u32 {
    let mut vdev_id: u8 = 0 as u8;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev obj is NULL for id:%d\0".as_ptr()) as *const u8), ((b"wlan_objmgr_vdev_try_get_ref\0".as_ptr()) as *const u8), id);
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    wlan_vdev_obj_lock(vdev);
    vdev_id = wlan_vdev_get_id(vdev);
    if (((*(vdev)).obj_state) != ((((1 as i32)) as u32))) {
        wlan_vdev_obj_unlock(vdev);
        if (((({ let __lp = ((&raw mut ((*(vdev)).vdev_objmgr).print_cnt)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as i32)) <= ((0 as i32))) {
            __qdf_trace_noop((((87 as i32)) as u32), ((b"[Ref id: %d] vdev(%d) is not in Created state(%d)\0".as_ptr()) as *const u8), id, ((vdev_id) as i32), (*(vdev)).obj_state);
        }
        return (((1 as i32)) as u32);
    }
    wlan_objmgr_vdev_get_ref(vdev, id);
    wlan_vdev_obj_unlock(vdev);
    return (0 as u32);
}

// source line 1304
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_get_next_active_vdev_of_pdev(mut pdev: *mut wlan_objmgr_pdev, mut vdev_list: *mut qdf_list_s, mut vdev: *mut wlan_objmgr_vdev, mut dbg_id: u32) -> *mut wlan_objmgr_vdev {
    let mut vdev_next: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut node: *mut list_head = (((&raw mut (*(vdev)).vdev_node)) as *mut list_head);
    let mut prev_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    if (!(!(node).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    wlan_pdev_obj_lock(pdev);
    prev_node = node;
    '__kf_loop_1: while ((qdf_list_peek_next(vdev_list, prev_node, (((&raw mut (node))) as *mut *mut list_head))) == ((0 as u32))) {
        vdev_next = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_objmgr_vdev) };
        if ((wlan_objmgr_vdev_try_get_ref(vdev_next, dbg_id)) == ((0 as u32))) {
            wlan_pdev_obj_unlock(pdev);
            return vdev_next;
        }
        prev_node = node;
    }
    wlan_pdev_obj_unlock(pdev);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
}

// source line 1373
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_pdev_vdev_list_peek_active_head(mut pdev: *mut wlan_objmgr_pdev, mut vdev_list: *mut qdf_list_s, mut dbg_id: u32) -> *mut wlan_objmgr_vdev {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut prev_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    wlan_pdev_obj_lock(pdev);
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

// source line 1423
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_pdev_peek_active_first_vdev(mut pdev: *mut wlan_objmgr_pdev, mut dbg_id: u32) -> *mut wlan_objmgr_vdev {
    let mut objmgr: *mut wlan_objmgr_pdev_objmgr = (((&raw mut (*(pdev)).pdev_objmgr)) as *mut wlan_objmgr_pdev_objmgr);
    let mut vdev_list: *mut qdf_list_s = (((&raw mut (*(objmgr)).wlan_vdev_list)) as *mut qdf_list_s);
    return wlan_pdev_vdev_list_peek_active_head(pdev, vdev_list, dbg_id);
}

// source line 1477
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_vdev_release_ref(mut vdev: *mut wlan_objmgr_vdev, mut id: u32) {
    let mut vdev_id: u8 = 0 as u8;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev obj is NULL for id:%d\0".as_ptr()) as *const u8), ((b"wlan_objmgr_vdev_release_ref\0".as_ptr()) as *const u8), id);
        {
            {
            }
        }
        return;
    }
    vdev_id = wlan_vdev_get_id(vdev);
    if (!((qdf_atomic_read((((((((&raw mut ((*(vdev)).vdev_objmgr).ref_id_dbg)) as *mut atomic_t)).wrapping_offset((id) as isize))) as *mut atomic_t))) != 0)) {
        qdf_trace_msg((((87 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: vdev (id:%d)ref cnt was not taken by %d\0".as_ptr()) as *const u8), ((b"wlan_objmgr_vdev_release_ref\0".as_ptr()) as *const u8), ((vdev_id) as i32), id);
        wlan_objmgr_print_ref_ids((((&raw mut ((*(vdev)).vdev_objmgr).ref_id_dbg)) as *mut atomic_t), (((1 as i32)) as u32));
        return;
    }
    if (!((qdf_atomic_read((((&raw mut ((*(vdev)).vdev_objmgr).ref_cnt)) as *mut atomic_t))) != 0)) {
        qdf_trace_msg((((87 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: vdev ref cnt is 0\0".as_ptr()) as *const u8), ((b"wlan_objmgr_vdev_release_ref\0".as_ptr()) as *const u8));
        return;
    }
    qdf_atomic_dec((((((((&raw mut ((*(vdev)).vdev_objmgr).ref_id_dbg)) as *mut atomic_t)).wrapping_offset((id) as isize))) as *mut atomic_t));
    if (qdf_atomic_dec_and_test((((&raw mut ((*(vdev)).vdev_objmgr).ref_cnt)) as *mut atomic_t))) != 0 {
        wlan_objmgr_vdev_obj_destroy(vdev);
    }
}

// source line 1534
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_vdev_peer_freed_notify(mut vdev: *mut wlan_objmgr_vdev) {
    let mut stat_handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev)> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_vdev)>::None);
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((54 as i32)))) { break '__kf_loop_1; }
            stat_handler = (*((((&raw mut (*(g_umac_glb_obj)).vdev_peer_free_notify_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev)>)).wrapping_offset((i) as isize));
            if (stat_handler).is_some() {
                ((stat_handler).unwrap_unchecked())(vdev);
            }
        }
    }
}

// source line 1547
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_get_bss_peer_mac_for_pmksa(mut vdev: *mut wlan_objmgr_vdev, mut bss_peer_mac: *mut qdf_mac_addr) -> u32 {
    if wlan_vdev_mlme_is_mlo_vdev(vdev) {
        return wlan_vdev_get_bss_peer_mld_mac(vdev, bss_peer_mac);
    }
    return wlan_vdev_get_bss_peer_mac(vdev, bss_peer_mac);
}

// source line 1556
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_get_bss_peer_mac(mut vdev: *mut wlan_objmgr_vdev, mut bss_peer_mac: *mut qdf_mac_addr) -> u32 {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"wlan_vdev_get_bss_peer_mac\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((67 as i32)) as u32));
    if (!(!(peer).is_null())) {
        __qdf_trace_noop((((87 as i32)) as u32), ((b"not able to find bss peer for vdev %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return (((4 as i32)) as u32);
    }
    wlan_peer_obj_lock(peer);
    qdf_mem_copy((((((&raw mut (*(bss_peer_mac)).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((wlan_peer_get_macaddr(peer)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    wlan_peer_obj_unlock(peer);
    wlan_objmgr_peer_release_ref(peer, (((67 as i32)) as u32));
    return (0 as u32);
}

// source line 1585
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_get_bss_peer_mld_mac(mut vdev: *mut wlan_objmgr_vdev, mut mld_mac: *mut qdf_mac_addr) -> u32 {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"wlan_vdev_get_bss_peer_mld_mac\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((67 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: not able to find bss peer for vdev %d\0".as_ptr()) as *const u8), ((b"wlan_vdev_get_bss_peer_mld_mac\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return (((4 as i32)) as u32);
    }
    wlan_peer_obj_lock(peer);
    qdf_mem_copy((((((&raw mut (*(mld_mac)).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((wlan_peer_mlme_get_mldaddr(peer)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    wlan_peer_obj_unlock(peer);
    wlan_objmgr_peer_release_ref(peer, (((67 as i32)) as u32));
    return (0 as u32);
}

// source line 1611
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_is_tdls_vdev(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut is_tdls_vdev: bool = false;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_vdev_mlme_is_tdls_vdev\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    wlan_acquire_vdev_mlo_lock(vdev);
    is_tdls_vdev = (wlan_vdev_mlme_feat_ext2_cap_get(vdev, (((16 as i32)) as u32))) != 0;
    wlan_release_vdev_mlo_lock(vdev);
    return is_tdls_vdev;
}

// source line 1633
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_is_mlo_vdev(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut is_mlo_vdev: bool = false;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_vdev_mlme_is_mlo_vdev\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    wlan_acquire_vdev_mlo_lock(vdev);
    is_mlo_vdev = (wlan_vdev_mlme_feat_ext2_cap_get(vdev, (((1 as i32)) as u32))) != 0;
    wlan_release_vdev_mlo_lock(vdev);
    return is_mlo_vdev;
}

// source line 1664
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_set_epcs_flag(mut vdev: *mut wlan_objmgr_vdev, mut flag: bool) {
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_vdev_mlme_set_epcs_flag\0".as_ptr()) as *const u8));
        return;
    }
    ((*(vdev)).vdev_mlme).epcs_enable = flag;
}

// source line 1674
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_get_epcs_flag(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_vdev_mlme_get_epcs_flag\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((*(vdev)).vdev_mlme).epcs_enable;
}

// source line 1684
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_set_user_dis_eht_flag(mut vdev: *mut wlan_objmgr_vdev, mut flag: bool) {
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_vdev_mlme_set_user_dis_eht_flag\0".as_ptr()) as *const u8));
        return;
    }
    ((*(vdev)).vdev_mlme).user_disable_eht = flag;
}

// source line 1695
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_get_user_dis_eht_flag(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_vdev_mlme_get_user_dis_eht_flag\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((*(vdev)).vdev_mlme).user_disable_eht;
}

// source line 1705
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_set_mlo_vdev(mut vdev: *mut wlan_objmgr_vdev) {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_vdev_mlme_set_mlo_vdev\0".as_ptr()) as *const u8));
        return;
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_vdev_mlme_set_mlo_vdev\0".as_ptr()) as *const u8));
        return;
    }
    wlan_acquire_vdev_mlo_lock(vdev);
    if (wlan_vdev_mlme_feat_ext2_cap_get(vdev, (((1 as i32)) as u32))) != 0 {
        wlan_release_vdev_mlo_lock(vdev);
        return;
    }
    wlan_vdev_mlme_feat_ext2_cap_set(vdev, (((1 as i32)) as u32));
    wlan_pdev_inc_mlo_vdev_count(pdev);
    wlan_release_vdev_mlo_lock(vdev);
    __qdf_trace_noop((((87 as i32)) as u32), ((b"Set MLO flag: vdev_id: %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
}

// source line 1734
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_clear_mlo_vdev(mut vdev: *mut wlan_objmgr_vdev) {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut mlo_vdev_cap: u32 = 0 as u32;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_vdev_mlme_clear_mlo_vdev\0".as_ptr()) as *const u8));
        return;
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_vdev_mlme_clear_mlo_vdev\0".as_ptr()) as *const u8));
        return;
    }
    wlan_acquire_vdev_mlo_lock(vdev);
    if (!((wlan_vdev_mlme_feat_ext2_cap_get(vdev, (((1 as i32)) as u32))) != 0)) {
        wlan_release_vdev_mlo_lock(vdev);
        return;
    }
    mlo_vdev_cap = (((3 as i32)) as u32);
    wlan_vdev_mlme_feat_ext2_cap_clear(vdev, mlo_vdev_cap);
    wlan_pdev_dec_mlo_vdev_count(pdev);
    wlan_release_vdev_mlo_lock(vdev);
    __qdf_trace_noop((((87 as i32)) as u32), ((b"Clear MLO flag: vdev_id: %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
}

// source line 1766
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_set_mlo_link_vdev(mut vdev: *mut wlan_objmgr_vdev) {
    let mut mlo_vdev_cap: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_vdev_mlme_set_mlo_link_vdev\0".as_ptr()) as *const u8));
        return;
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_vdev_mlme_set_mlo_link_vdev\0".as_ptr()) as *const u8));
        return;
    }
    wlan_acquire_vdev_mlo_lock(vdev);
    if (wlan_vdev_mlme_feat_ext2_cap_get(vdev, (((2 as i32)) as u32))) != 0 {
        wlan_release_vdev_mlo_lock(vdev);
        return;
    } else {
        if (!((wlan_vdev_mlme_feat_ext2_cap_get(vdev, (((1 as i32)) as u32))) != 0)) {
            wlan_pdev_inc_mlo_vdev_count(pdev);
        }
    }
    mlo_vdev_cap = (((3 as i32)) as u32);
    wlan_vdev_mlme_feat_ext2_cap_set(vdev, mlo_vdev_cap);
    wlan_release_vdev_mlo_lock(vdev);
    __qdf_trace_noop((((87 as i32)) as u32), ((b"Set MLO link flag: vdev_id: %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
}

// source line 1799
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_clear_mlo_link_vdev(mut vdev: *mut wlan_objmgr_vdev) {
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_vdev_mlme_clear_mlo_link_vdev\0".as_ptr()) as *const u8));
        return;
    }
    wlan_acquire_vdev_mlo_lock(vdev);
    if (!((wlan_vdev_mlme_feat_ext2_cap_get(vdev, (((2 as i32)) as u32))) != 0)) {
        wlan_release_vdev_mlo_lock(vdev);
        return;
    }
    wlan_vdev_mlme_feat_ext2_cap_clear(vdev, (((2 as i32)) as u32));
    wlan_release_vdev_mlo_lock(vdev);
    __qdf_trace_noop((((87 as i32)) as u32), ((b"Clear MLO link flag: vdev_id: %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
}

// source line 1821
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_get_peer_sta_count(mut vdev: *mut wlan_objmgr_vdev) -> u8 {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_count: u8 = (0 as u8);
    wlan_vdev_obj_lock(vdev);
    {
        peer = { {
}
((((((((*((((&raw mut (*((((&raw mut ((*(vdev)).vdev_objmgr).wlan_peer_list)) as *mut qdf_list_s))).anchor)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_objmgr_peer) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut wlan_objmgr_peer = { {
}
(((((((((*(peer)).vdev_peer).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_objmgr_peer) }; peer = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(peer)).vdev_peer)) as *mut list_head)) as *const list_head), (((((&raw mut (*((((&raw mut ((*(vdev)).vdev_objmgr).wlan_peer_list)) as *mut qdf_list_s))).anchor)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            wlan_objmgr_peer_get_ref(peer, (0 as u32));
            if ((wlan_peer_get_peer_type(peer)) == ((((4 as i32)) as u32))) {
                { let __old = peer_count; let __nv = (__old).wrapping_add(1); peer_count = __nv; __old };
            }
            wlan_objmgr_peer_release_ref(peer, (0 as u32));
        }
    }
    wlan_vdev_obj_unlock(vdev);
    return peer_count;
}

