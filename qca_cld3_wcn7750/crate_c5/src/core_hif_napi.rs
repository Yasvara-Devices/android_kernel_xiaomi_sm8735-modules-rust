// ===========================================================================
// LAYER 1: Module Core Logic — hif_napi
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/hif_napi.c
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
    pub static mut napi_serialize_reqs: u64 = 0 as u64;
}
use __globals::napi_serialize_reqs;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_napi_create: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_napi_create ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_napi_destroy: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_napi_destroy ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_napi_event: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_napi_event ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_napi_enabled: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_napi_enabled ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_napi_created: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_napi_created ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_napi_schedule: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_napi_schedule ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_napi_poll: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_napi_poll ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_update_napi_max_poll_time: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_update_napi_max_poll_time ; .previous");

// source line 68
unsafe extern "C" fn hif_rxthread_napi_poll(mut napi: *mut napi_struct, mut budget: i32) -> i32 {
    qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: This napi_poll should not be polled as we don't schedule it\0".as_ptr()) as *const u8), ((b"hif_rxthread_napi_poll\0".as_ptr()) as *const u8));
    {
        {
        }
    }
    return (0 as i32);
}

// source line 83
#[inline(always)]
unsafe extern "C" fn hif_rx_thread_napi_get_netdev_ptr(mut napii: *mut qca_napi_info) -> *mut net_device {
    return (*(napii)).rx_thread_netdev;
}

// source line 89
#[inline(always)]
unsafe extern "C" fn hif_rx_thread_napi_set_netdev_ptr(mut napii: *mut qca_napi_info, mut nd: *mut net_device) {
    (*(napii)).rx_thread_netdev = nd;
}

// source line 114
unsafe extern "C" fn hif_init_rx_thread_napi(mut napii: *mut qca_napi_info) {
    let mut nd: *mut net_device = hif_rx_thread_napi_get_netdev_ptr(napii);
    qdf_net_if_create_dummy_if((((((&raw mut (nd))) as *mut *mut net_device)) as *mut *mut qdf_net_if));
    hif_rx_thread_napi_set_netdev_ptr(napii, nd);
    qdf_netif_napi_add(nd, (((&raw mut (*(napii)).rx_thread_napi)) as *mut napi_struct), Some(hif_rxthread_napi_poll), (64 as i32));
    qdf_napi_enable((((&raw mut (*(napii)).rx_thread_napi)) as *mut napi_struct));
}

// source line 131
unsafe extern "C" fn hif_deinit_rx_thread_napi(mut napii: *mut qca_napi_info) {
    let mut nd: *mut net_device = hif_rx_thread_napi_get_netdev_ptr(napii);
    qdf_napi_disable((((&raw mut (*(napii)).rx_thread_napi)) as *mut napi_struct));
    qdf_netif_napi_del((((&raw mut (*(napii)).rx_thread_napi)) as *mut napi_struct));
    qdf_net_if_destroy_dummy_if(((nd) as *mut qdf_net_if));
    hif_rx_thread_napi_set_netdev_ptr(napii, (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device));
}

// source line 158
#[inline(always)]
unsafe extern "C" fn hif_napi_get_dummy_netdev_ptr(mut napii: *mut qca_napi_info) -> *mut net_device {
    return (*(napii)).netdev;
}

// source line 164
#[inline(always)]
unsafe extern "C" fn hif_napi_set_dummy_netdev_ptr(mut napii: *mut qca_napi_info, mut nd: *mut net_device) {
    (*(napii)).netdev = nd;
}

// source line 203
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_napi_create(mut hif_ctx: *mut hif_opaque_softc, mut poll: Option<unsafe extern "C" fn(*mut napi_struct, i32) -> i32>, mut budget: i32, mut scale: i32, mut flags: u8) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut napid: *mut qca_napi_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qca_napi_data);
    let mut napii: *mut qca_napi_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qca_napi_info);
    let mut ce_state: *mut CE_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_state);
    let mut hif: *mut hif_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_softc);
    let mut rc: i32 = 0 as i32;
    let mut dummy_netdev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    '__lbl_hnc_err: {
        '__lbl_napii_free: {
            hif = ((hif_ctx) as *mut hif_softc);
            rc = (0 as i32);
            napid = (((&raw mut (*(hif)).napi_data)) as *mut qca_napi_data);
            if (((0 as u32)) == ((((*(napid)).state) & ((((1 as i32)) as u32))))) {
                memset(((napid) as *mut core::ffi::c_void), (0 as i32), (1704u64));
                qdf_spinlock_create((((&raw mut (*(napid)).lock)) as *mut qdf_spinlock), ((b"hif_napi_create\0".as_ptr()) as *const u8), (227 as i32));
                { let __lp = ((&raw mut (*(napid)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
                (*(napid)).flags = flags;
                rc = hif_napi_cpu_init(hif_ctx);
                if ((((rc) != ((0 as i32)))) && (((rc) != (((114 as i32)).wrapping_neg())))) {
                    qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAPI_initialization failed(rc=%d)\0".as_ptr()) as *const u8), ((b"hif_napi_create\0".as_ptr()) as *const u8), rc);
                    rc = (((*(napid)).ce_map) as i32);
                    break '__lbl_hnc_err;
                } else {
                    rc = (0 as i32);
                }
                __qdf_trace_noop((((61 as i32)) as u32), ((b"NAPI structures initialized, rc=%d\0".as_ptr()) as *const u8), rc);
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(hif)).ce_count))) { break '__kf_loop_1; }
                    ce_state = (((*((((&raw mut (*(hif)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize))) as *mut CE_state);
                    if ce_srng_based(hif) {
                        continue '__kf_loop_1;
                    }
                    if (!((*(ce_state)).htt_rx_data)) {
                        continue '__kf_loop_1;
                    }
                    napii = ((__qdf_mem_malloc((3392u64), ((b"hif_napi_create\0".as_ptr()) as *const u8), (((255 as i32)) as u32))) as *mut qca_napi_info);
                    (*((((&raw mut (*(napid)).napis)) as *mut *mut qca_napi_info)).wrapping_offset((i) as isize)) = napii;
                    if (!(!(napii).is_null())) {
                        rc = ((12 as i32)).wrapping_neg();
                        break '__lbl_napii_free;
                    }
                }
            }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(hif)).ce_count))) { break '__kf_loop_2; }
                    napii = (*((((&raw mut (*(napid)).napis)) as *mut *mut qca_napi_info)).wrapping_offset((i) as isize));
                    if (!(!(napii).is_null())) {
                        continue '__kf_loop_2;
                    }
                    memset(((napii) as *mut core::ffi::c_void), (0 as i32), (3392u64));
                    (*(napii)).scale = ((scale) as u8);
                    (*(napii)).id = ((((i).wrapping_add((1 as i32)))) as u8);
                    (*(napii)).hif_ctx = ((hif_ctx) as *mut core::ffi::c_void);
                    (*(napii)).irq = pld_get_irq((*((*(hif)).qdf_dev)).dev, i);
                    if (((*(napii)).irq) < ((0 as i32))) {
                        qdf_trace_msg((((61 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: bad IRQ value for CE %d: %d\0".as_ptr()) as *const u8), ((b"hif_napi_create\0".as_ptr()) as *const u8), i, (*(napii)).irq);
                    }
                    dummy_netdev = hif_napi_get_dummy_netdev_ptr(napii);
                    qdf_net_if_create_dummy_if((((((&raw mut (dummy_netdev))) as *mut *mut net_device)) as *mut *mut qdf_net_if));
                    hif_napi_set_dummy_netdev_ptr(napii, dummy_netdev);
                    qdf_netif_napi_add(dummy_netdev, (((&raw mut (*(napii)).napi)) as *mut napi_struct), poll, budget);
                    hif_init_rx_thread_napi(napii);
                    (*(napii)).lro_ctx = qdf_lro_init();
                    { let __lp = ((&raw mut (*(napid)).ce_map)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((i) as u32))) as u32))); *__lp = __nv; __nv };
                    __qdf_trace_noop((((61 as i32)) as u32), ((b"NAPI id %d created for pipe %d\0".as_ptr()) as *const u8), (((*(napii)).id) as i32), i);
                }
            }
            if (((!(ce_srng_based(hif)))) && ((((*(napid)).ce_map) == ((0 as u32))))) {
                qdf_trace_msg((((61 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: no napis created for copy engines\0".as_ptr()) as *const u8), ((b"hif_napi_create\0".as_ptr()) as *const u8));
                rc = ((14 as i32)).wrapping_neg();
                break '__lbl_napii_free;
            }
            return (((*(napid)).ce_map) as i32);
        } // label: napii_free
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(hif)).ce_count))) { break '__kf_loop_3; }
                napii = (*((((&raw mut (*(napid)).napis)) as *mut *mut qca_napi_info)).wrapping_offset((i) as isize));
                (*((((&raw mut (*(napid)).napis)) as *mut *mut qca_napi_info)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qca_napi_info);
                if !(napii).is_null() {
                    __qdf_mem_free(((napii) as *mut core::ffi::c_void));
                }
            }
        }
    } // label: hnc_err
    return rc;
    0 as i32
}

