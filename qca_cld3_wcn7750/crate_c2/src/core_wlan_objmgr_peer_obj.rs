// ===========================================================================
// LAYER 1: Module Core Logic — wlan_objmgr_peer_obj
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/src/wlan_objmgr_peer_obj.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_peer_obj_delete: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_peer_obj_delete ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_peer_component_obj_attach: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_peer_component_obj_attach ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_peer_component_obj_detach: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_peer_component_obj_detach ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_peer_get_comp_private_obj: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_peer_get_comp_private_obj ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_peer_get_ref: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_peer_get_ref ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_peer_try_get_ref: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_peer_try_get_ref ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_peer_release_ref: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_peer_release_ref ; .previous");

// source line 40
unsafe extern "C" fn wlan_objmgr_peer_object_status(mut peer: *mut wlan_objmgr_peer) -> u32 {
    let mut id: u8 = 0 as u8;
    let mut status: u32 = (0 as u32);
    wlan_peer_obj_lock(peer);
    {
        id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
            if !(((((id) as i32)) < ((54 as i32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(peer)).obj_status)) as *mut u32)).wrapping_offset((id) as isize))) == ((((39 as i32)) as u32))) {
                continue '__kf_loop_1;
            } else {
                if (((*((((&raw mut (*(peer)).obj_status)) as *mut u32)).wrapping_offset((id) as isize))) == ((((40 as i32)) as u32))) {
                    if (!(!((*((((&raw mut (*(peer)).peer_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize))).is_null())) {
                        status = (((40 as i32)) as u32);
                        break '__kf_loop_1;
                    }
                } else {
                    if (((((*((((&raw mut (*(peer)).obj_status)) as *mut u32)).wrapping_offset((id) as isize))) == ((((2 as i32)) as u32)))) || ((((*((((&raw mut (*(peer)).obj_status)) as *mut u32)).wrapping_offset((id) as isize))) == ((((16 as i32)) as u32))))) {
                        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer comp object(id:%d) alloc fail\0".as_ptr()) as *const u8), ((b"wlan_objmgr_peer_object_status\0".as_ptr()) as *const u8), ((id) as i32));
                        status = (((16 as i32)) as u32);
                        break '__kf_loop_1;
                    }
                }
            }
        }
    }
    wlan_peer_obj_unlock(peer);
    return status;
}

