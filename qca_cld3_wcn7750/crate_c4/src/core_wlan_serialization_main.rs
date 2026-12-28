// ===========================================================================
// LAYER 1: Module Core Logic — wlan_serialization_main
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/serialization/src/wlan_serialization_main.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 36
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut ser_soc_obj: *mut wlan_ser_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_psoc_obj);
    '__lbl_error: {
        status = (((16 as i32)) as u32);
        ser_soc_obj = wlan_serialization_get_psoc_obj(psoc);
        if (!(!(ser_soc_obj).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ser_soc_obj\0".as_ptr()) as *const u8), ((b"wlan_serialization_psoc_disable\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        wlan_serialization_purge_all_cmd(psoc);
        status = wlan_serialization_cleanup_all_timers(ser_soc_obj);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ser cleaning up all timer failed\0".as_ptr()) as *const u8), ((b"wlan_serialization_psoc_disable\0".as_ptr()) as *const u8));
        }
        wlan_serialization_acquire_lock((((&raw mut (*(ser_soc_obj)).timer_lock)) as *mut qdf_spinlock));
        __qdf_mem_free((((*(ser_soc_obj)).timers) as *mut core::ffi::c_void));
        (*(ser_soc_obj)).timers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_timer);
        (*(ser_soc_obj)).max_active_cmds = (0 as u8);
        wlan_serialization_release_lock((((&raw mut (*(ser_soc_obj)).timer_lock)) as *mut qdf_spinlock));
    } // label: error
    return status;
    0 as u32
}

// source line 67
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut pdev_count: u8 = 0 as u8;
    let mut ser_soc_obj: *mut wlan_ser_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_psoc_obj);
    let mut status: u32 = 0 as u32;
    '__lbl_error: {
        ser_soc_obj = wlan_serialization_get_psoc_obj(psoc);
        status = (((16 as i32)) as u32);
        if (!(!(ser_soc_obj).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ser_soc_obj\0".as_ptr()) as *const u8), ((b"wlan_serialization_psoc_enable\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        pdev_count = wlan_psoc_get_pdev_count(psoc);
        (*(ser_soc_obj)).max_active_cmds = (((((8 as i32)).wrapping_add(((((pdev_count) as i32)).wrapping_mul((6 as i32)))))) as u8);
        wlan_minidump_log(((ser_soc_obj) as *mut core::ffi::c_void), (14112u64), ((psoc) as *mut core::ffi::c_void), (((50 as i32)) as u32), ((b"wlan_ser_psoc_obj\0".as_ptr()) as *const u8));
        __qdf_trace_noop((((76 as i32)) as u32), ((b"max_active_cmds %d\0".as_ptr()) as *const u8), (((*(ser_soc_obj)).max_active_cmds) as i32));
        (*(ser_soc_obj)).timers = ((__qdf_mem_malloc((((64u64)).wrapping_mul((((*(ser_soc_obj)).max_active_cmds) as u64))), ((b"wlan_serialization_psoc_enable\0".as_ptr()) as *const u8), (((89 as i32)) as u32))) as *mut wlan_serialization_timer);
        if (!(!((*(ser_soc_obj)).timers).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_error;
        }
        status = (0 as u32);
    } // label: error
    return status;
    0 as u32
}

// source line 113
unsafe extern "C" fn wlan_serialization_psoc_create_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut soc_ser_obj: *mut wlan_ser_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_psoc_obj);
    let mut status: u32 = 0 as u32;
    '__lbl_error: {
        status = (((2 as i32)) as u32);
        soc_ser_obj = ((__qdf_mem_malloc((14112u64), ((b"wlan_serialization_psoc_create_handler\0".as_ptr()) as *const u8), (((120 as i32)) as u32))) as *mut wlan_ser_psoc_obj);
        if (!(!(soc_ser_obj).is_null())) {
            break '__lbl_error;
        }
        status = wlan_objmgr_psoc_component_obj_attach(psoc, (((2 as i32)) as u32), ((soc_ser_obj) as *mut core::ffi::c_void), (0 as u32));
        if (((0 as u32)) != (status)) {
            __qdf_mem_free(((soc_ser_obj) as *mut core::ffi::c_void));
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Obj attach failed\0".as_ptr()) as *const u8), ((b"wlan_serialization_psoc_create_handler\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        wlan_serialization_create_lock((((&raw mut (*(soc_ser_obj)).timer_lock)) as *mut qdf_spinlock));
        __qdf_trace_noop((((76 as i32)) as u32), ((b"ser psoc obj created\0".as_ptr()) as *const u8));
        status = (0 as u32);
    } // label: error
    return status;
    0 as u32
}