// source line 335
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_napi_rx_offld_flush_cb_register(mut hif_hdl: *mut hif_opaque_softc, mut offld_flush_handler: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>) {
    let mut i: i32 = 0 as i32;
    let mut ce_state: *mut CE_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_state);
    let mut scn: *mut hif_softc = ((hif_hdl) as *mut hif_softc);
    let mut napid: *mut qca_napi_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qca_napi_data);
    let mut napii: *mut qca_napi_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qca_napi_info);
    if (!(!(scn).is_null())) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hif_state NULL!\0".as_ptr()) as *const u8), ((b"hif_napi_rx_offld_flush_cb_register\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return;
    }
    napid = hif_napi_get_all(hif_hdl);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(scn)).ce_count))) { break '__kf_loop_1; }
            ce_state = (((*((((&raw mut (*(scn)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize))) as *mut CE_state);
            if ((!(ce_state).is_null()) && (((((*(ce_state)).htt_rx_data) as i32)) != 0)) {
                napii = (*((((&raw mut (*(napid)).napis)) as *mut *mut qca_napi_info)).wrapping_offset((i) as isize));
                (*(napii)).offld_flush_cb = offld_flush_handler;
                __qdf_trace_noop((((61 as i32)) as u32), ((b"Registering offload for ce_id %d NAPI callback for %d flush_cb %pK\0".as_ptr()) as *const u8), i, (((*(napii)).id) as i32), (*(napii)).offld_flush_cb);
            }
        }
    }
}

// source line 362
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_napi_rx_offld_flush_cb_deregister(mut hif_hdl: *mut hif_opaque_softc) {
    let mut i: i32 = 0 as i32;
    let mut ce_state: *mut CE_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_state);
    let mut scn: *mut hif_softc = ((hif_hdl) as *mut hif_softc);
    let mut napid: *mut qca_napi_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qca_napi_data);
    let mut napii: *mut qca_napi_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qca_napi_info);
    if (!(!(scn).is_null())) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hif_state NULL!\0".as_ptr()) as *const u8), ((b"hif_napi_rx_offld_flush_cb_deregister\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return;
    }
    napid = hif_napi_get_all(hif_hdl);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(scn)).ce_count))) { break '__kf_loop_1; }
            ce_state = (((*((((&raw mut (*(scn)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize))) as *mut CE_state);
            if ((!(ce_state).is_null()) && (((((*(ce_state)).htt_rx_data) as i32)) != 0)) {
                napii = (*((((&raw mut (*(napid)).napis)) as *mut *mut qca_napi_info)).wrapping_offset((i) as isize));
                __qdf_trace_noop((((61 as i32)) as u32), ((b"deRegistering offld for ce_id %d NAPI callback for %d flush_cb %pK\0".as_ptr()) as *const u8), i, (((*(napii)).id) as i32), (*(napii)).offld_flush_cb);
                (*(napii)).offld_flush_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
            }
        }
    }
}

// source line 408
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_napi_destroy(mut hif_ctx: *mut hif_opaque_softc, mut id: u8, mut force: i32) -> i32 {
    let mut ce: u8 = ((((((id) as i32)).wrapping_sub((1 as i32)))) as u8);
    let mut rc: i32 = (0 as i32);
    let mut hif: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    let mut dummy_nd: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    if (((0 as u32)) == (((((*(hif)).napi_data).state) & ((((1 as i32)) as u32))))) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAPI not initialized or entry %d not created\0".as_ptr()) as *const u8), ((b"hif_napi_destroy\0".as_ptr()) as *const u8), ((id) as i32));
        rc = ((22 as i32)).wrapping_neg();
    } else {
        if (((0 as u32)) == (((((*(hif)).napi_data).ce_map) & ((((((1 as i32)) << ((((ce) as i32)) as u32))) as u32))))) {
            qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAPI instance %d (pipe %d) not created\0".as_ptr()) as *const u8), ((b"hif_napi_destroy\0".as_ptr()) as *const u8), ((id) as i32), ((ce) as i32));
            if !((*((((&raw mut ((*(hif)).napi_data).napis)) as *mut *mut qca_napi_info)).wrapping_offset((ce) as isize))).is_null() {
                qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: memory allocated but ce_map not set %d (pipe %d)\0".as_ptr()) as *const u8), ((b"hif_napi_destroy\0".as_ptr()) as *const u8), ((id) as i32), ((ce) as i32));
            }
            rc = ((22 as i32)).wrapping_neg();
        } else {
            let mut napid: *mut qca_napi_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qca_napi_data);
            let mut napii: *mut qca_napi_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qca_napi_info);
            napid = (((&raw mut (*(hif)).napi_data)) as *mut qca_napi_data);
            napii = (*((((&raw mut (*(napid)).napis)) as *mut *mut qca_napi_info)).wrapping_offset((ce) as isize));
            if (!(!(napii).is_null())) {
                if ((((*(napid)).ce_map) & ((((((1 as i32)) << ((((ce) as i32)) as u32))) as u32)))) != 0 {
                    qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: napii & ce_map out of sync(ce %d)\0".as_ptr()) as *const u8), ((b"hif_napi_destroy\0".as_ptr()) as *const u8), ((ce) as i32));
                }
                return ((22 as i32)).wrapping_neg();
            }
            if ((((*(hif)).napi_data).state) == ((((2 as i32)) as u32))) {
                if (force) != 0 {
                    qdf_napi_disable((((&raw mut (*(napii)).napi)) as *mut napi_struct));
                    __qdf_trace_noop((((61 as i32)) as u32), ((b"NAPI entry %d force disabled\0".as_ptr()) as *const u8), ((id) as i32));
                } else {
                    qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Cannot destroy active NAPI %d\0".as_ptr()) as *const u8), ((b"hif_napi_destroy\0".as_ptr()) as *const u8), ((id) as i32));
                    rc = ((1 as i32)).wrapping_neg();
                }
            }
            if (((0 as i32)) == (rc)) {
                dummy_nd = hif_napi_get_dummy_netdev_ptr(napii);
                qdf_lro_deinit((*(napii)).lro_ctx);
                qdf_netif_napi_del((((&raw mut (*(napii)).napi)) as *mut napi_struct));
                hif_deinit_rx_thread_napi(napii);
                qdf_net_if_destroy_dummy_if(((dummy_nd) as *mut qdf_net_if));
                hif_napi_set_dummy_netdev_ptr(napii, (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device));
                { let __lp = ((&raw mut (*(napid)).ce_map)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((((ce) as i32)) as u32))))) as u32))); *__lp = __nv; __nv };
                (*((((&raw mut (*(napid)).napis)) as *mut *mut qca_napi_info)).wrapping_offset((ce) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qca_napi_info);
                (*(napii)).scale = (0 as u8);
                __qdf_mem_free(((napii) as *mut core::ffi::c_void));
                __qdf_trace_noop((((61 as i32)) as u32), ((b"NAPI %d destroyed\0".as_ptr()) as *const u8), ((id) as i32));
                if (((*(napid)).ce_map) == ((0 as u32))) {
                    rc = hif_napi_cpu_deinit(hif_ctx);
                    qdf_spinlock_destroy((((&raw mut (*(napid)).lock)) as *mut qdf_spinlock));
                    memset(((napid) as *mut core::ffi::c_void), (0 as i32), (1704u64));
                    __qdf_trace_noop((((61 as i32)) as u32), ((b"no NAPI instances. Zapped\0".as_ptr()) as *const u8));
                }
            }
        }
    }
    return rc;
}