// source line 72
unsafe extern "C" fn wlan_objmgr_peer_obj_free(mut peer: *mut wlan_objmgr_peer) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut macaddr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut vdev_id: u8 = 0 as u8;
    let mut peer_free_notify: bool = ((1 as i32)) != 0;
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PEER is NULL\0".as_ptr()) as *const u8), ((b"wlan_objmgr_peer_obj_free\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    macaddr = wlan_peer_get_macaddr(peer);
    vdev = wlan_peer_get_vdev(peer);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is NULL for peer(%pM)\0".as_ptr()) as *const u8), ((b"wlan_objmgr_peer_obj_free\0".as_ptr()) as *const u8), macaddr);
        return (((16 as i32)) as u32);
    }
    if ((qdf_mem_cmp(((wlan_peer_get_macaddr(peer)) as *const core::ffi::c_void), ((wlan_vdev_mlme_get_macaddr(vdev)) as *const core::ffi::c_void), (((6 as i32)) as u64))) == ((0 as i32))) {
        peer_free_notify = ((0 as i32)) != 0;
    }
    vdev_id = wlan_vdev_get_id(vdev);
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL for peer(%pM)\0".as_ptr()) as *const u8), ((b"wlan_objmgr_peer_obj_free\0".as_ptr()) as *const u8), macaddr);
        return (((16 as i32)) as u32);
    }
    if ((((((wlan_peer_get_peer_type(peer)) == ((((4 as i32)) as u32)))) || (((wlan_peer_get_peer_type(peer)) == ((((8 as i32)) as u32)))))) || (((wlan_peer_get_peer_type(peer)) == ((((5 as i32)) as u32))))) {
        wlan_objmgr_peer_release_ref(wlan_vdev_get_bsspeer(vdev), (0 as u32));
    }
    wlan_objmgr_vdev_get_ref(vdev, (0 as u32));
    if ((wlan_objmgr_vdev_peer_detach(vdev, peer)) == ((((16 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer(%pM) VDEV detach fail, vdev id: %d\0".as_ptr()) as *const u8), ((b"wlan_objmgr_peer_obj_free\0".as_ptr()) as *const u8), macaddr, ((vdev_id) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (0 as u32));
        return (((16 as i32)) as u32);
    }
    if ((wlan_objmgr_psoc_peer_detach(psoc, peer)) == ((((16 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer(%pM) PSOC detach failure\0".as_ptr()) as *const u8), ((b"wlan_objmgr_peer_obj_free\0".as_ptr()) as *const u8), macaddr);
        wlan_objmgr_vdev_release_ref(vdev, (0 as u32));
        return (((16 as i32)) as u32);
    }
    wlan_objmgr_peer_trace_del_ref_list(peer);
    wlan_objmgr_peer_trace_deinit_lock(peer);
    qdf_spinlock_destroy((((&raw mut (*(peer)).peer_lock)) as *mut qdf_spinlock));
    __qdf_mem_free(((peer) as *mut core::ffi::c_void));
    peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    if peer_free_notify {
        wlan_objmgr_vdev_peer_freed_notify(vdev);
    }
    wlan_objmgr_vdev_release_ref(vdev, (0 as u32));
    return (0 as u32);
}

// source line 163
#[inline(always)]
unsafe extern "C" fn wlan_objmgr_peer_init_ref_id_debug(mut peer: *mut wlan_objmgr_peer) {
}

// source line 167
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_peer_set_phymode(mut peer: *mut wlan_objmgr_peer, mut phymode: u32) {
    let mut notify_handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void)> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void)>::None);
    let mut id: u8 = 0 as u8;
    let mut arg: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    ((*(peer)).peer_mlme).phymode = phymode;
    {
        id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
            if !(((((id) as i32)) < ((54 as i32)))) { break '__kf_loop_1; }
            notify_handler = (*((((&raw mut (*(g_umac_glb_obj)).peer_phymode_change_notify_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void)>)).wrapping_offset((id) as isize));
            arg = (*((((&raw mut (*(g_umac_glb_obj)).peer_phymode_change_notify_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize));
            if (notify_handler).is_some() {
                ((notify_handler).unwrap_unchecked())(peer, arg);
            }
        }
    }
}

// source line 184
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_peer_obj_create(mut vdev: *mut wlan_objmgr_vdev, mut r#type: u32, mut macaddr: *mut u8) -> *mut wlan_objmgr_peer {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32>::None);
    let mut stat_handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void, u32)> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void, u32)>::None);
    let mut arg: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut obj_status: u32 = 0 as u32;
    let mut id: u8 = 0 as u8;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is NULL for peer (%pM)\0".as_ptr()) as *const u8), ((b"wlan_objmgr_peer_obj_create\0".as_ptr()) as *const u8), macaddr);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL for peer (%pM)\0".as_ptr()) as *const u8), ((b"wlan_objmgr_peer_obj_create\0".as_ptr()) as *const u8), macaddr);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    }
    peer = ((__qdf_mem_malloc((808u64), ((b"wlan_objmgr_peer_obj_create\0".as_ptr()) as *const u8), (((212 as i32)) as u32))) as *mut wlan_objmgr_peer);
    if (!(!(peer).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    }
    (*(peer)).obj_state = (0 as u32);
    qdf_atomic_init((((&raw mut ((*(peer)).peer_objmgr).ref_cnt)) as *mut atomic_t));
    wlan_objmgr_peer_init_ref_id_debug(peer);
    wlan_objmgr_peer_trace_init_lock(peer);
    wlan_objmgr_peer_get_ref(peer, (0 as u32));
    wlan_peer_set_vdev(peer, vdev);
    wlan_peer_set_peer_type(peer, r#type);
    wlan_peer_set_macaddr(peer, macaddr);
    wlan_peer_mlme_set_state(peer, (((1 as i32)) as u32));
    wlan_peer_mlme_reset_seq_num(peer);
    ((*(peer)).peer_objmgr).print_cnt = (0 as u8);
    qdf_spinlock_create((((&raw mut (*(peer)).peer_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_peer_obj_create\0".as_ptr()) as *const u8), (232 as i32));
    if ((wlan_objmgr_psoc_peer_attach(psoc, peer)) != ((0 as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Peer(%pM) PSOC attach failure\0".as_ptr()) as *const u8), ((b"wlan_objmgr_peer_obj_create\0".as_ptr()) as *const u8), macaddr);
        qdf_spinlock_destroy((((&raw mut (*(peer)).peer_lock)) as *mut qdf_spinlock));
        wlan_objmgr_peer_trace_del_ref_list(peer);
        wlan_objmgr_peer_trace_deinit_lock(peer);
        __qdf_mem_free(((peer) as *mut core::ffi::c_void));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    }
    if ((wlan_objmgr_vdev_peer_attach(vdev, peer)) != ((0 as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Peer(%pM) VDEV attach failure\0".as_ptr()) as *const u8), ((b"wlan_objmgr_peer_obj_create\0".as_ptr()) as *const u8), macaddr);
        wlan_objmgr_psoc_peer_detach(psoc, peer);
        qdf_spinlock_destroy((((&raw mut (*(peer)).peer_lock)) as *mut qdf_spinlock));
        wlan_objmgr_peer_trace_del_ref_list(peer);
        wlan_objmgr_peer_trace_deinit_lock(peer);
        __qdf_mem_free(((peer) as *mut core::ffi::c_void));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    }
    wlan_peer_set_pdev_id(peer, wlan_objmgr_pdev_get_pdev_id(wlan_vdev_get_pdev(vdev)));
    if ((((((r#type) == ((((4 as i32)) as u32)))) || (((r#type) == ((((8 as i32)) as u32)))))) || (((r#type) == ((((5 as i32)) as u32))))) {
        wlan_objmgr_peer_get_ref(wlan_vdev_get_bsspeer(vdev), (0 as u32));
    }
    {
        id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
            if !(((((id) as i32)) < ((54 as i32)))) { break '__kf_loop_1; }
            handler = (*((((&raw mut (*(g_umac_glb_obj)).peer_create_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize));
            arg = (*((((&raw mut (*(g_umac_glb_obj)).peer_create_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize));
            if (handler).is_some() {
                (*((((&raw mut (*(peer)).obj_status)) as *mut u32)).wrapping_offset((id) as isize)) = ((handler).unwrap_unchecked())(peer, arg);
            } else {
                (*((((&raw mut (*(peer)).obj_status)) as *mut u32)).wrapping_offset((id) as isize)) = (((39 as i32)) as u32);
            }
        }
    }
    obj_status = wlan_objmgr_peer_object_status(peer);
    if ((obj_status) == ((0 as u32))) {
        (*(peer)).obj_state = (((1 as i32)) as u32);
        {
            id = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
                if !(((((id) as i32)) < ((54 as i32)))) { break '__kf_loop_2; }
                stat_handler = (*((((&raw mut (*(g_umac_glb_obj)).peer_status_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void, u32)>)).wrapping_offset((id) as isize));
                arg = (*((((&raw mut (*(g_umac_glb_obj)).peer_status_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize));
                if (stat_handler).is_some() {
                    ((stat_handler).unwrap_unchecked())(peer, arg, (0 as u32));
                }
            }
        }
    } else {
        if ((obj_status) == ((((40 as i32)) as u32))) {
            (*(peer)).obj_state = (((3 as i32)) as u32);
        } else {
            if ((obj_status) == ((((16 as i32)) as u32))) {
                qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer(%pM) comp object alloc fail\0".as_ptr()) as *const u8), ((b"wlan_objmgr_peer_obj_create\0".as_ptr()) as *const u8), macaddr);
                wlan_objmgr_peer_obj_delete(peer);
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
            }
        }
    }
    __qdf_trace_noop((((87 as i32)) as u32), ((b"Created peer %pM type %d\0".as_ptr()) as *const u8), macaddr, r#type);
    wlan_minidump_log(((peer) as *mut core::ffi::c_void), (808u64), ((psoc) as *mut core::ffi::c_void), (((60 as i32)) as u32), ((b"wlan_objmgr_peer\0".as_ptr()) as *const u8));
    return peer;
}

// source line 310
unsafe extern "C" fn __wlan_objmgr_peer_obj_destroy(mut peer: *mut wlan_objmgr_peer) -> u32 {
    let mut id: u8 = 0 as u8;
    let mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32>::None);
    let mut obj_status: u32 = 0 as u32;
    let mut arg: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut macaddr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PEER is NULL\0".as_ptr()) as *const u8), ((b"__wlan_objmgr_peer_obj_destroy\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wlan_objmgr_notify_destroy(((peer) as *mut core::ffi::c_void), (((3 as i32)) as u32));
    macaddr = wlan_peer_get_macaddr(peer);
    __qdf_trace_noop((((87 as i32)) as u32), ((b"Physically deleting peer %pM\0".as_ptr()) as *const u8), macaddr);
    if (((*(peer)).obj_state) != ((((6 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PEER object del is not invoked obj_state:%d peer %pM\0".as_ptr()) as *const u8), ((b"__wlan_objmgr_peer_obj_destroy\0".as_ptr()) as *const u8), (*(peer)).obj_state, macaddr);
    }
    {
        id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
            if !(((((id) as i32)) < ((54 as i32)))) { break '__kf_loop_1; }
            handler = (*((((&raw mut (*(g_umac_glb_obj)).peer_destroy_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize));
            arg = (*((((&raw mut (*(g_umac_glb_obj)).peer_destroy_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize));
            if (((handler).is_some()) && ((((((*((((&raw mut (*(peer)).obj_status)) as *mut u32)).wrapping_offset((id) as isize))) == ((0 as u32)))) || ((((*((((&raw mut (*(peer)).obj_status)) as *mut u32)).wrapping_offset((id) as isize))) == ((((40 as i32)) as u32))))))) {
                (*((((&raw mut (*(peer)).obj_status)) as *mut u32)).wrapping_offset((id) as isize)) = ((handler).unwrap_unchecked())(peer, arg);
            } else {
                (*((((&raw mut (*(peer)).obj_status)) as *mut u32)).wrapping_offset((id) as isize)) = (((39 as i32)) as u32);
            }
        }
    }
    obj_status = wlan_objmgr_peer_object_status(peer);
    if ((obj_status) == ((((16 as i32)) as u32))) {
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    if ((obj_status) == ((((40 as i32)) as u32))) {
        (*(peer)).obj_state = (((4 as i32)) as u32);
        return (((40 as i32)) as u32);
    }
    return wlan_objmgr_peer_obj_free(peer);
}

// source line 379
unsafe extern "C" fn wlan_objmgr_peer_obj_free_work(mut data: *mut core::ffi::c_void) {
    let mut pdev: *mut wlan_objmgr_pdev = ((data) as *mut wlan_objmgr_pdev);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut macaddr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_objmgr_peer_obj_free_work\0".as_ptr()) as *const u8));
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(pdev)).peer_free_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_peer_obj_free_work\0".as_ptr()) as *const u8));
    '__kf_loop_1: while (!(qdf_list_empty((((&raw mut (*(pdev)).peer_free_list)) as *mut qdf_list_s)))) {
        qdf_list_remove_front((((&raw mut (*(pdev)).peer_free_list)) as *mut qdf_list_s), (((&raw mut (node))) as *mut *mut list_head));
        qdf_spin_unlock_bh((((&raw mut (*(pdev)).peer_free_lock)) as *mut qdf_spinlock));
        peer = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_objmgr_peer) };
        macaddr = wlan_peer_get_macaddr(peer);
        __qdf_trace_noop((((87 as i32)) as u32), ((b"active_work_cnt %u list size %u peer 0x%pK(%pM)\0".as_ptr()) as *const u8), (*(pdev)).active_work_cnt, qdf_list_size((((&raw mut (*(pdev)).peer_free_list)) as *mut qdf_list_s)), peer, macaddr);
        __wlan_objmgr_peer_obj_destroy(peer);
        qdf_spin_lock_bh((((&raw mut (*(pdev)).peer_free_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_peer_obj_free_work\0".as_ptr()) as *const u8));
    }
    { let __lp = ((&raw mut (*(pdev)).active_work_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    qdf_spin_unlock_bh((((&raw mut (*(pdev)).peer_free_lock)) as *mut qdf_spinlock));
}

// source line 427
unsafe extern "C" fn wlan_peer_obj_free_enqueue(mut peer: *mut wlan_objmgr_peer) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut macaddr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is NULL\0".as_ptr()) as *const u8), ((b"wlan_peer_obj_free_enqueue\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    macaddr = wlan_peer_get_macaddr(peer);
    vdev = wlan_peer_get_vdev(peer);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is NULL for peer(%pM)\0".as_ptr()) as *const u8), ((b"wlan_peer_obj_free_enqueue\0".as_ptr()) as *const u8), macaddr);
        return (((16 as i32)) as u32);
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV is NULL for peer(%pM)\0".as_ptr()) as *const u8), ((b"wlan_peer_obj_free_enqueue\0".as_ptr()) as *const u8), macaddr);
        return (((16 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(pdev)).peer_free_lock)) as *mut qdf_spinlock), ((b"wlan_peer_obj_free_enqueue\0".as_ptr()) as *const u8));
    qdf_list_insert_back((((&raw mut (*(pdev)).peer_free_list)) as *mut qdf_list_s), (((&raw mut (*(peer)).free_node)) as *mut list_head));
    { let __lp = ((&raw mut (*(pdev)).active_work_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    qdf_spin_unlock_bh((((&raw mut (*(pdev)).peer_free_lock)) as *mut qdf_spinlock));
    __qdf_trace_noop((((87 as i32)) as u32), ((b"active_work_cnt %u list size %u peer 0x%pK(%pM)\0".as_ptr()) as *const u8), (*(pdev)).active_work_cnt, qdf_list_size((((&raw mut (*(pdev)).peer_free_list)) as *mut qdf_list_s)), peer, macaddr);
    qdf_sched_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(pdev)).peer_obj_free_work)) as *mut __qdf_work_t));
    return (0 as u32);
}

// source line 472
unsafe extern "C" fn wlan_objmgr_peer_obj_destroy(mut peer: *mut wlan_objmgr_peer) -> u32 {
    let mut status: u32 = 0 as u32;
    if qdf_in_atomic() {
        status = wlan_peer_obj_free_enqueue(peer);
        if ((status) == ((0 as u32))) {
            return status;
        }
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: enqueue failure, call free obj directly\0".as_ptr()) as *const u8), ((b"wlan_objmgr_peer_obj_destroy\0".as_ptr()) as *const u8));
    }
    status = __wlan_objmgr_peer_obj_destroy(peer);
    return status;
}

// source line 498
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_delayed_peer_obj_free_init(mut data: *mut core::ffi::c_void) -> u32 {
    let mut pdev: *mut wlan_objmgr_pdev = ((data) as *mut wlan_objmgr_pdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_delayed_peer_obj_free_init\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_spinlock_create((((&raw mut (*(pdev)).peer_free_lock)) as *mut qdf_spinlock), ((b"wlan_delayed_peer_obj_free_init\0".as_ptr()) as *const u8), (507 as i32));
    qdf_create_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(pdev)).peer_obj_free_work)) as *mut __qdf_work_t), Some(wlan_objmgr_peer_obj_free_work), ((pdev) as *mut core::ffi::c_void));
    (*(pdev)).active_work_cnt = (0 as u32);
    qdf_list_create((((&raw mut (*(pdev)).peer_free_list)) as *mut qdf_list_s), (((64 as i32)) as u32));
    __qdf_trace_noop((((87 as i32)) as u32), ((b"Delayed peer obj free init successfully\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 530
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_delayed_peer_obj_free_deinit(mut data: *mut core::ffi::c_void) -> u32 {
    let mut pdev: *mut wlan_objmgr_pdev = ((data) as *mut wlan_objmgr_pdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_delayed_peer_obj_free_deinit\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_destroy_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(pdev)).peer_obj_free_work)) as *mut __qdf_work_t));
    qdf_spinlock_destroy((((&raw mut (*(pdev)).peer_free_lock)) as *mut qdf_spinlock));
    __qdf_trace_noop((((87 as i32)) as u32), ((b"Deinit successfully, active_work_cnt=%u\0".as_ptr()) as *const u8), (*(pdev)).active_work_cnt);
    return (0 as u32);
}

// source line 555
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_peer_obj_delete(mut peer: *mut wlan_objmgr_peer) -> u32 {
    let mut print_idx: u8 = 0 as u8;
    let mut macaddr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PEER is NULL\0".as_ptr()) as *const u8), ((b"wlan_objmgr_peer_obj_delete\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wlan_peer_obj_lock(peer);
    macaddr = wlan_peer_get_macaddr(peer);
    wlan_peer_obj_unlock(peer);
    __qdf_trace_noop((((87 as i32)) as u32), ((b"Logically deleting peer %pM\0".as_ptr()) as *const u8), macaddr);
    psoc = wlan_peer_get_psoc(peer);
    wlan_minidump_remove(((peer) as *mut core::ffi::c_void), (808u64), ((psoc) as *mut core::ffi::c_void), (((60 as i32)) as u32), ((b"wlan_objmgr_peer\0".as_ptr()) as *const u8));
    print_idx = ((qdf_get_pidx()) as u8);
    wlan_objmgr_print_peer_ref_ids(peer, (((8 as i32)) as u32));
    wlan_peer_obj_lock(peer);
    (*(peer)).obj_state = (((6 as i32)) as u32);
    wlan_peer_obj_unlock(peer);
    wlan_objmgr_notify_log_delete(((peer) as *mut core::ffi::c_void), (((3 as i32)) as u32));
    wlan_objmgr_peer_release_ref(peer, (0 as u32));
    return (0 as u32);
}

// source line 594
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_peer_component_obj_attach(mut peer: *mut wlan_objmgr_peer, mut id: u32, mut comp_priv_obj: *mut core::ffi::c_void, mut status: u32) -> u32 {
    let mut s_hler: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void, u32)> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void, u32)>::None);
    let mut arg: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut i: u8 = 0 as u8;
    let mut obj_status: u32 = 0 as u32;
    if ((id) >= ((((54 as i32)) as u32))) {
        return (((38 as i32)) as u32);
    }
    wlan_peer_obj_lock(peer);
    if !((*((((&raw mut (*(peer)).peer_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize))).is_null() {
        wlan_peer_obj_unlock(peer);
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(peer)).peer_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = comp_priv_obj;
    (*((((&raw mut (*(peer)).obj_status)) as *mut u32)).wrapping_offset((id) as isize)) = status;
    wlan_peer_obj_unlock(peer);
    if (((*(peer)).obj_state) != ((((3 as i32)) as u32))) {
        return (0 as u32);
    }
    obj_status = wlan_objmgr_peer_object_status(peer);
    if ((obj_status) == ((0 as u32))) {
        (*(peer)).obj_state = (((1 as i32)) as u32);
    } else {
        if ((obj_status) == ((((16 as i32)) as u32))) {
            (*(peer)).obj_state = (((7 as i32)) as u32);
        }
    }
    if ((((obj_status) == ((0 as u32)))) || (((obj_status) == ((((16 as i32)) as u32))))) {
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((54 as i32)))) { break '__kf_loop_1; }
                s_hler = (*((((&raw mut (*(g_umac_glb_obj)).peer_status_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void, u32)>)).wrapping_offset((i) as isize));
                arg = (*((((&raw mut (*(g_umac_glb_obj)).peer_status_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize));
                if (s_hler).is_some() {
                    ((s_hler).unwrap_unchecked())(peer, arg, obj_status);
                }
            }
        }
    }
    return (0 as u32);
}

// source line 652
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_peer_component_obj_detach(mut peer: *mut wlan_objmgr_peer, mut id: u32, mut comp_priv_obj: *mut core::ffi::c_void) -> u32 {
    let mut obj_status: u32 = 0 as u32;
    if ((id) >= ((((54 as i32)) as u32))) {
        return (((38 as i32)) as u32);
    }
    wlan_peer_obj_lock(peer);
    if (((*((((&raw mut (*(peer)).peer_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize))) != (comp_priv_obj)) {
        (*((((&raw mut (*(peer)).obj_status)) as *mut u32)).wrapping_offset((id) as isize)) = (((16 as i32)) as u32);
        wlan_peer_obj_unlock(peer);
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(peer)).peer_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*((((&raw mut (*(peer)).obj_status)) as *mut u32)).wrapping_offset((id) as isize)) = (0 as u32);
    wlan_peer_obj_unlock(peer);
    if (((((*(peer)).obj_state) == ((((4 as i32)) as u32)))) || ((((*(peer)).obj_state) == ((((5 as i32)) as u32))))) {
        obj_status = wlan_objmgr_peer_object_status(peer);
        if ((obj_status) == ((0 as u32))) {
            if (((*(peer)).obj_state) == ((((4 as i32)) as u32))) {
                (*(peer)).obj_state = (((2 as i32)) as u32);
            }
            if (((*(peer)).obj_state) == ((((5 as i32)) as u32))) {
                (*(peer)).obj_state = (((1 as i32)) as u32);
            }
        } else {
            if ((obj_status) == ((((16 as i32)) as u32))) {
                if (((*(peer)).obj_state) == ((((4 as i32)) as u32))) {
                    (*(peer)).obj_state = (((8 as i32)) as u32);
                }
                if (((*(peer)).obj_state) == ((((5 as i32)) as u32))) {
                    (*(peer)).obj_state = (((1 as i32)) as u32);
                }
            }
        }
        if ((((obj_status) == ((0 as u32)))) && ((((*(peer)).obj_state) == ((((2 as i32)) as u32))))) {
            return wlan_objmgr_peer_obj_free(peer);
        }
    }
    return (0 as u32);
}

// source line 718
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_trigger_peer_comp_priv_object_creation(mut peer: *mut wlan_objmgr_peer, mut id: u32) -> u32 {
    let mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32>::None);
    let mut arg: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut obj_status: u32 = (0 as u32);
    if ((id) >= ((((54 as i32)) as u32))) {
        return (((38 as i32)) as u32);
    }
    wlan_peer_obj_lock(peer);
    if !((*((((&raw mut (*(peer)).peer_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize))).is_null() {
        wlan_peer_obj_unlock(peer);
        return (((16 as i32)) as u32);
    }
    wlan_peer_obj_unlock(peer);
    handler = (*((((&raw mut (*(g_umac_glb_obj)).peer_create_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize));
    arg = (*((((&raw mut (*(g_umac_glb_obj)).peer_create_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize));
    if (handler).is_some() {
        (*((((&raw mut (*(peer)).obj_status)) as *mut u32)).wrapping_offset((id) as isize)) = ((handler).unwrap_unchecked())(peer, arg);
    } else {
        return (((16 as i32)) as u32);
    }
    if (((*(peer)).obj_state) == ((((1 as i32)) as u32))) {
        obj_status = wlan_objmgr_peer_object_status(peer);
        if ((obj_status) == ((((40 as i32)) as u32))) {
            (*(peer)).obj_state = (((3 as i32)) as u32);
        }
    }
    return obj_status;
}

// source line 762
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_trigger_peer_comp_priv_object_deletion(mut peer: *mut wlan_objmgr_peer, mut id: u32) -> u32 {
    let mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32>::None);
    let mut arg: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut obj_status: u32 = (0 as u32);
    if ((id) >= ((((54 as i32)) as u32))) {
        return (((38 as i32)) as u32);
    }
    wlan_peer_obj_lock(peer);
    if (!(!((*((((&raw mut (*(peer)).peer_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize))).is_null())) {
        wlan_peer_obj_unlock(peer);
        return (((16 as i32)) as u32);
    }
    wlan_peer_obj_unlock(peer);
    handler = (*((((&raw mut (*(g_umac_glb_obj)).peer_destroy_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize));
    arg = (*((((&raw mut (*(g_umac_glb_obj)).peer_destroy_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize));
    if (handler).is_some() {
        (*((((&raw mut (*(peer)).obj_status)) as *mut u32)).wrapping_offset((id) as isize)) = ((handler).unwrap_unchecked())(peer, arg);
    } else {
        return (((16 as i32)) as u32);
    }
    if (((*(peer)).obj_state) == ((((1 as i32)) as u32))) {
        obj_status = wlan_objmgr_peer_object_status(peer);
        if ((obj_status) == ((((40 as i32)) as u32))) {
            (*(peer)).obj_state = (((5 as i32)) as u32);
        }
    }
    return obj_status;
}

// source line 801
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_peer_get_comp_private_obj(mut peer: *mut wlan_objmgr_peer, mut id: u32) -> *mut core::ffi::c_void {
    let mut comp_priv_obj: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if ((id) >= ((((54 as i32)) as u32))) {
        {
            {
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    if (!(!(peer).is_null())) {
        {
            {
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    comp_priv_obj = (*((((&raw mut (*(peer)).peer_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize));
    return comp_priv_obj;
}

// source line 832
#[inline(always)]
unsafe extern "C" fn wlan_objmgr_peer_get_debug_id_ref(mut peer: *mut wlan_objmgr_peer, mut id: u32) {
}

// source line 859
unsafe extern "C" fn wlan_objmgr_peer_release_debug_id_ref(mut peer: *mut wlan_objmgr_peer, mut id: u32) -> u32 {
    return (0 as u32);
}

// source line 915
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_peer_get_ref(mut peer: *mut wlan_objmgr_peer, mut id: u32) {
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer obj is NULL for %d\0".as_ptr()) as *const u8), ((b"wlan_objmgr_peer_get_ref\0".as_ptr()) as *const u8), id);
        {
            {
            }
        }
        return;
    }
    qdf_atomic_inc((((&raw mut ((*(peer)).peer_objmgr).ref_cnt)) as *mut atomic_t));
    wlan_objmgr_peer_get_debug_id_ref(peer, id);
}

// source line 966
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_peer_try_get_ref(mut peer: *mut wlan_objmgr_peer, mut id: u32) -> u32 {
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer obj is NULL for %d\0".as_ptr()) as *const u8), ((b"wlan_objmgr_peer_try_get_ref\0".as_ptr()) as *const u8), id);
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    wlan_peer_obj_lock(peer);
    if (((*(peer)).obj_state) != ((((1 as i32)) as u32))) {
        wlan_peer_obj_unlock(peer);
        if (((({ let __lp = ((&raw mut ((*(peer)).peer_objmgr).print_cnt)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as i32)) <= ((0 as i32))) {
            let mut macaddr: *mut u8 = wlan_peer_get_macaddr(peer);
            __qdf_trace_noop((((87 as i32)) as u32), ((b"peer(%pM) not in Created st(%d)\0".as_ptr()) as *const u8), macaddr, (*(peer)).obj_state);
        }
        return (((1 as i32)) as u32);
    }
    wlan_objmgr_peer_get_ref(peer, id);
    wlan_peer_obj_unlock(peer);
    return (0 as u32);
}

// source line 1037
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_peer_get_next_active_peer_of_psoc(mut peer_list: *mut wlan_peer_list, mut hash_index: u8, mut peer: *mut wlan_objmgr_peer, mut dbg_id: u32) -> *mut wlan_objmgr_peer {
    let mut peer_next: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut psoc_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut prev_psoc_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut obj_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    qdf_spin_lock_bh((((&raw mut (*(peer_list)).peer_list_lock)) as *mut qdf_spinlock), ((b"wlan_peer_get_next_active_peer_of_psoc\0".as_ptr()) as *const u8));
    obj_list = (((((((&raw mut (*(peer_list)).peer_hash)) as *mut qdf_list_s)).wrapping_offset((hash_index) as isize))) as *mut qdf_list_s);
    prev_psoc_node = (((&raw mut (*(peer)).psoc_peer)) as *mut list_head);
    '__kf_loop_1: while ((qdf_list_peek_next(obj_list, prev_psoc_node, (((&raw mut (psoc_node))) as *mut *mut list_head))) == ((0 as u32))) {
        peer_next = { {
}
(((((((psoc_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_objmgr_peer) };
        if ((wlan_objmgr_peer_try_get_ref(peer_next, dbg_id)) == ((0 as u32))) {
            qdf_spin_unlock_bh((((&raw mut (*(peer_list)).peer_list_lock)) as *mut qdf_spinlock));
            return peer_next;
        }
        prev_psoc_node = psoc_node;
    }
    qdf_spin_unlock_bh((((&raw mut (*(peer_list)).peer_list_lock)) as *mut qdf_spinlock));
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
}

// source line 1110
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_peer_list_peek_active_head(mut vdev: *mut wlan_objmgr_vdev, mut peer_list: *mut qdf_list_s, mut dbg_id: u32) -> *mut wlan_objmgr_peer {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut vdev_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut prev_vdev_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    wlan_vdev_obj_lock(vdev);
    if ((qdf_list_peek_front(peer_list, (((&raw mut (vdev_node))) as *mut *mut list_head))) != ((0 as u32))) {
        wlan_vdev_obj_unlock(vdev);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            peer = { {
}
(((((((vdev_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_objmgr_peer) };
            if ((wlan_objmgr_peer_try_get_ref(peer, dbg_id)) == ((0 as u32))) {
                wlan_vdev_obj_unlock(vdev);
                return peer;
            }
            prev_vdev_node = vdev_node;
        }
        if !(((qdf_list_peek_next(peer_list, prev_vdev_node, (((&raw mut (vdev_node))) as *mut *mut list_head))) == ((0 as u32)))) { break '__kf_loop_1; }
    }
    wlan_vdev_obj_unlock(vdev);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
}

// source line 1184
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_peer_get_next_active_peer_of_vdev(mut vdev: *mut wlan_objmgr_vdev, mut peer_list: *mut qdf_list_s, mut peer: *mut wlan_objmgr_peer, mut dbg_id: u32) -> *mut wlan_objmgr_peer {
    let mut peer_next: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut vdev_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut prev_vdev_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    if (!(!(peer).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    }
    wlan_vdev_obj_lock(vdev);
    prev_vdev_node = (((&raw mut (*(peer)).vdev_peer)) as *mut list_head);
    '__kf_loop_1: while ((qdf_list_peek_next(peer_list, prev_vdev_node, (((&raw mut (vdev_node))) as *mut *mut list_head))) == ((0 as u32))) {
        peer_next = { {
}
(((((((vdev_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_objmgr_peer) };
        if ((wlan_objmgr_peer_try_get_ref(peer_next, dbg_id)) == ((0 as u32))) {
            wlan_vdev_obj_unlock(vdev);
            return peer_next;
        }
        prev_vdev_node = vdev_node;
    }
    wlan_vdev_obj_unlock(vdev);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
}

// source line 1258
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_psoc_peer_list_peek_active_head(mut peer_list: *mut wlan_peer_list, mut hash_index: u8, mut dbg_id: u32) -> *mut wlan_objmgr_peer {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut psoc_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut prev_psoc_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut obj_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    qdf_spin_lock_bh((((&raw mut (*(peer_list)).peer_list_lock)) as *mut qdf_spinlock), ((b"wlan_psoc_peer_list_peek_active_head\0".as_ptr()) as *const u8));
    obj_list = (((((((&raw mut (*(peer_list)).peer_hash)) as *mut qdf_list_s)).wrapping_offset((hash_index) as isize))) as *mut qdf_list_s);
    if ((qdf_list_peek_front(obj_list, (((&raw mut (psoc_node))) as *mut *mut list_head))) != ((0 as u32))) {
        qdf_spin_unlock_bh((((&raw mut (*(peer_list)).peer_list_lock)) as *mut qdf_spinlock));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            peer = { {
}
(((((((psoc_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_objmgr_peer) };
            if ((wlan_objmgr_peer_try_get_ref(peer, dbg_id)) == ((0 as u32))) {
                qdf_spin_unlock_bh((((&raw mut (*(peer_list)).peer_list_lock)) as *mut qdf_spinlock));
                return peer;
            }
            prev_psoc_node = psoc_node;
        }
        if !(((qdf_list_peek_next(obj_list, prev_psoc_node, (((&raw mut (psoc_node))) as *mut *mut list_head))) == ((0 as u32)))) { break '__kf_loop_1; }
    }
    qdf_spin_unlock_bh((((&raw mut (*(peer_list)).peer_list_lock)) as *mut qdf_spinlock));
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
}

// source line 1321
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_psoc_peer_list_peek_head_ref(mut peer_list: *mut wlan_peer_list, mut hash_index: u8, mut dbg_id: u32) -> *mut wlan_objmgr_peer {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut obj_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    qdf_spin_lock_bh((((&raw mut (*(peer_list)).peer_list_lock)) as *mut qdf_spinlock), ((b"wlan_psoc_peer_list_peek_head_ref\0".as_ptr()) as *const u8));
    obj_list = (((((((&raw mut (*(peer_list)).peer_hash)) as *mut qdf_list_s)).wrapping_offset((hash_index) as isize))) as *mut qdf_list_s);
    peer = wlan_psoc_peer_list_peek_head(obj_list);
    if !(peer).is_null() {
        wlan_objmgr_peer_get_ref(peer, dbg_id);
    }
    qdf_spin_unlock_bh((((&raw mut (*(peer_list)).peer_list_lock)) as *mut qdf_spinlock));
    return peer;
}

// source line 1373
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_peer_get_next_peer_of_psoc_ref(mut peer_list: *mut wlan_peer_list, mut hash_index: u8, mut peer: *mut wlan_objmgr_peer, mut dbg_id: u32) -> *mut wlan_objmgr_peer {
    let mut obj_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut peer_next: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    qdf_spin_lock_bh((((&raw mut (*(peer_list)).peer_list_lock)) as *mut qdf_spinlock), ((b"wlan_peer_get_next_peer_of_psoc_ref\0".as_ptr()) as *const u8));
    obj_list = (((((((&raw mut (*(peer_list)).peer_hash)) as *mut qdf_list_s)).wrapping_offset((hash_index) as isize))) as *mut qdf_list_s);
    peer_next = wlan_peer_get_next_peer_of_psoc(obj_list, peer);
    if !(peer_next).is_null() {
        wlan_objmgr_peer_get_ref(peer_next, dbg_id);
    }
    qdf_spin_unlock_bh((((&raw mut (*(peer_list)).peer_list_lock)) as *mut qdf_spinlock));
    return peer_next;
}

// source line 1443
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_peer_release_ref(mut peer: *mut wlan_objmgr_peer, mut id: u32) {
    let mut status: u32 = 0 as u32;
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer obj is NULL for %d\0".as_ptr()) as *const u8), ((b"wlan_objmgr_peer_release_ref\0".as_ptr()) as *const u8), id);
        {
            {
            }
        }
        return;
    }
    if (!((qdf_atomic_read((((&raw mut ((*(peer)).peer_objmgr).ref_cnt)) as *mut atomic_t))) != 0)) {
        let mut macaddr: *mut u8 = wlan_peer_get_macaddr(peer);
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer(%pM) ref cnt is 0\0".as_ptr()) as *const u8), ((b"wlan_objmgr_peer_release_ref\0".as_ptr()) as *const u8), macaddr);
        return;
    }
    status = wlan_objmgr_peer_release_debug_id_ref(peer, id);
    if (((0 as u32)) != (status)) {
        return;
    }
    wlan_peer_obj_lock(peer);
    if (qdf_atomic_dec_and_test((((&raw mut ((*(peer)).peer_objmgr).ref_cnt)) as *mut atomic_t))) != 0 {
        wlan_peer_obj_unlock(peer);
        wlan_objmgr_peer_obj_destroy(peer);
    } else {
        wlan_peer_obj_unlock(peer);
    }
}

// source line 1500
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_print_peer_ref_ids(mut peer: *mut wlan_objmgr_peer, mut log_level: u32) {
    let mut pending_ref: u32 = ((qdf_atomic_read((((&raw mut ((*(peer)).peer_objmgr).ref_cnt)) as *mut atomic_t))) as u32);
    qdf_trace_msg((((87 as i32)) as u32), log_level, ((b"%s: Pending refs -- %d\0".as_ptr()) as *const u8), ((b"wlan_objmgr_print_peer_ref_ids\0".as_ptr()) as *const u8), pending_ref);
}

// source line 1510
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_peer_get_comp_ref_cnt(mut peer: *mut wlan_objmgr_peer, mut id: u32) -> u32 {
    return (0 as u32);
}

// source line 1518
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_peer_update_macaddr(mut peer: *mut wlan_objmgr_peer, mut new_macaddr: *mut u8) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut macaddr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut status: u32 = 0 as u32;
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PEER is NULL\0".as_ptr()) as *const u8), ((b"wlan_peer_update_macaddr\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    macaddr = wlan_peer_get_macaddr(peer);
    vdev = wlan_peer_get_vdev(peer);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is NULL for peer(%pM)\0".as_ptr()) as *const u8), ((b"wlan_peer_update_macaddr\0".as_ptr()) as *const u8), macaddr);
        return (((16 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL for peer(%pM)\0".as_ptr()) as *const u8), ((b"wlan_peer_update_macaddr\0".as_ptr()) as *const u8), macaddr);
        return (((16 as i32)) as u32);
    }
    status = wlan_objmgr_psoc_peer_detach(psoc, peer);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to detach peer(%pM)\0".as_ptr()) as *const u8), ((b"wlan_peer_update_macaddr\0".as_ptr()) as *const u8), macaddr);
        return status;
    }
    wlan_peer_set_macaddr(peer, new_macaddr);
    status = wlan_objmgr_psoc_peer_attach(psoc, peer);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach peer(%pM)\0".as_ptr()) as *const u8), ((b"wlan_peer_update_macaddr\0".as_ptr()) as *const u8), new_macaddr);
        return status;
    }
    return (0 as u32);
}

// source line 1567
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_peer_is_key_installed(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac_addr: *mut u8) -> bool {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut is_key_installed: bool = false;
    peer = wlan_objmgr_get_peer_by_mac(psoc, peer_mac_addr, (0 as u32));
    if (!(!(peer).is_null())) {
        return ((0 as i32)) != 0;
    }
    is_key_installed = wlan_peer_mlme_get_key_install_flag(peer);
    __qdf_trace_noop((((87 as i32)) as u32), ((b"%pM key installed %d\0".as_ptr()) as *const u8), peer_mac_addr, ((is_key_installed) as i32));
    wlan_objmgr_peer_release_ref(peer, (0 as u32));
    return is_key_installed;
}

// source line 1587
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_peer_set_key_install_flag(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac_addr: *mut u8, mut is_key_installed: bool) {
    let mut peer: *mut wlan_objmgr_peer = wlan_objmgr_get_peer_by_mac(psoc, peer_mac_addr, (0 as u32));
    if (!(!(peer).is_null())) {
        return;
    }
    __qdf_trace_noop((((87 as i32)) as u32), ((b"%pM key installed %d\0".as_ptr()) as *const u8), peer_mac_addr, ((is_key_installed) as i32));
    wlan_peer_mlme_set_key_install_flag(peer, is_key_installed);
    wlan_objmgr_peer_release_ref(peer, (0 as u32));
}