// source line 148
unsafe extern "C" fn wlan_serialization_destroy_cmd_pool(mut pdev_queue: *mut wlan_serialization_pdev_queue) {
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    __qdf_trace_noop((((76 as i32)) as u32), ((b"Destroy cmd pool list %pK, size %d\0".as_ptr()) as *const u8), (((&raw mut (*(pdev_queue)).cmd_pool_list)) as *mut qdf_list_s), qdf_list_size((((&raw mut (*(pdev_queue)).cmd_pool_list)) as *mut qdf_list_s)));
    '__kf_loop_1: while (!(qdf_list_empty((((&raw mut (*(pdev_queue)).cmd_pool_list)) as *mut qdf_list_s)))) {
        qdf_list_remove_front((((&raw mut (*(pdev_queue)).cmd_pool_list)) as *mut qdf_list_s), (((&raw mut (node))) as *mut *mut list_head));
        __qdf_mem_free(((node) as *mut core::ffi::c_void));
    }
    qdf_list_destroy((((&raw mut (*(pdev_queue)).cmd_pool_list)) as *mut qdf_list_s));
}

// source line 182
unsafe extern "C" fn wlan_serialization_create_cmd_pool(mut pdev_queue: *mut wlan_serialization_pdev_queue, mut cmd_pool_size: u16) -> u32 {
    let mut cmd_list_ptr: *mut wlan_serialization_command_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command_list);
    let mut i: u16 = 0 as u16;
    let mut status: u32 = 0 as u32;
    '__lbl_error: {
        status = (((2 as i32)) as u32);
        qdf_list_create((((&raw mut (*(pdev_queue)).cmd_pool_list)) as *mut qdf_list_s), ((cmd_pool_size) as u32));
        {
            i = (0 as u16);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((cmd_pool_size) as i32)))) { break '__kf_loop_1; }
                cmd_list_ptr = ((__qdf_mem_malloc((88u64), ((b"wlan_serialization_create_cmd_pool\0".as_ptr()) as *const u8), (((193 as i32)) as u32))) as *mut wlan_serialization_command_list);
                if (!(!(cmd_list_ptr).is_null())) {
                    wlan_serialization_destroy_cmd_pool(pdev_queue);
                    break '__lbl_error;
                }
                qdf_mem_zero(((cmd_list_ptr) as *mut core::ffi::c_void), (((88u64)) as u32));
                qdf_list_insert_back((((&raw mut (*(pdev_queue)).cmd_pool_list)) as *mut qdf_list_s), (((&raw mut (*(cmd_list_ptr)).pdev_node)) as *mut list_head));
                (*(cmd_list_ptr)).cmd_in_use = (0 as u64);
            }
        }
        __qdf_trace_noop((((76 as i32)) as u32), ((b"Create cmd pool list %pK, size %d\0".as_ptr()) as *const u8), (((&raw mut (*(pdev_queue)).cmd_pool_list)) as *mut qdf_list_s), qdf_list_size((((&raw mut (*(pdev_queue)).cmd_pool_list)) as *mut qdf_list_s)));
        status = (0 as u32);
    } // label: error
    return status;
    0 as u32
}