// source line 518
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_napi_get_all(mut hif_ctx: *mut hif_opaque_softc) -> *mut qca_napi_data {
    let mut hif: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    return (((&raw mut (*(hif)).napi_data)) as *mut qca_napi_data);
}

// source line 525
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_get_dp_rx_napi(mut hif: *mut hif_opaque_softc, mut grp_id: u8) -> *mut napi_struct {
    let mut scn: *mut hif_softc = ((hif) as *mut hif_softc);
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    let mut hif_ext_group: *mut hif_exec_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_exec_context);
    let mut ctx: *mut hif_napi_exec_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_napi_exec_context);
    if core::hint::unlikely((!(!(hif).is_null()))) {
        if (!(!(hif).is_null())) {
        }
    }
    if core::hint::unlikely(((((grp_id) as u32)) >= ((*(hif_state)).hif_num_extgroup))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut napi_struct);
    }
    hif_ext_group = (*((((&raw mut (*(hif_state)).hif_ext_group)) as *mut *mut hif_exec_context)).wrapping_offset((grp_id) as isize));
    ctx = hif_exec_get_napi(hif_ext_group);
    return (((&raw mut (*(ctx)).napi)) as *mut napi_struct);
}

// source line 545
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_get_napi(mut napi_id: i32, mut napid: *mut qca_napi_data) -> *mut qca_napi_info {
    let mut id: i32 = ((napi_id).wrapping_sub((1 as i32)));
    return (*((((&raw mut (*(napid)).napis)) as *mut *mut qca_napi_info)).wrapping_offset((id) as isize));
}

// source line 596
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_napi_event(mut hif_ctx: *mut hif_opaque_softc, mut event: u32, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut prev_state: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut state_changed: bool = false;
    let mut napi: *mut napi_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut napi_struct);
    let mut hif: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    let mut napid: *mut qca_napi_data = (((&raw mut (*(hif)).napi_data)) as *mut qca_napi_data);
    let mut tput_mode: u32 = (0 as u32);
    let mut denylist_pending: u32 = (0 as u32);
    if ce_srng_based(hif) {
        return hif_exec_event(hif_ctx, event, data);
    }
    if (((((*(napid)).state) & ((((1 as i32)) as u32)))) == ((0 as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    qdf_spin_lock_bh((((&raw mut (*(napid)).lock)) as *mut qdf_spinlock), ((b"hif_napi_event\0".as_ptr()) as *const u8));
    prev_state = (*(napid)).state;
    match ((event) as i128) {
        1 | 2 | 3 => '__kf_sw_1: {
            {
                let mut on: i32 = ((((data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)))) as i32);
                __qdf_trace_noop((((61 as i32)) as u32), ((b"recved evnt: STATE_CMD %d; v = %d (state=0x%0x)\0".as_ptr()) as *const u8), event, on, prev_state);
                if (on) != 0 {
                    if (((prev_state) & ((((2 as i32)) as u32)))) != 0 {
                        __qdf_trace_noop((((61 as i32)) as u32), ((b"Duplicate NAPI conf ON msg\0".as_ptr()) as *const u8));
                    } else {
                        __qdf_trace_noop((((61 as i32)) as u32), ((b"Setting state to ON\0".as_ptr()) as *const u8));
                        { let __lp = ((&raw mut (*(napid)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
                    }
                } else {
                    if (((prev_state) & ((((2 as i32)) as u32)))) != 0 {
                        __qdf_trace_noop((((61 as i32)) as u32), ((b"Setting state to OFF\0".as_ptr()) as *const u8));
                        { let __lp = ((&raw mut (*(napid)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((2 as i32)))) as u32))); *__lp = __nv; __nv };
                    } else {
                        __qdf_trace_noop((((61 as i32)) as u32), ((b"Duplicate NAPI conf OFF msg\0".as_ptr()) as *const u8));
                    }
                }
                break '__kf_sw_1;
            }
        },
        4 => '__kf_sw_1: {
            {
                let mut cpu: i32 = ((((((data) as u64)) >> (((16 as i32)) as u32))) as i32);
                let mut val: i32 = ((((((data) as u64)) & ((((255 as i32)) as u64)))) as i32);
                if ((((((val) == ((1 as i32)))) && ((((*(napid)).napi_mode) == ((((2 as i32)) as u32)))))) && (((((*((((&raw mut (*(napid)).napi_cpu)) as *mut qca_napi_cpu)).wrapping_offset((cpu) as isize))).napis) != ((0 as u32))))) {
                    rc = hif_napi_cpu_migrate(napid, cpu, (0 as i32));
                    ((*((((&raw mut (*(napid)).napi_cpu)) as *mut qca_napi_cpu)).wrapping_offset((cpu) as isize))).napis = (0 as u32);
                }
                break '__kf_sw_1;
            }
        },
        5 => '__kf_sw_1: {
            {
                tput_mode = ((data) as u32);
                if ((tput_mode) == ((((1 as i32)) as u32))) {
                    denylist_pending = (((2 as i32)) as u32);
                } else {
                    rc = hif_napi_cpu_migrate(napid, ((1 as i32)).wrapping_neg(), ((1 as i32)).wrapping_neg());
                    denylist_pending = (((1 as i32)) as u32);
                }
                (*(napid)).napi_mode = tput_mode;
                break '__kf_sw_1;
            }
        },
        6 => '__kf_sw_1: {
            {
                let mut users: u64 = ((data) as u64);
                rc = hif_napi_cpu_migrate(napid, ((1 as i32)).wrapping_neg(), (1 as i32));
                if ((((users) == ((0 as u64)))) && (((rc) == ((0 as i32))))) {
                    denylist_pending = (((1 as i32)) as u32);
                }
                break '__kf_sw_1;
            }
        },
        7 => '__kf_sw_1: {
            {
                if (!(((*(napid)).user_cpu_affin_mask) != 0)) {
                    denylist_pending = (((2 as i32)) as u32);
                }
                (*(napid)).napi_mode = (0 as u32);
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            {
                qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unknown event: %d (data=0x%0lx)\0".as_ptr()) as *const u8), ((b"hif_napi_event\0".as_ptr()) as *const u8), event, ((data) as u64));
                break '__kf_sw_1;
            }
        },
    }
    match ((denylist_pending) as i128) {
        1 => '__kf_sw_2: {
            hif_napi_cpu_denylist(napid, (((2 as i32)) as u32));
            break '__kf_sw_2;
        },
        2 => '__kf_sw_2: {
            hif_napi_cpu_denylist(napid, (((1 as i32)) as u32));
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            break '__kf_sw_2;
        },
    }
    state_changed = ((prev_state) != ((*(napid)).state));
    qdf_spin_unlock_bh((((&raw mut (*(napid)).lock)) as *mut qdf_spinlock));
    if state_changed {
        if (((*(napid)).state) == ((((3 as i32)) as u32))) {
            rc = (1 as i32);
            {
                i = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((12 as i32)))) { break '__kf_loop_3; }
                    let mut napii: *mut qca_napi_info = (*((((&raw mut (*(napid)).napis)) as *mut *mut qca_napi_info)).wrapping_offset((i) as isize));
                    if !(napii).is_null() {
                        napi = (((&raw mut (*(napii)).napi)) as *mut napi_struct);
                        qdf_napi_enable(napi);
                    }
                }
            }
        } else {
            rc = (0 as i32);
            {
                i = (0 as i32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((12 as i32)))) { break '__kf_loop_4; }
                    let mut napii: *mut qca_napi_info = (*((((&raw mut (*(napid)).napis)) as *mut *mut qca_napi_info)).wrapping_offset((i) as isize));
                    if !(napii).is_null() {
                        napi = (((&raw mut (*(napii)).napi)) as *mut napi_struct);
                        qdf_napi_disable(napi);
                        qdf_dev_set_irq_affinity((((*(napii)).irq) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_cpu_mask));
                    }
                }
            }
        }
    } else {
        __qdf_trace_noop((((61 as i32)) as u32), ((b"no change in hif napi state (still %d)\0".as_ptr()) as *const u8), prev_state);
    }
    return rc;
}

