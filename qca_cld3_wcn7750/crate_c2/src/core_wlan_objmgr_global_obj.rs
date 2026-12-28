// ===========================================================================
// LAYER 1: Module Core Logic — wlan_objmgr_global_obj
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/src/wlan_objmgr_global_obj.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_t48_string_from_dbgid"]
    fn string_from_dbgid(id: u32) -> *const u8;
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(no_mangle)]
    pub static mut g_umac_glb_obj: *mut wlan_objmgr_global = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_global);
}
pub use __globals::g_umac_glb_obj;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_g_umac_glb_obj: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad g_umac_glb_obj ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_global_obj_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_global_obj_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_global_obj_deinit: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_global_obj_deinit ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_register_psoc_create_handler: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_register_psoc_create_handler ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_unregister_psoc_create_handler: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_unregister_psoc_create_handler ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_register_psoc_destroy_handler: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_register_psoc_destroy_handler ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_unregister_psoc_destroy_handler: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_unregister_psoc_destroy_handler ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_register_pdev_create_handler: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_register_pdev_create_handler ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_unregister_pdev_create_handler: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_unregister_pdev_create_handler ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_register_pdev_destroy_handler: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_register_pdev_destroy_handler ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_unregister_pdev_destroy_handler: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_unregister_pdev_destroy_handler ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_register_vdev_create_handler: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_register_vdev_create_handler ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_unregister_vdev_create_handler: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_unregister_vdev_create_handler ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_register_vdev_destroy_handler: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_register_vdev_destroy_handler ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_unregister_vdev_destroy_handler: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_unregister_vdev_destroy_handler ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_register_peer_create_handler: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_register_peer_create_handler ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_unregister_peer_create_handler: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_unregister_peer_create_handler ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_register_peer_destroy_handler: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_register_peer_destroy_handler ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_unregister_peer_destroy_handler: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_unregister_peer_destroy_handler ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_global_obj_can_destroyed: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_global_obj_can_destroyed ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_iterate_psoc_list: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_iterate_psoc_list ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_get_psoc_by_id: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_get_psoc_by_id ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_objmgr_get_mlo_ctx: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_objmgr_get_mlo_ctx ; .previous");