// source line 228
unsafe extern "C" fn wlan_serialization_pdev_create_handler(mut pdev: *mut wlan_objmgr_pdev, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut ser_pdev_obj: *mut wlan_ser_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_pdev_obj);
    let mut pdev_queue: *mut wlan_serialization_pdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_pdev_queue);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    let mut index: u8 = 0 as u8;
    let mut free_index: u8 = 0 as u8;
    let mut max_active_cmds: u16 = 0 as u16;
    let mut max_pending_cmds: u16 = 0 as u16;
    let mut cmd_pool_size: u16 = 0 as u16;
    '__lbl_error: {
        '__lbl_error_free: {
            status = (((2 as i32)) as u32);
            ser_pdev_obj = ((__qdf_mem_malloc((208u64), ((b"wlan_serialization_pdev_create_handler\0".as_ptr()) as *const u8), (((242 as i32)) as u32))) as *mut wlan_ser_pdev_obj);
            if (!(!(ser_pdev_obj).is_null())) {
                break '__lbl_error;
            }
            {
                index = (0 as u8);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
                    if !(((((index) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
                    pdev_queue = (((((((&raw mut (*(ser_pdev_obj)).pdev_q)) as *mut wlan_serialization_pdev_queue)).wrapping_offset((index) as isize))) as *mut wlan_serialization_pdev_queue);
                    wlan_serialization_create_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
                    match ((((index) as i32)) as i128) {
                        0 => '__kf_sw_2: {
                            max_active_cmds = (((8 as i32)) as u16);
                            max_pending_cmds = (((24 as i32)) as u16);
                            cmd_pool_size = ((((((max_active_cmds) as i32)).wrapping_add(((max_pending_cmds) as i32)))) as u16);
                            break '__kf_sw_2;
                        },
                        1 => '__kf_sw_2: {
                            max_active_cmds = (((6 as i32)) as u16);
                            max_pending_cmds = (((104 as i32)) as u16);
                            cmd_pool_size = ((((((max_active_cmds) as i32)).wrapping_add(((max_pending_cmds) as i32)))) as u16);
                            __qdf_trace_noop((((76 as i32)) as u32), ((b"max_active_cmds %d max_pending_cmds %d\0".as_ptr()) as *const u8), ((max_active_cmds) as i32), ((max_pending_cmds) as i32));
                            break '__kf_sw_2;
                        },
                        _ => {}
                    }
                    qdf_list_create((((&raw mut (*(pdev_queue)).active_list)) as *mut qdf_list_s), ((max_active_cmds) as u32));
                    qdf_list_create((((&raw mut (*(pdev_queue)).pending_list)) as *mut qdf_list_s), ((max_pending_cmds) as u32));
                    status = wlan_serialization_create_cmd_pool(pdev_queue, cmd_pool_size);
                    if ((status) != ((0 as u32))) {
                        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Create cmd pool failed, status %d\0".as_ptr()) as *const u8), ((b"wlan_serialization_pdev_create_handler\0".as_ptr()) as *const u8), status);
                        break '__lbl_error_free;
                    }
                    qdf_mem_zero((((((&raw mut (*(pdev_queue)).vdev_active_cmd_bitmap)) as *mut u64)) as *mut core::ffi::c_void), (((8u64)) as u32));
                    (*(pdev_queue)).blocking_cmd_active = ((0 as i32)) != 0;
                    (*(pdev_queue)).blocking_cmd_waiting = (0 as u16);
                }
            }
            status = wlan_objmgr_pdev_component_obj_attach(pdev, (((2 as i32)) as u32), ((ser_pdev_obj) as *mut core::ffi::c_void), (0 as u32));
            if ((status) != ((0 as u32))) {
                qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Pdev obj attach failed, status %d\0".as_ptr()) as *const u8), ((b"wlan_serialization_pdev_create_handler\0".as_ptr()) as *const u8), status);
                break '__lbl_error_free;
            }
            psoc = wlan_pdev_get_psoc(pdev);
            wlan_minidump_log(((ser_pdev_obj) as *mut core::ffi::c_void), (208u64), ((psoc) as *mut core::ffi::c_void), (((55 as i32)) as u32), ((b"wlan_ser_pdev_obj\0".as_ptr()) as *const u8));
            return (0 as u32);
        } // label: error_free
        {
            free_index = (0 as u8);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = free_index; let __nv = (__old).wrapping_add(1); free_index = __nv; __old }; }
                if !(((((free_index) as i32)) <= (((index) as i32)))) { break '__kf_loop_3; }
                pdev_queue = (((((((&raw mut (*(ser_pdev_obj)).pdev_q)) as *mut wlan_serialization_pdev_queue)).wrapping_offset((free_index) as isize))) as *mut wlan_serialization_pdev_queue);
                wlan_serialization_destroy_cmd_pool(pdev_queue);
                qdf_list_destroy((((&raw mut (*(pdev_queue)).pending_list)) as *mut qdf_list_s));
                qdf_list_destroy((((&raw mut (*(pdev_queue)).active_list)) as *mut qdf_list_s));
                wlan_serialization_destroy_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
            }
        }
    } // label: error
    return status;
    0 as u32
}