// source line 803
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_napi_enabled(mut hif_ctx: *mut hif_opaque_softc, mut ce: i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut hif: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    if ((((1 as i32)).wrapping_neg()) == (ce)) {
        rc = ((((((*(hif)).napi_data).state) == ((((3 as i32)) as u32)))) as i32);
    } else {
        rc = ((((((((*(hif)).napi_data).state) == ((((3 as i32)) as u32)))) && ((((((*(hif)).napi_data).ce_map) & ((((((1 as i32)) << ((ce) as u32))) as u32)))) != 0))) as i32);
    }
    return rc;
}

// source line 824
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_napi_created(mut hif_ctx: *mut hif_opaque_softc, mut ce: i32) -> bool {
    let mut rc: i32 = 0 as i32;
    let mut hif: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    rc = ((((((*(hif)).napi_data).ce_map) & ((((((1 as i32)) << ((ce) as u32))) as u32)))) as i32);
    return (!((!((rc) != 0))));
}

// source line 843
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_napi_enable_irq(mut hif: *mut hif_opaque_softc, mut id: i32) {
    let mut scn: *mut hif_softc = ((hif) as *mut hif_softc);
    hif_irq_enable(scn, ((id).wrapping_sub((1 as i32))));
}

// source line 946
#[inline(always)]
unsafe extern "C" fn hif_napi_latency_profile_start(mut scn: *mut hif_softc, mut ce_id: i32) {
}

// source line 951
#[inline(always)]
unsafe extern "C" fn hif_napi_latency_profile_measure(mut napi_info: *mut qca_napi_info) {
}

// source line 1152
#[inline(always)]
unsafe extern "C" fn hif_napi_update_service_start_time(mut napi_info: *mut qca_napi_info) {
}

// source line 1157
#[inline(always)]
unsafe extern "C" fn hif_napi_fill_poll_time_histogram(mut napi_info: *mut qca_napi_info) {
}