// source line 39
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_global_obj_init() -> u32 {
    let mut umac_global_obj: *mut wlan_objmgr_global = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_global);
    if !(g_umac_glb_obj).is_null() {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Global object is already created\0".as_ptr()) as *const u8), ((b"wlan_objmgr_global_obj_init\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    umac_global_obj = ((__qdf_mem_malloc((11736u64), ((b"wlan_objmgr_global_obj_init\0".as_ptr()) as *const u8), (((51 as i32)) as u32))) as *mut wlan_objmgr_global);
    if (!(!(umac_global_obj).is_null())) {
        return (((2 as i32)) as u32);
    }
    g_umac_glb_obj = umac_global_obj;
    qdf_spinlock_create((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_global_obj_init\0".as_ptr()) as *const u8), (58 as i32));
    wlan_objmgr_debug_info_init();
    return (0 as u32);
}

// source line 65
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_global_obj_deinit() -> u32 {
    if (!(!(g_umac_glb_obj).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Global object is not allocated\0".as_ptr()) as *const u8), ((b"wlan_objmgr_global_obj_deinit\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wlan_objmgr_debug_info_deinit();
    if (((0 as u32)) == (wlan_objmgr_global_obj_can_destroyed())) {
        qdf_spinlock_destroy((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
        __qdf_mem_free(((g_umac_glb_obj) as *mut core::ffi::c_void));
        g_umac_glb_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_global);
    } else {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOCs are leaked can't free global objmgr ctx\0".as_ptr()) as *const u8), ((b"wlan_objmgr_global_obj_deinit\0".as_ptr()) as *const u8));
    }
    return (0 as u32);
}

// source line 91
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_register_psoc_create_handler(mut id: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>, mut arg: *mut core::ffi::c_void) -> u32 {
    if ((id) >= ((((54 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Component %d is out of range\0".as_ptr()) as *const u8), ((b"wlan_objmgr_register_psoc_create_handler\0".as_ptr()) as *const u8), id);
        return (((38 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_register_psoc_create_handler\0".as_ptr()) as *const u8));
    if ((*((((&raw mut (*(g_umac_glb_obj)).psoc_create_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize))).is_some() {
        qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Callback for comp %d is already registered\0".as_ptr()) as *const u8), ((b"wlan_objmgr_register_psoc_create_handler\0".as_ptr()) as *const u8), id);
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(g_umac_glb_obj)).psoc_create_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize)) = handler;
    (*((((&raw mut (*(g_umac_glb_obj)).psoc_create_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = arg;
    qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 119
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_unregister_psoc_create_handler(mut id: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>, mut arg: *mut core::ffi::c_void) -> u32 {
    if ((id) >= ((((54 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Component %d is out of range\0".as_ptr()) as *const u8), ((b"wlan_objmgr_unregister_psoc_create_handler\0".as_ptr()) as *const u8), id);
        return (((38 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_unregister_psoc_create_handler\0".as_ptr()) as *const u8));
    if ((((match ((*((((&raw mut (*(g_umac_glb_obj)).psoc_create_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize))) { Some(__f) => __f as usize, None => 0usize }) as u64)) != (((match (handler) { Some(__f) => __f as usize, None => 0usize }) as u64))) {
        qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Callback for comp %d is not registered\0".as_ptr()) as *const u8), ((b"wlan_objmgr_unregister_psoc_create_handler\0".as_ptr()) as *const u8), id);
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(g_umac_glb_obj)).psoc_create_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize)) = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>::None);
    (*((((&raw mut (*(g_umac_glb_obj)).psoc_create_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 146
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_register_psoc_destroy_handler(mut id: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>, mut arg: *mut core::ffi::c_void) -> u32 {
    if ((id) >= ((((54 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Component %d is out of range\0".as_ptr()) as *const u8), ((b"wlan_objmgr_register_psoc_destroy_handler\0".as_ptr()) as *const u8), id);
        return (((38 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_register_psoc_destroy_handler\0".as_ptr()) as *const u8));
    if ((*((((&raw mut (*(g_umac_glb_obj)).psoc_destroy_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize))).is_some() {
        qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Callback for comp %d is already registered\0".as_ptr()) as *const u8), ((b"wlan_objmgr_register_psoc_destroy_handler\0".as_ptr()) as *const u8), id);
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(g_umac_glb_obj)).psoc_destroy_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize)) = handler;
    (*((((&raw mut (*(g_umac_glb_obj)).psoc_destroy_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = arg;
    qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_unregister_psoc_destroy_handler(mut id: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>, mut arg: *mut core::ffi::c_void) -> u32 {
    if ((id) >= ((((54 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Component %d is out of range\0".as_ptr()) as *const u8), ((b"wlan_objmgr_unregister_psoc_destroy_handler\0".as_ptr()) as *const u8), id);
        return (((38 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_unregister_psoc_destroy_handler\0".as_ptr()) as *const u8));
    if ((((match ((*((((&raw mut (*(g_umac_glb_obj)).psoc_destroy_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize))) { Some(__f) => __f as usize, None => 0usize }) as u64)) != (((match (handler) { Some(__f) => __f as usize, None => 0usize }) as u64))) {
        qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Callback for comp %d is not registered\0".as_ptr()) as *const u8), ((b"wlan_objmgr_unregister_psoc_destroy_handler\0".as_ptr()) as *const u8), id);
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(g_umac_glb_obj)).psoc_destroy_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize)) = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>::None);
    (*((((&raw mut (*(g_umac_glb_obj)).psoc_destroy_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 200
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_register_psoc_status_handler(mut id: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void, u32)>, mut arg: *mut core::ffi::c_void) -> u32 {
    if ((id) >= ((((54 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Component %d is out of range\0".as_ptr()) as *const u8), ((b"wlan_objmgr_register_psoc_status_handler\0".as_ptr()) as *const u8), id);
        return (((38 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_register_psoc_status_handler\0".as_ptr()) as *const u8));
    if ((*((((&raw mut (*(g_umac_glb_obj)).psoc_status_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void, u32)>)).wrapping_offset((id) as isize))).is_some() {
        qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Callback for comp %d is already registered\0".as_ptr()) as *const u8), ((b"wlan_objmgr_register_psoc_status_handler\0".as_ptr()) as *const u8), id);
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(g_umac_glb_obj)).psoc_status_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void, u32)>)).wrapping_offset((id) as isize)) = handler;
    (*((((&raw mut (*(g_umac_glb_obj)).psoc_status_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = arg;
    qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 225
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_unregister_psoc_status_handler(mut id: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void, u32)>, mut arg: *mut core::ffi::c_void) -> u32 {
    if ((id) >= ((((54 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Component %d is out of range\0".as_ptr()) as *const u8), ((b"wlan_objmgr_unregister_psoc_status_handler\0".as_ptr()) as *const u8), id);
        return (((38 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_unregister_psoc_status_handler\0".as_ptr()) as *const u8));
    if ((((match ((*((((&raw mut (*(g_umac_glb_obj)).psoc_status_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void, u32)>)).wrapping_offset((id) as isize))) { Some(__f) => __f as usize, None => 0usize }) as u64)) != (((match (handler) { Some(__f) => __f as usize, None => 0usize }) as u64))) {
        qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Callback for comp %d is not registered\0".as_ptr()) as *const u8), ((b"wlan_objmgr_unregister_psoc_status_handler\0".as_ptr()) as *const u8), id);
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(g_umac_glb_obj)).psoc_status_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void, u32)>)).wrapping_offset((id) as isize)) = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void, u32)>::None);
    (*((((&raw mut (*(g_umac_glb_obj)).psoc_status_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 251
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_register_pdev_create_handler(mut id: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>, mut arg: *mut core::ffi::c_void) -> u32 {
    if ((id) >= ((((54 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Component %d is out of range\0".as_ptr()) as *const u8), ((b"wlan_objmgr_register_pdev_create_handler\0".as_ptr()) as *const u8), id);
        return (((38 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_register_pdev_create_handler\0".as_ptr()) as *const u8));
    if ((*((((&raw mut (*(g_umac_glb_obj)).pdev_create_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize))).is_some() {
        qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Callback for comp %d is already registered\0".as_ptr()) as *const u8), ((b"wlan_objmgr_register_pdev_create_handler\0".as_ptr()) as *const u8), id);
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(g_umac_glb_obj)).pdev_create_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize)) = handler;
    (*((((&raw mut (*(g_umac_glb_obj)).pdev_create_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = arg;
    qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 278
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_unregister_pdev_create_handler(mut id: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>, mut arg: *mut core::ffi::c_void) -> u32 {
    if ((id) >= ((((54 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Component %d is out of range\0".as_ptr()) as *const u8), ((b"wlan_objmgr_unregister_pdev_create_handler\0".as_ptr()) as *const u8), id);
        return (((38 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_unregister_pdev_create_handler\0".as_ptr()) as *const u8));
    if ((((match ((*((((&raw mut (*(g_umac_glb_obj)).pdev_create_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize))) { Some(__f) => __f as usize, None => 0usize }) as u64)) != (((match (handler) { Some(__f) => __f as usize, None => 0usize }) as u64))) {
        qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Callback for comp %d is not registered\0".as_ptr()) as *const u8), ((b"wlan_objmgr_unregister_pdev_create_handler\0".as_ptr()) as *const u8), id);
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(g_umac_glb_obj)).pdev_create_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize)) = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>::None);
    (*((((&raw mut (*(g_umac_glb_obj)).pdev_create_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 305
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_register_pdev_destroy_handler(mut id: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>, mut arg: *mut core::ffi::c_void) -> u32 {
    if ((id) >= ((((54 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Component %d is out of range\0".as_ptr()) as *const u8), ((b"wlan_objmgr_register_pdev_destroy_handler\0".as_ptr()) as *const u8), id);
        return (((38 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_register_pdev_destroy_handler\0".as_ptr()) as *const u8));
    if ((*((((&raw mut (*(g_umac_glb_obj)).pdev_destroy_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize))).is_some() {
        qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Callback for comp %d is already registered\0".as_ptr()) as *const u8), ((b"wlan_objmgr_register_pdev_destroy_handler\0".as_ptr()) as *const u8), id);
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(g_umac_glb_obj)).pdev_destroy_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize)) = handler;
    (*((((&raw mut (*(g_umac_glb_obj)).pdev_destroy_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = arg;
    qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 332
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_unregister_pdev_destroy_handler(mut id: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>, mut arg: *mut core::ffi::c_void) -> u32 {
    if ((id) >= ((((54 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Component %d is out of range\0".as_ptr()) as *const u8), ((b"wlan_objmgr_unregister_pdev_destroy_handler\0".as_ptr()) as *const u8), id);
        return (((38 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_unregister_pdev_destroy_handler\0".as_ptr()) as *const u8));
    if ((((match ((*((((&raw mut (*(g_umac_glb_obj)).pdev_destroy_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize))) { Some(__f) => __f as usize, None => 0usize }) as u64)) != (((match (handler) { Some(__f) => __f as usize, None => 0usize }) as u64))) {
        qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Callback for Component %d is not registered\0".as_ptr()) as *const u8), ((b"wlan_objmgr_unregister_pdev_destroy_handler\0".as_ptr()) as *const u8), id);
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(g_umac_glb_obj)).pdev_destroy_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize)) = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>::None);
    (*((((&raw mut (*(g_umac_glb_obj)).pdev_destroy_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 359
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_register_pdev_status_handler(mut id: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void, u32)>, mut arg: *mut core::ffi::c_void) -> u32 {
    if ((id) >= ((((54 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Component %d is out of range\0".as_ptr()) as *const u8), ((b"wlan_objmgr_register_pdev_status_handler\0".as_ptr()) as *const u8), id);
        return (((38 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_register_pdev_status_handler\0".as_ptr()) as *const u8));
    if ((*((((&raw mut (*(g_umac_glb_obj)).pdev_status_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void, u32)>)).wrapping_offset((id) as isize))).is_some() {
        qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Callback for comp %d is already registered\0".as_ptr()) as *const u8), ((b"wlan_objmgr_register_pdev_status_handler\0".as_ptr()) as *const u8), id);
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(g_umac_glb_obj)).pdev_status_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void, u32)>)).wrapping_offset((id) as isize)) = handler;
    (*((((&raw mut (*(g_umac_glb_obj)).pdev_status_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = arg;
    qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 384
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_unregister_pdev_status_handler(mut id: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void, u32)>, mut arg: *mut core::ffi::c_void) -> u32 {
    if ((id) >= ((((54 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Component %d is out of range\0".as_ptr()) as *const u8), ((b"wlan_objmgr_unregister_pdev_status_handler\0".as_ptr()) as *const u8), id);
        return (((38 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_unregister_pdev_status_handler\0".as_ptr()) as *const u8));
    if ((((match ((*((((&raw mut (*(g_umac_glb_obj)).pdev_status_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void, u32)>)).wrapping_offset((id) as isize))) { Some(__f) => __f as usize, None => 0usize }) as u64)) != (((match (handler) { Some(__f) => __f as usize, None => 0usize }) as u64))) {
        qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Callback for Component %d is not registered\0".as_ptr()) as *const u8), ((b"wlan_objmgr_unregister_pdev_status_handler\0".as_ptr()) as *const u8), id);
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(g_umac_glb_obj)).pdev_status_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void, u32)>)).wrapping_offset((id) as isize)) = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void, u32)>::None);
    (*((((&raw mut (*(g_umac_glb_obj)).pdev_status_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 410
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_register_vdev_create_handler(mut id: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>, mut arg: *mut core::ffi::c_void) -> u32 {
    if ((id) >= ((((54 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Component %d is out of range\0".as_ptr()) as *const u8), ((b"wlan_objmgr_register_vdev_create_handler\0".as_ptr()) as *const u8), id);
        return (((38 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_register_vdev_create_handler\0".as_ptr()) as *const u8));
    if ((*((((&raw mut (*(g_umac_glb_obj)).vdev_create_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize))).is_some() {
        qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Callback for comp %d is already registered\0".as_ptr()) as *const u8), ((b"wlan_objmgr_register_vdev_create_handler\0".as_ptr()) as *const u8), id);
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(g_umac_glb_obj)).vdev_create_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize)) = handler;
    (*((((&raw mut (*(g_umac_glb_obj)).vdev_create_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = arg;
    qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 437
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_unregister_vdev_create_handler(mut id: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>, mut arg: *mut core::ffi::c_void) -> u32 {
    if ((id) >= ((((54 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Component %d is out of range\0".as_ptr()) as *const u8), ((b"wlan_objmgr_unregister_vdev_create_handler\0".as_ptr()) as *const u8), id);
        return (((38 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_unregister_vdev_create_handler\0".as_ptr()) as *const u8));
    if ((((match ((*((((&raw mut (*(g_umac_glb_obj)).vdev_create_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize))) { Some(__f) => __f as usize, None => 0usize }) as u64)) != (((match (handler) { Some(__f) => __f as usize, None => 0usize }) as u64))) {
        qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Callback for comp %d is not registered\0".as_ptr()) as *const u8), ((b"wlan_objmgr_unregister_vdev_create_handler\0".as_ptr()) as *const u8), id);
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(g_umac_glb_obj)).vdev_create_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize)) = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>::None);
    (*((((&raw mut (*(g_umac_glb_obj)).vdev_create_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 464
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_register_vdev_destroy_handler(mut id: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>, mut arg: *mut core::ffi::c_void) -> u32 {
    if ((id) >= ((((54 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Component %d is out of range\0".as_ptr()) as *const u8), ((b"wlan_objmgr_register_vdev_destroy_handler\0".as_ptr()) as *const u8), id);
        return (((38 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_register_vdev_destroy_handler\0".as_ptr()) as *const u8));
    if ((*((((&raw mut (*(g_umac_glb_obj)).vdev_destroy_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize))).is_some() {
        qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Callback for comp %d is already registered\0".as_ptr()) as *const u8), ((b"wlan_objmgr_register_vdev_destroy_handler\0".as_ptr()) as *const u8), id);
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(g_umac_glb_obj)).vdev_destroy_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize)) = handler;
    (*((((&raw mut (*(g_umac_glb_obj)).vdev_destroy_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = arg;
    qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 491
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_unregister_vdev_destroy_handler(mut id: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>, mut arg: *mut core::ffi::c_void) -> u32 {
    if ((id) >= ((((54 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Component %d is out of range\0".as_ptr()) as *const u8), ((b"wlan_objmgr_unregister_vdev_destroy_handler\0".as_ptr()) as *const u8), id);
        return (((38 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_unregister_vdev_destroy_handler\0".as_ptr()) as *const u8));
    if ((((match ((*((((&raw mut (*(g_umac_glb_obj)).vdev_destroy_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize))) { Some(__f) => __f as usize, None => 0usize }) as u64)) != (((match (handler) { Some(__f) => __f as usize, None => 0usize }) as u64))) {
        qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Callback for comp %d is not registered\0".as_ptr()) as *const u8), ((b"wlan_objmgr_unregister_vdev_destroy_handler\0".as_ptr()) as *const u8), id);
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(g_umac_glb_obj)).vdev_destroy_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize)) = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>::None);
    (*((((&raw mut (*(g_umac_glb_obj)).vdev_destroy_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 518
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_register_vdev_status_handler(mut id: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void, u32)>, mut arg: *mut core::ffi::c_void) -> u32 {
    if ((id) >= ((((54 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Component %d is out of range\0".as_ptr()) as *const u8), ((b"wlan_objmgr_register_vdev_status_handler\0".as_ptr()) as *const u8), id);
        return (((38 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_register_vdev_status_handler\0".as_ptr()) as *const u8));
    if ((*((((&raw mut (*(g_umac_glb_obj)).vdev_status_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void, u32)>)).wrapping_offset((id) as isize))).is_some() {
        qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Callback for comp %d is already registered\0".as_ptr()) as *const u8), ((b"wlan_objmgr_register_vdev_status_handler\0".as_ptr()) as *const u8), id);
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(g_umac_glb_obj)).vdev_status_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void, u32)>)).wrapping_offset((id) as isize)) = handler;
    (*((((&raw mut (*(g_umac_glb_obj)).vdev_status_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = arg;
    qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 543
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_unregister_vdev_status_handler(mut id: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void, u32)>, mut arg: *mut core::ffi::c_void) -> u32 {
    if ((id) >= ((((54 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Component %d is out of range\0".as_ptr()) as *const u8), ((b"wlan_objmgr_unregister_vdev_status_handler\0".as_ptr()) as *const u8), id);
        return (((38 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_unregister_vdev_status_handler\0".as_ptr()) as *const u8));
    if ((((match ((*((((&raw mut (*(g_umac_glb_obj)).vdev_status_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void, u32)>)).wrapping_offset((id) as isize))) { Some(__f) => __f as usize, None => 0usize }) as u64)) != (((match (handler) { Some(__f) => __f as usize, None => 0usize }) as u64))) {
        qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Callback for Component %d is not registered\0".as_ptr()) as *const u8), ((b"wlan_objmgr_unregister_vdev_status_handler\0".as_ptr()) as *const u8), id);
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(g_umac_glb_obj)).vdev_status_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void, u32)>)).wrapping_offset((id) as isize)) = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void, u32)>::None);
    (*((((&raw mut (*(g_umac_glb_obj)).vdev_status_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 568
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_register_vdev_peer_free_notify_handler(mut id: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev)>) -> u32 {
    if ((id) >= ((((54 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Component %d is out of range\0".as_ptr()) as *const u8), ((b"wlan_objmgr_register_vdev_peer_free_notify_handler\0".as_ptr()) as *const u8), id);
        return (((38 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_register_vdev_peer_free_notify_handler\0".as_ptr()) as *const u8));
    if ((*((((&raw mut (*(g_umac_glb_obj)).vdev_peer_free_notify_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev)>)).wrapping_offset((id) as isize))).is_some() {
        qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Callback for comp %d is already registered\0".as_ptr()) as *const u8), ((b"wlan_objmgr_register_vdev_peer_free_notify_handler\0".as_ptr()) as *const u8), id);
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(g_umac_glb_obj)).vdev_peer_free_notify_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev)>)).wrapping_offset((id) as isize)) = handler;
    qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 593
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_unregister_vdev_peer_free_notify_handler(mut id: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev)>) -> u32 {
    if ((id) >= ((((54 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Component %d is out of range\0".as_ptr()) as *const u8), ((b"wlan_objmgr_unregister_vdev_peer_free_notify_handler\0".as_ptr()) as *const u8), id);
        return (((38 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_unregister_vdev_peer_free_notify_handler\0".as_ptr()) as *const u8));
    if ((((match ((*((((&raw mut (*(g_umac_glb_obj)).vdev_peer_free_notify_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev)>)).wrapping_offset((id) as isize))) { Some(__f) => __f as usize, None => 0usize }) as u64)) != (((match (handler) { Some(__f) => __f as usize, None => 0usize }) as u64))) {
        qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Callback for Component %d is not registered\0".as_ptr()) as *const u8), ((b"wlan_objmgr_unregister_vdev_peer_free_notify_handler\0".as_ptr()) as *const u8), id);
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(g_umac_glb_obj)).vdev_peer_free_notify_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev)>)).wrapping_offset((id) as isize)) = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_vdev)>::None);
    qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 618
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_register_peer_create_handler(mut id: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32>, mut arg: *mut core::ffi::c_void) -> u32 {
    if ((id) >= ((((54 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Component %d is out of range\0".as_ptr()) as *const u8), ((b"wlan_objmgr_register_peer_create_handler\0".as_ptr()) as *const u8), id);
        return (((38 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_register_peer_create_handler\0".as_ptr()) as *const u8));
    if ((*((((&raw mut (*(g_umac_glb_obj)).peer_create_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize))).is_some() {
        qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Callback for comp %d is already registered\0".as_ptr()) as *const u8), ((b"wlan_objmgr_register_peer_create_handler\0".as_ptr()) as *const u8), id);
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(g_umac_glb_obj)).peer_create_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize)) = handler;
    (*((((&raw mut (*(g_umac_glb_obj)).peer_create_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = arg;
    qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 646
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_unregister_peer_create_handler(mut id: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32>, mut arg: *mut core::ffi::c_void) -> u32 {
    if ((id) >= ((((54 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Component %d is out of range\0".as_ptr()) as *const u8), ((b"wlan_objmgr_unregister_peer_create_handler\0".as_ptr()) as *const u8), id);
        return (((38 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_unregister_peer_create_handler\0".as_ptr()) as *const u8));
    if ((((match ((*((((&raw mut (*(g_umac_glb_obj)).peer_create_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize))) { Some(__f) => __f as usize, None => 0usize }) as u64)) != (((match (handler) { Some(__f) => __f as usize, None => 0usize }) as u64))) {
        qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Callback for comp %d is not registered\0".as_ptr()) as *const u8), ((b"wlan_objmgr_unregister_peer_create_handler\0".as_ptr()) as *const u8), id);
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(g_umac_glb_obj)).peer_create_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize)) = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32>::None);
    (*((((&raw mut (*(g_umac_glb_obj)).peer_create_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 674
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_register_peer_destroy_handler(mut id: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32>, mut arg: *mut core::ffi::c_void) -> u32 {
    if ((id) >= ((((54 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Component %d is out of range\0".as_ptr()) as *const u8), ((b"wlan_objmgr_register_peer_destroy_handler\0".as_ptr()) as *const u8), id);
        return (((38 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_register_peer_destroy_handler\0".as_ptr()) as *const u8));
    if ((*((((&raw mut (*(g_umac_glb_obj)).peer_destroy_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize))).is_some() {
        qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Callback for comp %d is already registered\0".as_ptr()) as *const u8), ((b"wlan_objmgr_register_peer_destroy_handler\0".as_ptr()) as *const u8), id);
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(g_umac_glb_obj)).peer_destroy_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize)) = handler;
    (*((((&raw mut (*(g_umac_glb_obj)).peer_destroy_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = arg;
    qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 702
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_unregister_peer_destroy_handler(mut id: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32>, mut arg: *mut core::ffi::c_void) -> u32 {
    if ((id) >= ((((54 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Component %d is out of range\0".as_ptr()) as *const u8), ((b"wlan_objmgr_unregister_peer_destroy_handler\0".as_ptr()) as *const u8), id);
        return (((38 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_unregister_peer_destroy_handler\0".as_ptr()) as *const u8));
    if ((((match ((*((((&raw mut (*(g_umac_glb_obj)).peer_destroy_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize))) { Some(__f) => __f as usize, None => 0usize }) as u64)) != (((match (handler) { Some(__f) => __f as usize, None => 0usize }) as u64))) {
        qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Callback for comp %d is not registered\0".as_ptr()) as *const u8), ((b"wlan_objmgr_unregister_peer_destroy_handler\0".as_ptr()) as *const u8), id);
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(g_umac_glb_obj)).peer_destroy_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize)) = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32>::None);
    (*((((&raw mut (*(g_umac_glb_obj)).peer_destroy_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 730
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_register_peer_status_handler(mut id: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void, u32)>, mut arg: *mut core::ffi::c_void) -> u32 {
    if ((id) >= ((((54 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Component %d is out of range\0".as_ptr()) as *const u8), ((b"wlan_objmgr_register_peer_status_handler\0".as_ptr()) as *const u8), id);
        return (((38 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_register_peer_status_handler\0".as_ptr()) as *const u8));
    if ((*((((&raw mut (*(g_umac_glb_obj)).peer_status_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void, u32)>)).wrapping_offset((id) as isize))).is_some() {
        qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Callback for comp %d is already registered\0".as_ptr()) as *const u8), ((b"wlan_objmgr_register_peer_status_handler\0".as_ptr()) as *const u8), id);
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(g_umac_glb_obj)).peer_status_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void, u32)>)).wrapping_offset((id) as isize)) = handler;
    (*((((&raw mut (*(g_umac_glb_obj)).peer_status_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = arg;
    qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 755
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_unregister_peer_status_handler(mut id: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void, u32)>, mut arg: *mut core::ffi::c_void) -> u32 {
    if ((id) >= ((((54 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Component %d is out of range\0".as_ptr()) as *const u8), ((b"wlan_objmgr_unregister_peer_status_handler\0".as_ptr()) as *const u8), id);
        return (((38 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_unregister_peer_status_handler\0".as_ptr()) as *const u8));
    if ((((match ((*((((&raw mut (*(g_umac_glb_obj)).peer_status_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void, u32)>)).wrapping_offset((id) as isize))) { Some(__f) => __f as usize, None => 0usize }) as u64)) != (((match (handler) { Some(__f) => __f as usize, None => 0usize }) as u64))) {
        qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Callback for comp %d is not registered\0".as_ptr()) as *const u8), ((b"wlan_objmgr_unregister_peer_status_handler\0".as_ptr()) as *const u8), id);
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(g_umac_glb_obj)).peer_status_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void, u32)>)).wrapping_offset((id) as isize)) = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void, u32)>::None);
    (*((((&raw mut (*(g_umac_glb_obj)).peer_status_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 780
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_register_peer_phymode_change_notify_handler(mut id: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void)>, mut arg: *mut core::ffi::c_void) -> u32 {
    if ((id) >= ((((54 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Component %d is out of range\0".as_ptr()) as *const u8), ((b"wlan_objmgr_register_peer_phymode_change_notify_handler\0".as_ptr()) as *const u8), id);
        return (((38 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_register_peer_phymode_change_notify_handler\0".as_ptr()) as *const u8));
    if ((*((((&raw mut (*(g_umac_glb_obj)).peer_phymode_change_notify_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void)>)).wrapping_offset((id) as isize))).is_some() {
        qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Callback for comp %d is already registered\0".as_ptr()) as *const u8), ((b"wlan_objmgr_register_peer_phymode_change_notify_handler\0".as_ptr()) as *const u8), id);
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(g_umac_glb_obj)).peer_phymode_change_notify_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void)>)).wrapping_offset((id) as isize)) = handler;
    (*((((&raw mut (*(g_umac_glb_obj)).peer_phymode_change_notify_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = arg;
    qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 805
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_unregister_peer_phymode_change_notify_handler(mut id: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void)>, mut arg: *mut core::ffi::c_void) -> u32 {
    if ((id) >= ((((54 as i32)) as u32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Component %d is out of range\0".as_ptr()) as *const u8), ((b"wlan_objmgr_unregister_peer_phymode_change_notify_handler\0".as_ptr()) as *const u8), id);
        return (((38 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_unregister_peer_phymode_change_notify_handler\0".as_ptr()) as *const u8));
    if ((((match ((*((((&raw mut (*(g_umac_glb_obj)).peer_phymode_change_notify_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void)>)).wrapping_offset((id) as isize))) { Some(__f) => __f as usize, None => 0usize }) as u64)) != (((match (handler) { Some(__f) => __f as usize, None => 0usize }) as u64))) {
        qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Callback for comp %d is not registered\0".as_ptr()) as *const u8), ((b"wlan_objmgr_unregister_peer_phymode_change_notify_handler\0".as_ptr()) as *const u8), id);
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(g_umac_glb_obj)).peer_phymode_change_notify_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void)>)).wrapping_offset((id) as isize)) = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void)>::None);
    (*((((&raw mut (*(g_umac_glb_obj)).peer_phymode_change_notify_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 830
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_psoc_object_attach(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut index: u8 = (0 as u8);
    let mut status: u32 = (((16 as i32)) as u32);
    qdf_spin_lock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_psoc_object_attach\0".as_ptr()) as *const u8));
    '__kf_loop_1: while ((((index) as i32)) < ((5 as i32))) {
        if (!(!((*((((&raw mut (*(g_umac_glb_obj)).psoc)) as *mut *mut wlan_objmgr_psoc)).wrapping_offset((index) as isize))).is_null())) {
            (*((((&raw mut (*(g_umac_glb_obj)).psoc)) as *mut *mut wlan_objmgr_psoc)).wrapping_offset((index) as isize)) = psoc;
            ((*(psoc)).soc_objmgr).psoc_id = index;
            status = (0 as u32);
            break '__kf_loop_1;
        }
        { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
    }
    qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
    return status;
}

// source line 851
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_psoc_object_detach(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut psoc_id: u8 = ((*(psoc)).soc_objmgr).psoc_id;
    {
        if (!(((((psoc_id) as i32)) < ((5 as i32))))) {
        }
    }
    if ((((psoc_id) as i32)) >= ((5 as i32))) {
        return (((4 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_psoc_object_detach\0".as_ptr()) as *const u8));
    (*((((&raw mut (*(g_umac_glb_obj)).psoc)) as *mut *mut wlan_objmgr_psoc)).wrapping_offset((psoc_id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 867
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_global_obj_can_destroyed() -> u32 {
    let mut index: u8 = (0 as u8);
    let mut status: u32 = (0 as u32);
    qdf_spin_lock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_global_obj_can_destroyed\0".as_ptr()) as *const u8));
    '__kf_loop_1: while ((((index) as i32)) < ((5 as i32))) {
        if !((*((((&raw mut (*(g_umac_glb_obj)).psoc)) as *mut *mut wlan_objmgr_psoc)).wrapping_offset((index) as isize))).is_null() {
            status = (((16 as i32)) as u32);
            break '__kf_loop_1;
        }
        { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
    }
    qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
    return status;
}

// source line 887
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_print_ref_ids(mut id: *mut atomic_t, mut log_level: u32) {
    let mut i: u32 = 0 as u32;
    let mut pending_ref: u32 = 0 as u32;
    qdf_trace_msg((((87 as i32)) as u32), log_level, ((b"%s: Pending references of object\0".as_ptr()) as *const u8), ((b"wlan_objmgr_print_ref_ids\0".as_ptr()) as *const u8));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((108 as i32)) as u32)))) { break '__kf_loop_1; }
            pending_ref = ((qdf_atomic_read(((((id).wrapping_offset((i) as isize))) as *mut atomic_t))) as u32);
            if (pending_ref) != 0 {
                qdf_trace_msg((((87 as i32)) as u32), log_level, ((b"%s: %s(%d) -- %d\0".as_ptr()) as *const u8), ((b"wlan_objmgr_print_ref_ids\0".as_ptr()) as *const u8), string_from_dbgid(i), i, pending_ref);
            }
        }
    }
    return;
}

// source line 904
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_iterate_psoc_list(mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void, u8)>, mut arg: *mut core::ffi::c_void, mut dbg_id: u32) -> u32 {
    let mut index: u8 = (0 as u8);
    qdf_spin_lock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_iterate_psoc_list\0".as_ptr()) as *const u8));
    '__kf_loop_1: while ((((index) as i32)) < ((5 as i32))) {
        if !((*((((&raw mut (*(g_umac_glb_obj)).psoc)) as *mut *mut wlan_objmgr_psoc)).wrapping_offset((index) as isize))).is_null() {
            ((handler).unwrap_unchecked())((((((*((((&raw mut (*(g_umac_glb_obj)).psoc)) as *mut *mut wlan_objmgr_psoc)).wrapping_offset((index) as isize))) as *mut core::ffi::c_void)) as *mut wlan_objmgr_psoc), arg, index);
        }
        { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
    }
    qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 928
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_get_psoc_by_id(mut psoc_id: u8, mut dbg_id: u32) -> *mut wlan_objmgr_psoc {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if ((((psoc_id) as i32)) >= ((5 as i32))) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  PSOC id[%d] is invalid\0".as_ptr()) as *const u8), ((b"wlan_objmgr_get_psoc_by_id\0".as_ptr()) as *const u8), ((psoc_id) as i32));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    }
    qdf_spin_lock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock), ((b"wlan_objmgr_get_psoc_by_id\0".as_ptr()) as *const u8));
    psoc = (*((((&raw mut (*(g_umac_glb_obj)).psoc)) as *mut *mut wlan_objmgr_psoc)).wrapping_offset((psoc_id) as isize));
    if !(psoc).is_null() {
        if (((0 as u32)) != (wlan_objmgr_psoc_try_get_ref(psoc, dbg_id))) {
            psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(g_umac_glb_obj)).global_lock)) as *mut qdf_spinlock));
    return psoc;
}

// source line 970
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_get_mlo_ctx() -> *mut mlo_mgr_context {
    return (*(g_umac_glb_obj)).mlo_ctx;
}

// source line 977
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_objmgr_set_mlo_ctx(mut ctx: *mut mlo_mgr_context) {
    (*(g_umac_glb_obj)).mlo_ctx = ctx;
}