// source line 325
unsafe extern "C" fn wlan_serialization_psoc_destroy_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut ser_soc_obj: *mut wlan_ser_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_psoc_obj);
    '__lbl_error: {
        status = (((5 as i32)) as u32);
        ser_soc_obj = wlan_serialization_get_psoc_obj(psoc);
        if (!(!(ser_soc_obj).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ser_soc_obj\0".as_ptr()) as *const u8), ((b"wlan_serialization_psoc_destroy_handler\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        status = wlan_objmgr_psoc_component_obj_detach(psoc, (((2 as i32)) as u32), ((ser_soc_obj) as *mut core::ffi::c_void));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ser psoc private obj detach failed\0".as_ptr()) as *const u8), ((b"wlan_serialization_psoc_destroy_handler\0".as_ptr()) as *const u8));
        }
        wlan_serialization_destroy_lock((((&raw mut (*(ser_soc_obj)).timer_lock)) as *mut qdf_spinlock));
        __qdf_trace_noop((((76 as i32)) as u32), ((b"ser psoc obj deleted with status %d\0".as_ptr()) as *const u8), status);
        wlan_minidump_remove(((ser_soc_obj) as *mut core::ffi::c_void), (14112u64), ((psoc) as *mut core::ffi::c_void), (((50 as i32)) as u32), ((b"wlan_ser_psoc_obj\0".as_ptr()) as *const u8));
        __qdf_mem_free(((ser_soc_obj) as *mut core::ffi::c_void));
    } // label: error
    return status;
    0 as u32
}