// source line 1169
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_napi_schedule(mut hif_ctx: *mut hif_opaque_softc, mut ce_id: i32) -> bool {
    let mut cpu: i32 = (((*(((get_current()) as *mut thread_info))).cpu) as i32);
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    let mut napii: *mut qca_napi_info = (*((((&raw mut ((*(scn)).napi_data).napis)) as *mut *mut qca_napi_info)).wrapping_offset((ce_id) as isize));
    if core::hint::unlikely((!(!(napii).is_null()))) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scheduling unallocated napi (ce:%d)\0".as_ptr()) as *const u8), ((b"hif_napi_schedule\0".as_ptr()) as *const u8), ce_id);
        qdf_atomic_dec((((&raw mut (*(scn)).active_tasklet_cnt)) as *mut atomic_t));
        return ((0 as i32)) != 0;
    }
    if (qdf_atomic_test_bit((0 as i32), (((((&raw mut ((*(napii)).napi).state)) as *mut u64)) as *mut u64))) != 0 {
        qdf_atomic_dec((((&raw mut (*(scn)).active_tasklet_cnt)) as *mut atomic_t));
        return ((0 as i32)) != 0;
    }
    hif_record_ce_desc_event(scn, ce_id, (((23 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_desc), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as i32), (0 as i32));
    { let __lp = ((&raw mut ((*((((&raw mut (*(napii)).stats)) as *mut qca_napi_stat)).wrapping_offset((cpu) as isize))).napi_schedules)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    hif_napi_latency_profile_start(scn, ce_id);
    napi_schedule((((&raw mut (*(napii)).napi)) as *mut napi_struct));
    return ((1 as i32)) != 0;
}

// source line 1208
#[inline(always)]
unsafe extern "C" fn hif_napi_correct_cpu(mut napi_info: *mut qca_napi_info) -> bool {
    let mut right_cpu: bool = ((1 as i32)) != 0;
    let mut rc: i32 = (0 as i32);
    let mut cpu: i32 = 0 as i32;
    let mut napid: *mut qca_napi_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qca_napi_data);
    let mut ret: u32 = 0 as u32;
    napid = hif_napi_get_all((((*(napi_info)).hif_ctx) as *mut hif_opaque_softc));
    if ((((((*(napid)).flags) as u64)) & ((2 as u64)))) != 0 {
        cpu = qdf_get_cpu();
        if core::hint::unlikely(((((hif_napi_cpu_denylist(napid, (0 as u32))) > ((0 as i32)))) && (((cpu) != ((((*(napi_info)).cpu) as i32)))))) {
            right_cpu = ((0 as i32)) != 0;
            (*((((&raw mut ((*(napi_info)).cpumask).bits)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = (((((1 as i32)) << (((((*(napi_info)).cpu) as i32)) as u32))) as u64);
            qdf_dev_modify_irq_status((((*(napi_info)).irq) as u32), (((8192 as i32)) as u64), (0 as u64));
            ret = qdf_dev_set_irq_affinity((((*(napi_info)).irq) as u32), (((((&raw mut (*(napi_info)).cpumask)) as *mut cpumask)) as *mut qdf_cpu_mask));
            rc = qdf_status_to_os_return(ret);
            qdf_dev_modify_irq_status((((*(napi_info)).irq) as u32), (0 as u64), (((8192 as i32)) as u64));
            if (rc) != 0 {
                qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Setting irq affinity hint: %d\0".as_ptr()) as *const u8), ((b"hif_napi_correct_cpu\0".as_ptr()) as *const u8), rc);
            } else {
                { let __lp = ((&raw mut ((*((((&raw mut (*(napi_info)).stats)) as *mut qca_napi_stat)).wrapping_offset((cpu) as isize))).cpu_corrected)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
        }
    }
    return right_cpu;
}

// source line 1254
unsafe extern "C" fn hif_napi_offld_flush_cb(mut napi_info: *mut qca_napi_info) {
    if ((*(napi_info)).offld_flush_cb).is_some() {
        (((*(napi_info)).offld_flush_cb).unwrap_unchecked())(((napi_info) as *mut core::ffi::c_void));
    }
}

// source line 1287
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_napi_poll(mut hif_ctx: *mut hif_opaque_softc, mut napi: *mut napi_struct, mut budget: i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut normalized: i32 = 0 as i32;
    let mut bucket: i32 = 0 as i32;
    let mut cpu: i32 = 0 as i32;
    let mut poll_on_right_cpu: bool = false;
    let mut hif: *mut hif_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_softc);
    let mut napi_info: *mut qca_napi_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qca_napi_info);
    let mut ce_state: *mut CE_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_state);
    '__lbl_out: {
        rc = (0 as i32);
        normalized = (0 as i32);
        cpu = (((*(((get_current()) as *mut thread_info))).cpu) as i32);
        hif = ((hif_ctx) as *mut hif_softc);
        ce_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_state);
        if core::hint::unlikely((!(!(hif).is_null()))) {
            qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hif context is NULL\0".as_ptr()) as *const u8), ((b"hif_napi_poll\0".as_ptr()) as *const u8));
            {
                {
                }
            }
            break '__lbl_out;
        }
        napi_info = { {
}
(((((((napi) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qca_napi_info) };
        hif_napi_update_service_start_time(napi_info);
        hif_napi_latency_profile_measure(napi_info);
        { let __lp = ((&raw mut ((*((((&raw mut (*(napi_info)).stats)) as *mut qca_napi_stat)).wrapping_offset((cpu) as isize))).napi_polls)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        hif_record_ce_desc_event(hif, (((((*(napi_info)).id) as i32)).wrapping_sub((1 as i32))), (((24 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_desc), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), cpu, (0 as i32));
        rc = ce_per_engine_service(hif, (((((((*(napi_info)).id) as i32)).wrapping_sub((1 as i32)))) as u32));
        hif_napi_offld_flush_cb(napi_info);
        if (rc) != 0 {
            { let __lp = ((&raw mut ((*((((&raw mut (*(napi_info)).stats)) as *mut qca_napi_stat)).wrapping_offset((cpu) as isize))).napi_workdone)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((rc) as u32)); *__lp = __nv; __nv };
            normalized = { let __a: i32 = rc; let __b: i32 = (((*(napi_info)).scale) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
            if ((normalized) == ((0 as i32))) {
                { let __old = normalized; let __nv = (__old).wrapping_add(1); normalized = __nv; __old };
            }
            bucket = { let __a: i32 = ((normalized).wrapping_sub((1 as i32))); let __b: i32 = (16 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
            if ((bucket) >= ((4 as i32))) {
                bucket = (3 as i32);
                qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Bad bucket#(%d) > QCA_NAPI_NUM_BUCKETS(%d) normalized %d, napi budget %d\0".as_ptr()) as *const u8), ((b"hif_napi_poll\0".as_ptr()) as *const u8), bucket, (4 as i32), normalized, (64 as i32));
            }
            { let __lp = ((((((&raw mut ((*((((&raw mut (*(napi_info)).stats)) as *mut qca_napi_stat)).wrapping_offset((cpu) as isize))).napi_budget_uses)) as *mut u32)).wrapping_offset((bucket) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } else {
        }
        ce_state = (((*((((&raw mut (*(hif)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset(((((((*(napi_info)).id) as i32)).wrapping_sub((1 as i32)))) as isize))) as *mut CE_state);
        poll_on_right_cpu = hif_napi_correct_cpu(napi_info);
        if ((!(ce_state).is_null()) && ((((((!(ce_check_rx_pending(ce_state)))) || ((((0 as i32)) == (rc))))) || ((!(poll_on_right_cpu)))))) {
            { let __lp = ((&raw mut ((*((((&raw mut (*(napi_info)).stats)) as *mut qca_napi_stat)).wrapping_offset((cpu) as isize))).napi_completes)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            hif_record_ce_desc_event(hif, (((*(ce_state)).id) as i32), (((25 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_desc), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as i32), (0 as i32));
            if ((normalized) >= (budget)) {
                normalized = ((budget).wrapping_sub((1 as i32)));
            }
            napi_complete(napi);
            hif_napi_enable_irq(hif_ctx, (((*(napi_info)).id) as i32));
            qdf_atomic_dec((((&raw mut (*(hif)).active_tasklet_cnt)) as *mut atomic_t));
        } else {
            normalized = budget;
        }
        hif_record_ce_desc_event(hif, (((((*(napi_info)).id) as i32)).wrapping_sub((1 as i32))), (((26 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_desc), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), normalized, (0 as i32));
        hif_napi_fill_poll_time_histogram(napi_info);
        return normalized;
    } // label: out
    return rc;
    0 as i32
}

// source line 1404
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_update_napi_max_poll_time(mut ce_state: *mut CE_state, mut ce_id: i32, mut cpu_id: i32) {
    let mut hif: *mut hif_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_softc);
    let mut napi_info: *mut qca_napi_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qca_napi_info);
    let mut napi_poll_time: u64 = ((qdf_time_sched_clock()).wrapping_sub((*(ce_state)).ce_service_start_time));
    hif = (*(ce_state)).scn;
    napi_info = (*((((&raw mut ((*(hif)).napi_data).napis)) as *mut *mut qca_napi_info)).wrapping_offset((ce_id) as isize));
    if ((napi_poll_time) > (((*((((&raw mut (*(napi_info)).stats)) as *mut qca_napi_stat)).wrapping_offset((cpu_id) as isize))).napi_max_poll_time)) {
        ((*((((&raw mut (*(napi_info)).stats)) as *mut qca_napi_stat)).wrapping_offset((cpu_id) as isize))).napi_max_poll_time = napi_poll_time;
    }
}

// source line 1430
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_napi_update_yield_stats(mut ce_state: *mut CE_state, mut time_limit_reached: bool, mut rxpkt_thresh_reached: bool) {
    let mut hif: *mut hif_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_softc);
    let mut napi_data: *mut qca_napi_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qca_napi_data);
    let mut ce_id: i32 = (0 as i32);
    let mut cpu_id: i32 = (0 as i32);
    if core::hint::unlikely((!(!(ce_state).is_null()))) {
        {
            if (!(!(ce_state).is_null())) {
            }
        }
        return;
    }
    hif = (*(ce_state)).scn;
    if core::hint::unlikely((!(!(hif).is_null()))) {
        {
            if (!(!(hif).is_null())) {
            }
        }
        return;
    }
    napi_data = (((&raw mut (*(hif)).napi_data)) as *mut qca_napi_data);
    if core::hint::unlikely((!(!(napi_data).is_null()))) {
        {
            if (!(!(napi_data).is_null())) {
            }
        }
        return;
    }
    ce_id = (((*(ce_state)).id) as i32);
    cpu_id = qdf_get_cpu();
    if core::hint::unlikely((!(!((*((((&raw mut (*(napi_data)).napis)) as *mut *mut qca_napi_info)).wrapping_offset((ce_id) as isize))).is_null()))) {
        return;
    }
    if time_limit_reached {
        { let __lp = ((&raw mut ((*((((&raw mut (*((*((((&raw mut (*(napi_data)).napis)) as *mut *mut qca_napi_info)).wrapping_offset((ce_id) as isize)))).stats)) as *mut qca_napi_stat)).wrapping_offset((cpu_id) as isize))).time_limit_reached)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        { let __lp = ((&raw mut ((*((((&raw mut (*((*((((&raw mut (*(napi_data)).napis)) as *mut *mut qca_napi_info)).wrapping_offset((ce_id) as isize)))).stats)) as *mut qca_napi_stat)).wrapping_offset((cpu_id) as isize))).rxpkt_thresh_reached)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    hif_update_napi_max_poll_time(ce_state, ce_id, cpu_id);
}

// source line 1482
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_napi_stats(mut napid: *mut qca_napi_data) {
    let mut i: i32 = 0 as i32;
    let mut cpu: *mut qca_napi_cpu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qca_napi_cpu);
    if (!(!(napid).is_null())) {
        __qdf_trace_noop((((56 as i32)) as u32), ((b"%s: napiid struct is null\0".as_ptr()) as *const u8), ((b"hif_napi_stats\0".as_ptr()) as *const u8));
        return;
    }
    cpu = (((&raw mut (*(napid)).napi_cpu)) as *mut qca_napi_cpu);
    __qdf_trace_noop((((56 as i32)) as u32), ((b"NAPI CPU TABLE\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((56 as i32)) as u32), ((b"lilclhead=%d, bigclhead=%d\0".as_ptr()) as *const u8), (*(napid)).lilcl_head, (*(napid)).bigcl_head);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((32 as i32)))) { break '__kf_loop_1; }
            __qdf_trace_noop((((56 as i32)) as u32), ((b"CPU[%02d]: state:%d crid=%02d clid=%02d crmk:0x%0lx thmk:0x%0lx frq:%d napi = 0x%08x lnk:%d\0".as_ptr()) as *const u8), i, ((*(cpu).wrapping_offset((i) as isize))).state, ((*(cpu).wrapping_offset((i) as isize))).core_id, ((*(cpu).wrapping_offset((i) as isize))).cluster_id, (*((((&raw mut (((*(cpu).wrapping_offset((i) as isize))).core_mask).bits)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (((*(cpu).wrapping_offset((i) as isize))).thread_mask).bits)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)), ((*(cpu).wrapping_offset((i) as isize))).max_freq, ((*(cpu).wrapping_offset((i) as isize))).napis, ((*(cpu).wrapping_offset((i) as isize))).cluster_nxt);
        }
    }
}

// source line 1517
unsafe extern "C" fn hnc_dump_cpus(mut napid: *mut qca_napi_data) {
}

// source line 1543
unsafe extern "C" fn hnc_link_clusters(mut napid: *mut qca_napi_data) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut it: i32 = (0 as i32);
    let mut cl_done: u32 = (0 as u32);
    let mut cl: i32 = 0 as i32;
    let mut curcl: i32 = 0 as i32;
    let mut curclhead: i32 = (0 as i32);
    let mut more: i32 = 0 as i32;
    let mut lilfrq: u32 = (((((2147483647 as u32)) as i32)) as u32);
    let mut bigfrq: u32 = (0 as u32);
    let mut clfrq: u32 = (0 as u32);
    let mut prev: i32 = (0 as i32);
    let mut cpus: *mut qca_napi_cpu = (((&raw mut (*(napid)).napi_cpu)) as *mut qca_napi_cpu);
    (*(napid)).lilcl_head = { let __lp = ((&raw mut (*(napid)).bigcl_head)) as *mut i32; let __v: i32 = ((1 as i32)).wrapping_neg(); *__lp = __v; __v };
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            more = (0 as i32);
            { let __old = it; let __nv = (__old).wrapping_add(1); it = __nv; __old };
            curcl = ((1 as i32)).wrapping_neg();
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((32 as i32)))) { break '__kf_loop_2; }
                    cl = ((*(cpus).wrapping_offset((i) as isize))).cluster_id;
                    if ((((cl) < ((0 as i32)))) || (((cl) > ((1 as i32))))) {
                        continue '__kf_loop_2;
                    }
                    if ((cpumask_weight((((((&raw mut ((*(cpus).wrapping_offset((i) as isize))).core_mask)) as *mut cpumask)) as *const cpumask))) == ((0 as u32))) {
                        continue '__kf_loop_2;
                    }
                    if (((cl_done) & ((((((1 as i32)) << ((cl) as u32))) as u32)))) != 0 {
                        continue '__kf_loop_2;
                    } else {
                        if ((more) == ((0 as i32))) {
                            more = (1 as i32);
                            curcl = cl;
                            curclhead = i;
                            clfrq = ((*(cpus).wrapping_offset((i) as isize))).max_freq;
                            prev = ((1 as i32)).wrapping_neg();
                        }
                        if ((((curcl) >= ((0 as i32)))) && (((curcl) != (cl)))) {
                            continue '__kf_loop_2;
                        }
                        if ((((*(cpus).wrapping_offset((i) as isize))).max_freq) != (clfrq)) {
                        }
                        if ((clfrq) >= (bigfrq)) {
                            bigfrq = clfrq;
                            (*(napid)).bigcl_head = curclhead;
                        }
                        if ((clfrq) < (lilfrq)) {
                            lilfrq = clfrq;
                            (*(napid)).lilcl_head = curclhead;
                        }
                        if ((prev) != (((1 as i32)).wrapping_neg())) {
                            ((*(cpus).wrapping_offset((prev) as isize))).cluster_nxt = i;
                        }
                        prev = i;
                    }
                }
            }
            if ((curcl) >= ((0 as i32))) {
                { let __old = cl_done; let __nv = (__old | ((((((1 as i32)) << ((curcl) as u32))) as u32))); cl_done = __nv; __nv };
            }
        }
        if !((more) != 0) { break '__kf_loop_1; }
    }
    if core::hint::unlikely((((((*(napid)).lilcl_head) < ((0 as i32)))) && ((((*(napid)).bigcl_head) < ((0 as i32)))))) {
        rc = ((14 as i32)).wrapping_neg();
    }
    hnc_dump_cpus(napid);
    return rc;
}

// source line 1636
unsafe extern "C" fn hnc_cpu_online_cb(mut context: *mut core::ffi::c_void, mut cpu: u32) {
    let mut hif: *mut hif_softc = ((context) as *mut hif_softc);
    let mut napid: *mut qca_napi_data = (((&raw mut (*(hif)).napi_data)) as *mut qca_napi_data);
    if ((cpu) >= ((((32 as i32)) as u32))) {
        return;
    }
    ((*((((&raw mut (*(napid)).napi_cpu)) as *mut qca_napi_cpu)).wrapping_offset((cpu) as isize))).state = (((2 as i32)) as u32);
}

// source line 1663
unsafe extern "C" fn hnc_cpu_before_offline_cb(mut context: *mut core::ffi::c_void, mut cpu: u32) {
    let mut hif: *mut hif_softc = ((context) as *mut hif_softc);
    let mut napid: *mut qca_napi_data = (((&raw mut (*(hif)).napi_data)) as *mut qca_napi_data);
    if ((cpu) >= ((((32 as i32)) as u32))) {
        return;
    }
    ((*((((&raw mut (*(napid)).napi_cpu)) as *mut qca_napi_cpu)).wrapping_offset((cpu) as isize))).state = (((1 as i32)) as u32);
    hif_napi_event(((hif) as *mut hif_opaque_softc), (((4 as i32)) as u32), ((((((((cpu) as u64)) << (((16 as i32)) as u32))) | (((((*((((&raw mut (*(napid)).napi_cpu)) as *mut qca_napi_cpu)).wrapping_offset((cpu) as isize))).state) as u64)))) as *mut core::ffi::c_void));
}

// source line 1691
unsafe extern "C" fn hnc_hotplug_register(mut hif_sc: *mut hif_softc) -> i32 {
    let mut status: u32 = 0 as u32;
    status = qdf_cpuhp_register((((&raw mut ((*(hif_sc)).napi_data).cpuhp_handler)) as *mut *mut qdf_cpuhp_handler), ((hif_sc) as *mut core::ffi::c_void), Some(hnc_cpu_online_cb), Some(hnc_cpu_before_offline_cb));
    return qdf_status_to_os_return(status);
}

// source line 1707
unsafe extern "C" fn hnc_hotplug_unregister(mut hif_sc: *mut hif_softc) {
    if !(((*(hif_sc)).napi_data).cpuhp_handler).is_null() {
        qdf_cpuhp_unregister((((&raw mut ((*(hif_sc)).napi_data).cpuhp_handler)) as *mut *mut qdf_cpuhp_handler));
    }
}

// source line 1729
unsafe extern "C" fn hnc_tput_hook(mut install: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    return rc;
}

// source line 1746
#[inline(always)]
unsafe extern "C" fn record_sibling_cpumask(mut cpus: *mut qca_napi_cpu, mut i: i32) {
    cpumask_copy((((&raw mut ((*(cpus).wrapping_offset((i) as isize))).thread_mask)) as *mut cpumask), (((((&raw mut ((*((((&raw mut (cpu_topology))) as *mut cpu_topology)).wrapping_offset((i) as isize))).thread_sibling)) as *mut cpumask)) as *const cpumask));
}

// source line 1771
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_napi_cpu_init(mut hif: *mut hif_opaque_softc) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut napid: *mut qca_napi_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qca_napi_data);
    let mut cpus: *mut qca_napi_cpu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qca_napi_cpu);
    '__lbl_lab_rss_init: {
        '__lbl_lab_err_topology: {
            '__lbl_lab_err_hotplug: {
                rc = (0 as i32);
                napid = (((&raw mut (*(((hif) as *mut hif_softc))).napi_data)) as *mut qca_napi_data);
                cpus = (((&raw mut (*(napid)).napi_cpu)) as *mut qca_napi_cpu);
                if ((((*(cpus).wrapping_offset(((0 as i32)) as isize))).state) != ((0 as u32))) {
                    rc = ((114 as i32)).wrapping_neg();
                    break '__lbl_lab_rss_init;
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !({ { let __v: i32 = ((find_next_bit((((&raw const (*((((((&raw mut (__cpu_possible_mask))) as *mut cpumask)) as *const cpumask))).bits)) as *const u64), (((((32 as i32)) as u32)) as u64), ((i) as u64))) as i32); i = __v; __v }; ((((i) as u32)) < ((((32 as i32)) as u32))) }) { break '__kf_loop_1; }
                        ((*(cpus).wrapping_offset((i) as isize))).state = (((if (((cpumask_test_cpu(i, (((((&raw mut (__cpu_online_mask))) as *mut cpumask)) as *const cpumask))) as i32)) != 0 { (2 as i32) } else { (1 as i32) })) as u32);
                        ((*(cpus).wrapping_offset((i) as isize))).core_id = ((*((((&raw mut (cpu_topology))) as *mut cpu_topology)).wrapping_offset((i) as isize))).core_id;
                        ((*(cpus).wrapping_offset((i) as isize))).cluster_id = ((*((((&raw mut (cpu_topology))) as *mut cpu_topology)).wrapping_offset((i) as isize))).package_id;
                        cpumask_copy((((&raw mut ((*(cpus).wrapping_offset((i) as isize))).core_mask)) as *mut cpumask), (((((&raw mut ((*((((&raw mut (cpu_topology))) as *mut cpu_topology)).wrapping_offset((i) as isize))).core_sibling)) as *mut cpumask)) as *const cpumask));
                        record_sibling_cpumask(cpus, i);
                        ((*(cpus).wrapping_offset((i) as isize))).max_freq = cpufreq_quick_get_max(((i) as u32));
                        ((*(cpus).wrapping_offset((i) as isize))).napis = (0 as u32);
                        ((*(cpus).wrapping_offset((i) as isize))).cluster_nxt = ((1 as i32)).wrapping_neg();
                    }
                }
                rc = hnc_link_clusters(napid);
                if (((0 as i32)) != (rc)) {
                    break '__lbl_lab_err_topology;
                }
                rc = hnc_hotplug_register(((hif) as *mut hif_softc));
                if (((0 as i32)) != (rc)) {
                    break '__lbl_lab_err_hotplug;
                }
                rc = hnc_tput_hook((1 as i32));
                if (((0 as i32)) == (rc)) {
                    break '__lbl_lab_rss_init;
                }
            } // label: lab_err_hotplug
            hnc_tput_hook((0 as i32));
            hnc_hotplug_unregister(((hif) as *mut hif_softc));
        } // label: lab_err_topology
        memset((((((&raw mut (*(napid)).napi_cpu)) as *mut qca_napi_cpu)) as *mut core::ffi::c_void), (0 as i32), (1536 as u64));
    } // label: lab_rss_init
    return rc;
    0 as i32
}

// source line 1835
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_napi_cpu_deinit(mut hif: *mut hif_opaque_softc) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut napid: *mut qca_napi_data = (((&raw mut (*(((hif) as *mut hif_softc))).napi_data)) as *mut qca_napi_data);
    rc = hnc_tput_hook((0 as i32));
    hnc_hotplug_unregister(((hif) as *mut hif_softc));
    memset((((((&raw mut (*(napid)).napi_cpu)) as *mut qca_napi_cpu)) as *mut core::ffi::c_void), (0 as i32), (1536 as u64));
    return rc;
}

// source line 1869
unsafe extern "C" fn hncm_migrate_to(mut napid: *mut qca_napi_data, mut napi_ce: i32, mut didx: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut status: u32 = 0 as u32;
    if (!(!((*((((&raw mut (*(napid)).napis)) as *mut *mut qca_napi_info)).wrapping_offset((napi_ce) as isize))).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut ((*((*((((&raw mut (*(napid)).napis)) as *mut *mut qca_napi_info)).wrapping_offset((napi_ce) as isize)))).cpumask).bits)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = (((((1 as i32)) << ((didx) as u32))) as u64);
    qdf_dev_modify_irq_status((((*((*((((&raw mut (*(napid)).napis)) as *mut *mut qca_napi_info)).wrapping_offset((napi_ce) as isize)))).irq) as u32), (((8192 as i32)) as u64), (0 as u64));
    status = qdf_dev_set_irq_affinity((((*((*((((&raw mut (*(napid)).napis)) as *mut *mut qca_napi_info)).wrapping_offset((napi_ce) as isize)))).irq) as u32), (((((&raw mut (*((*((((&raw mut (*(napid)).napis)) as *mut *mut qca_napi_info)).wrapping_offset((napi_ce) as isize)))).cpumask)) as *mut cpumask)) as *mut qdf_cpu_mask));
    rc = qdf_status_to_os_return(status);
    { let __lp = ((&raw mut ((*((((&raw mut (*(napid)).napi_cpu)) as *mut qca_napi_cpu)).wrapping_offset(((*((*((((&raw mut (*(napid)).napis)) as *mut *mut qca_napi_info)).wrapping_offset((napi_ce) as isize)))).cpu) as isize))).napis)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((napi_ce) as u32))))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((*((((&raw mut (*(napid)).napi_cpu)) as *mut qca_napi_cpu)).wrapping_offset((didx) as isize))).napis)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((napi_ce) as u32))) as u32))); *__lp = __nv; __nv };
    (*((*((((&raw mut (*(napid)).napis)) as *mut *mut qca_napi_info)).wrapping_offset((napi_ce) as isize)))).cpu = ((didx) as u8);
    return rc;
}

// source line 1914
unsafe extern "C" fn hncm_dest_cpu(mut napid: *mut qca_napi_data, mut act: i32) -> i32 {
    let mut destidx: i32 = 0 as i32;
    let mut head: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut smallest: i32 = 0 as i32;
    let mut smallidx: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                destidx = ((1 as i32)).wrapping_neg();
                if ((act) == ((0 as i32))) {
                    if (((*(napid)).napi_mode) == ((((1 as i32)) as u32))) {
                        act = (1 as i32);
                    } else {
                        act = ((1 as i32)).wrapping_neg();
                    }
                }
                if (!(((act) == ((1 as i32))))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                head = { let __v: i32 = (*(napid)).lilcl_head; i = __v; __v };
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: retry_collapse
            1 => {
                '__kf_loop_1: while ((i) >= ((0 as i32))) {
                    if ((((*((((&raw mut (*(napid)).napi_cpu)) as *mut qca_napi_cpu)).wrapping_offset((i) as isize))).state) == ((((2 as i32)) as u32))) {
                        destidx = i;
                        break '__kf_loop_1;
                    }
                    i = ((*((((&raw mut (*(napid)).napi_cpu)) as *mut qca_napi_cpu)).wrapping_offset((i) as isize))).cluster_nxt;
                }
                if ((((destidx) < ((0 as i32)))) && (((head) == ((*(napid)).lilcl_head)))) {
                    head = { let __v: i32 = (*(napid)).bigcl_head; i = __v; __v };
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                __kforge_lbl = 4; continue '__kforge_sm;
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_if_else_0
            2 => {
                smallest = (99 as i32);
                smallidx = ((1 as i32)).wrapping_neg();
                head = { let __v: i32 = (*(napid)).bigcl_head; i = __v; __v };
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: retry_disperse
            3 => {
                '__kf_loop_2: while ((i) >= ((0 as i32))) {
                    if ((((((*((((&raw mut (*(napid)).napi_cpu)) as *mut qca_napi_cpu)).wrapping_offset((i) as isize))).state) == ((((2 as i32)) as u32)))) && (((__arch_hweight32(((*((((&raw mut (*(napid)).napi_cpu)) as *mut qca_napi_cpu)).wrapping_offset((i) as isize))).napis)) <= (((smallest) as u32))))) {
                        smallest = ((((*((((&raw mut (*(napid)).napi_cpu)) as *mut qca_napi_cpu)).wrapping_offset((i) as isize))).napis) as i32);
                        smallidx = i;
                    }
                    i = ((*((((&raw mut (*(napid)).napi_cpu)) as *mut qca_napi_cpu)).wrapping_offset((i) as isize))).cluster_nxt;
                }
                smallidx = (if ((((((((1 as i32)) << ((smallidx) as u32))) as u32)) & ((*(napid)).user_cpu_affin_mask))) != 0 { smallidx } else { ((1 as i32)).wrapping_neg() });
                if ((((smallidx) < ((0 as i32)))) && (((head) == ((*(napid)).bigcl_head)))) {
                    head = { let __v: i32 = (*(napid)).lilcl_head; i = __v; __v };
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                destidx = smallidx;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_0
            4 => {
                return destidx;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 1991
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_napi_cpu_migrate(mut napid: *mut qca_napi_data, mut cpu: i32, mut action: i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut cpup: *mut qca_napi_cpu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qca_napi_cpu);
    let mut i: i32 = 0 as i32;
    let mut dind: i32 = 0 as i32;
    let mut napis: u32 = 0 as u32;
    '__lbl_hncm_return: {
        rc = (0 as i32);
        if (((*(napid)).ce_map) == ((0 as u32))) {
            break '__lbl_hncm_return;
        }
        cpup = (((&raw mut (*(napid)).napi_cpu)) as *mut qca_napi_cpu);
        match ((action) as i128) {
            0 | -1 | 1 => '__kf_sw_1: {
                {
                    if ((cpu) == (((1 as i32)).wrapping_neg())) {
                        napis = (*(napid)).ce_map;
                    } else {
                        napis = ((*(cpup).wrapping_offset((cpu) as isize))).napis;
                    }
                    {
                        i = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((32 as i32)))) { break '__kf_loop_2; }
                            ((*(cpup).wrapping_offset((i) as isize))).napis = (0 as u32);
                        }
                    }
                    {
                        i = (0 as i32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((12 as i32)))) { break '__kf_loop_3; }
                            if (((napis) & ((((((1 as i32)) << ((i) as u32))) as u32)))) != 0 {
                                dind = hncm_dest_cpu(napid, action);
                                if ((dind) >= ((0 as i32))) {
                                    rc = hncm_migrate_to(napid, i, dind);
                                } else {
                                    hnc_dump_cpus(napid);
                                    rc = ((1 as i32)).wrapping_neg();
                                }
                            }
                        }
                    }
                    break '__kf_sw_1;
                }
            },
            _ => '__kf_sw_1: {
                {
                    {
                        {
                        }
                    }
                    break '__kf_sw_1;
                }
            },
        }
    } // label: hncm_return
    hnc_dump_cpus(napid);
    return rc;
    0 as i32
}

// source line 2060
#[inline(always)]
unsafe extern "C" fn hif_napi_dl_irq(mut napid: *mut qca_napi_data, mut dl_flag: bool) {
    let mut i: i32 = 0 as i32;
    let mut napii: *mut qca_napi_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qca_napi_info);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((12 as i32)))) { break '__kf_loop_1; }
            if (!(((((*(napid)).ce_map) & ((((((1 as i32)) << ((i) as u32))) as u32)))) != 0)) {
                continue '__kf_loop_1;
            }
            napii = (*((((&raw mut (*(napid)).napis)) as *mut *mut qca_napi_info)).wrapping_offset((i) as isize));
            if (!(!(napii).is_null())) {
                continue '__kf_loop_1;
            }
            if ((((dl_flag) as i32)) == ((1 as i32))) {
                qdf_dev_modify_irq_status((((*(napii)).irq) as u32), (0 as u64), (((8192 as i32)) as u64));
            } else {
                qdf_dev_modify_irq_status((((*(napii)).irq) as u32), (((8192 as i32)) as u64), (0 as u64));
            }
            __qdf_trace_noop((((61 as i32)) as u32), ((b"dl_flag %d CE %d\0".as_ptr()) as *const u8), ((dl_flag) as i32), i);
        }
    }
}

// source line 2101
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_napi_cpu_denylist(mut napid: *mut qca_napi_data, mut op: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut flags: u8 = 0 as u8;
    let mut dl_en: bool = false;
    let mut ccb_en: bool = false;
    static mut ref_count: i32 = 0 as i32;
    '__lbl_out: {
        rc = (0 as i32);
        flags = (*(napid)).flags;
        dl_en = (((((flags) as u64)) & ((4 as u64)))) != 0;
        ccb_en = (((((flags) as u64)) & ((8 as u64)))) != 0;
        if (!((((((dl_en) as i32)) != 0) && ((((ccb_en) as i32)) != 0)))) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        match ((op) as i128) {
            0 => '__kf_sw_1: {
                rc = ref_count;
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                { let __old = ref_count; let __nv = (__old).wrapping_add(1); ref_count = __nv; __old };
                rc = (0 as i32);
                if ((ref_count) == ((1 as i32))) {
                    rc = hif_napi_core_ctl_set_boost(((1 as i32)) != 0);
                    hif_napi_dl_irq(napid, ((1 as i32)) != 0);
                }
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                if (ref_count) != 0 {
                    { let __old = ref_count; let __nv = (__old).wrapping_sub(1); ref_count = __nv; __old };
                    rc = (0 as i32);
                    if ((ref_count) == ((0 as i32))) {
                        rc = hif_napi_core_ctl_set_boost(((0 as i32)) != 0);
                        hif_napi_dl_irq(napid, ((0 as i32)) != 0);
                    }
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                rc = ((22 as i32)).wrapping_neg();
            },
        }
    } // label: out
    return rc;
    0 as i32
}

// source line 2168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_napi_serialize(mut hif: *mut hif_opaque_softc, mut is_on: i32) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    if !(hif).is_null() {
        match ((is_on) as i128) {
            0 => '__kf_sw_1: {
                {
                    rc = hif_napi_event(hif, (((7 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    napi_serialize_reqs = (0 as u64);
                    break '__kf_sw_1;
                }
            },
            1 => '__kf_sw_1: {
                {
                    rc = hif_napi_event(hif, (((6 as i32)) as u32), (({ let __old = napi_serialize_reqs; let __nv = (__old).wrapping_add(1); napi_serialize_reqs = __nv; __old }) as *mut core::ffi::c_void));
                    break '__kf_sw_1;
                }
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
    }
    return rc;
}