// source line 365
unsafe extern "C" fn wlan_serialization_pdev_destroy_handler(mut pdev: *mut wlan_objmgr_pdev, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut pdev_queue: *mut wlan_serialization_pdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_pdev_queue);
    let mut ser_pdev_obj: *mut wlan_ser_pdev_obj = wlan_serialization_get_pdev_obj(pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut index: u8 = 0 as u8;
    if (!(!(ser_pdev_obj).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ser_pdev_obj NULL\0".as_ptr()) as *const u8), ((b"wlan_serialization_pdev_destroy_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wlan_objmgr_pdev_component_obj_detach(pdev, (((2 as i32)) as u32), ((ser_pdev_obj) as *mut core::ffi::c_void));
    {
        index = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((((index) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            pdev_queue = (((((((&raw mut (*(ser_pdev_obj)).pdev_q)) as *mut wlan_serialization_pdev_queue)).wrapping_offset((index) as isize))) as *mut wlan_serialization_pdev_queue);
            wlan_serialization_destroy_pdev_list(pdev_queue);
            wlan_serialization_destroy_cmd_pool(pdev_queue);
            wlan_serialization_destroy_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
        }
    }
    psoc = wlan_pdev_get_psoc(pdev);
    wlan_minidump_remove(((ser_pdev_obj) as *mut core::ffi::c_void), (208u64), ((psoc) as *mut core::ffi::c_void), (((55 as i32)) as u32), ((b"wlan_ser_pdev_obj\0".as_ptr()) as *const u8));
    __qdf_mem_free(((ser_pdev_obj) as *mut core::ffi::c_void));
    return status;
}

// source line 413
unsafe extern "C" fn wlan_serialization_vdev_create_handler(mut vdev: *mut wlan_objmgr_vdev, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut ser_vdev_obj: *mut wlan_ser_vdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_vdev_obj);
    let mut vdev_q: *mut wlan_serialization_vdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_vdev_queue);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    let mut index: u8 = 0 as u8;
    let mut max_active_cmds: u8 = 0 as u8;
    let mut max_pending_cmds: u8 = 0 as u8;
    '__lbl_error: {
        status = (((2 as i32)) as u32);
        ser_vdev_obj = ((__qdf_mem_malloc((56u64), ((b"wlan_serialization_vdev_create_handler\0".as_ptr()) as *const u8), (((424 as i32)) as u32))) as *mut wlan_ser_vdev_obj);
        if (!(!(ser_vdev_obj).is_null())) {
            break '__lbl_error;
        }
        {
            index = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
                if !(((((index) as i32)) < ((1 as i32)))) { break '__kf_loop_1; }
                vdev_q = (((((((&raw mut (*(ser_vdev_obj)).vdev_q)) as *mut wlan_serialization_vdev_queue)).wrapping_offset((index) as isize))) as *mut wlan_serialization_vdev_queue);
                match ((((index) as i32)) as i128) {
                    0 => '__kf_sw_2: {
                        max_active_cmds = (((1 as i32)) as u8);
                        if ((((wlan_vdev_mlme_get_opmode(vdev)) == ((((1 as i32)) as u32)))) || (((wlan_vdev_mlme_get_opmode(vdev)) == ((((3 as i32)) as u32))))) {
                            max_pending_cmds = (((35 as i32)) as u8);
                        } else {
                            max_pending_cmds = (((4 as i32)) as u8);
                        }
                        __qdf_trace_noop((((76 as i32)) as u32), ((b"Vdev type %d max_pending_cmds %d\0".as_ptr()) as *const u8), wlan_vdev_mlme_get_opmode(vdev), ((max_pending_cmds) as i32));
                        break '__kf_sw_2;
                    },
                    _ => {}
                }
                qdf_list_create((((&raw mut (*(vdev_q)).active_list)) as *mut qdf_list_s), ((max_active_cmds) as u32));
                qdf_list_create((((&raw mut (*(vdev_q)).pending_list)) as *mut qdf_list_s), ((max_pending_cmds) as u32));
            }
        }
        status = wlan_objmgr_vdev_component_obj_attach(vdev, (((2 as i32)) as u32), ((ser_vdev_obj) as *mut core::ffi::c_void), (0 as u32));
        if ((status) != ((0 as u32))) {
            {
                index = (0 as u8);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
                    if !(((((index) as i32)) < ((1 as i32)))) { break '__kf_loop_3; }
                    vdev_q = (((((((&raw mut (*(ser_vdev_obj)).vdev_q)) as *mut wlan_serialization_vdev_queue)).wrapping_offset((index) as isize))) as *mut wlan_serialization_vdev_queue);
                    qdf_list_destroy((((&raw mut (*(vdev_q)).pending_list)) as *mut qdf_list_s));
                    qdf_list_destroy((((&raw mut (*(vdev_q)).active_list)) as *mut qdf_list_s));
                }
            }
            __qdf_mem_free(((ser_vdev_obj) as *mut core::ffi::c_void));
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: serialization vdev obj attach failed\0".as_ptr()) as *const u8), ((b"wlan_serialization_vdev_create_handler\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        psoc = wlan_vdev_get_psoc(vdev);
        wlan_minidump_log(((ser_vdev_obj) as *mut core::ffi::c_void), (56u64), ((psoc) as *mut core::ffi::c_void), (((59 as i32)) as u32), ((b"wlan_ser_vdev_obj\0".as_ptr()) as *const u8));
    } // label: error
    return status;
    0 as u32
}

// source line 488
unsafe extern "C" fn wlan_serialization_vdev_destroy_handler(mut vdev: *mut wlan_objmgr_vdev, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut vdev_q: *mut wlan_serialization_vdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_vdev_queue);
    let mut ser_vdev_obj: *mut wlan_ser_vdev_obj = wlan_serialization_get_vdev_obj(vdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut index: u8 = 0 as u8;
    if (!(!(ser_vdev_obj).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ser_vdev_obj NULL\0".as_ptr()) as *const u8), ((b"wlan_serialization_vdev_destroy_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wlan_objmgr_vdev_component_obj_detach(vdev, (((2 as i32)) as u32), ((ser_vdev_obj) as *mut core::ffi::c_void));
    wlan_serialization_cleanup_vdev_timers(vdev);
    {
        index = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((((index) as i32)) < ((1 as i32)))) { break '__kf_loop_1; }
            vdev_q = (((((((&raw mut (*(ser_vdev_obj)).vdev_q)) as *mut wlan_serialization_vdev_queue)).wrapping_offset((index) as isize))) as *mut wlan_serialization_vdev_queue);
            wlan_serialization_destroy_vdev_list((((&raw mut (*(vdev_q)).pending_list)) as *mut qdf_list_s));
            wlan_serialization_destroy_vdev_list((((&raw mut (*(vdev_q)).active_list)) as *mut qdf_list_s));
        }
    }
    psoc = wlan_vdev_get_psoc(vdev);
    wlan_minidump_remove(((ser_vdev_obj) as *mut core::ffi::c_void), (56u64), ((psoc) as *mut core::ffi::c_void), (((59 as i32)) as u32), ((b"wlan_ser_vdev_obj\0".as_ptr()) as *const u8));
    __qdf_mem_free(((ser_vdev_obj) as *mut core::ffi::c_void));
    return status;
}

// source line 524
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_init() -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_exit: {
        '__lbl_err_psoc_create: {
            '__lbl_err_psoc_delete: {
                '__lbl_err_pdev_create: {
                    '__lbl_err_pdev_delete: {
                        '__lbl_err_vdev_create: {
                            '__lbl_err_vdev_delete: {
                                status = (0 as u32);
                                status = wlan_objmgr_register_psoc_create_handler((((2 as i32)) as u32), Some(wlan_serialization_psoc_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                                if ((status) != ((0 as u32))) {
                                    qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to reg soc ser obj create handler\0".as_ptr()) as *const u8), ((b"wlan_serialization_init\0".as_ptr()) as *const u8));
                                    break '__lbl_err_psoc_create;
                                }
                                status = wlan_objmgr_register_psoc_destroy_handler((((2 as i32)) as u32), Some(wlan_serialization_psoc_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                                if ((status) != ((0 as u32))) {
                                    qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to reg soc ser obj delete handler\0".as_ptr()) as *const u8), ((b"wlan_serialization_init\0".as_ptr()) as *const u8));
                                    break '__lbl_err_psoc_delete;
                                }
                                status = wlan_objmgr_register_pdev_create_handler((((2 as i32)) as u32), Some(wlan_serialization_pdev_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                                if ((status) != ((0 as u32))) {
                                    qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to reg pdev ser obj create handler\0".as_ptr()) as *const u8), ((b"wlan_serialization_init\0".as_ptr()) as *const u8));
                                    break '__lbl_err_pdev_create;
                                }
                                status = wlan_objmgr_register_pdev_destroy_handler((((2 as i32)) as u32), Some(wlan_serialization_pdev_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                                if ((status) != ((0 as u32))) {
                                    qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to reg pdev ser obj delete handler\0".as_ptr()) as *const u8), ((b"wlan_serialization_init\0".as_ptr()) as *const u8));
                                    break '__lbl_err_pdev_delete;
                                }
                                status = wlan_objmgr_register_vdev_create_handler((((2 as i32)) as u32), Some(wlan_serialization_vdev_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                                if ((status) != ((0 as u32))) {
                                    qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to reg vdev ser obj create handler\0".as_ptr()) as *const u8), ((b"wlan_serialization_init\0".as_ptr()) as *const u8));
                                    break '__lbl_err_vdev_create;
                                }
                                status = wlan_objmgr_register_vdev_destroy_handler((((2 as i32)) as u32), Some(wlan_serialization_vdev_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                                if ((status) != ((0 as u32))) {
                                    qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to reg vdev ser obj delete handler\0".as_ptr()) as *const u8), ((b"wlan_serialization_init\0".as_ptr()) as *const u8));
                                    break '__lbl_err_vdev_delete;
                                }
                                status = (0 as u32);
                                break '__lbl_exit;
                            } // label: err_vdev_delete
                            wlan_objmgr_unregister_vdev_create_handler((((2 as i32)) as u32), Some(wlan_serialization_vdev_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        } // label: err_vdev_create
                        wlan_objmgr_unregister_pdev_destroy_handler((((2 as i32)) as u32), Some(wlan_serialization_pdev_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    } // label: err_pdev_delete
                    wlan_objmgr_unregister_pdev_create_handler((((2 as i32)) as u32), Some(wlan_serialization_pdev_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                } // label: err_pdev_create
                wlan_objmgr_unregister_psoc_destroy_handler((((2 as i32)) as u32), Some(wlan_serialization_psoc_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            } // label: err_psoc_delete
            wlan_objmgr_unregister_psoc_create_handler((((2 as i32)) as u32), Some(wlan_serialization_psoc_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        } // label: err_psoc_create
    } // label: exit
    return status;
    0 as u32
}

// source line 609
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_deinit() -> u32 {
    let mut status: u32 = 0 as u32;
    let mut ret_status: u32 = (0 as u32);
    status = wlan_objmgr_unregister_psoc_create_handler((((2 as i32)) as u32), Some(wlan_serialization_psoc_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unreg fail for psoc ser obj create notf:%d\0".as_ptr()) as *const u8), ((b"wlan_serialization_deinit\0".as_ptr()) as *const u8), status);
        ret_status = (((16 as i32)) as u32);
    }
    status = wlan_objmgr_unregister_psoc_destroy_handler((((2 as i32)) as u32), Some(wlan_serialization_psoc_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unreg fail for psoc ser obj destroy notf:%d\0".as_ptr()) as *const u8), ((b"wlan_serialization_deinit\0".as_ptr()) as *const u8), status);
        ret_status = (((16 as i32)) as u32);
    }
    status = wlan_objmgr_unregister_pdev_create_handler((((2 as i32)) as u32), Some(wlan_serialization_pdev_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unreg fail for pdev ser obj create notf:%d\0".as_ptr()) as *const u8), ((b"wlan_serialization_deinit\0".as_ptr()) as *const u8), status);
        ret_status = (((16 as i32)) as u32);
    }
    status = wlan_objmgr_unregister_pdev_destroy_handler((((2 as i32)) as u32), Some(wlan_serialization_pdev_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unreg fail for pdev ser destroy notf:%d\0".as_ptr()) as *const u8), ((b"wlan_serialization_deinit\0".as_ptr()) as *const u8), status);
        ret_status = (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((76 as i32)) as u32), ((b"deregistered callbacks with obj mgr successfully\0".as_ptr()) as *const u8));
    return ret_status;
}

