// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_napi
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_napi.c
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
    pub static mut hdd_napi_ctx: *mut qca_napi_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qca_napi_data);
}
use __globals::hdd_napi_ctx;

// source line 47
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_napi_get_all() -> *mut qca_napi_data {
    let mut rp: *mut qca_napi_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qca_napi_data);
    let mut hif: *mut hif_opaque_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_opaque_softc);
    hif = ((__cds_get_context((((61 as i32)) as u32), ((b"hdd_napi_get_all\0".as_ptr()) as *const u8))) as *mut hif_opaque_softc);
    if core::hint::unlikely((!(!(hif).is_null()))) {
        if (!(!(hif).is_null())) {
        }
    } else {
        rp = hif_napi_get_all(hif);
    }
    return rp;
}

// source line 70
unsafe extern "C" fn hdd_napi_get_map() -> u32 {
    let mut map: u32 = (0 as u32);
    if (!(!(hdd_napi_ctx).is_null())) {
        hdd_napi_ctx = hdd_napi_get_all();
    }
    if !(hdd_napi_ctx).is_null() {
        map = (*(hdd_napi_ctx)).ce_map;
    }
    return map;
}

// source line 97
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_napi_create() -> i32 {
    let mut hif_ctx: *mut hif_opaque_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_opaque_softc);
    let mut rc: i32 = 0 as i32;
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut feature_flags: u8 = 0 as u8;
    let mut napid: *mut qca_napi_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qca_napi_data);
    '__lbl_exit: {
        rc = (0 as i32);
        feature_flags = (0 as u8);
        napid = hdd_napi_get_all();
        if (!(!(napid).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to retrieve napi structure\0".as_ptr()) as *const u8), ((b"hdd_napi_create\0".as_ptr()) as *const u8));
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        hif_ctx = ((__cds_get_context((((61 as i32)) as u32), ((b"hdd_napi_create\0".as_ptr()) as *const u8))) as *mut hif_opaque_softc);
        if core::hint::unlikely((!(!(hif_ctx).is_null()))) {
            {
                if (!(!(hif_ctx).is_null())) {
                }
            }
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        feature_flags = (((14 as u64)) as u8);
        rc = hif_napi_create(hif_ctx, Some(hdd_napi_poll), (64 as i32), (16 as i32), feature_flags);
        if ((rc) < ((0 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ERR(%d) creating NAPI instances\0".as_ptr()) as *const u8), ((b"hdd_napi_create\0".as_ptr()) as *const u8), rc);
            break '__lbl_exit;
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"napi instances were created. Map=0x%x\0".as_ptr()) as *const u8), rc);
        hdd_ctx = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_napi_create\0".as_ptr()) as *const u8))) as *mut hdd_context);
        if core::hint::unlikely((!(!(hdd_ctx).is_null()))) {
            {
                {
                }
            }
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        rc = hdd_napi_event((((1 as i32)) as u32), (((ucfg_dp_get_napi_enabled((*(hdd_ctx)).psoc)) as usize) as *mut core::ffi::c_void));
        (*(napid)).user_cpu_affin_mask = (*((*(hdd_ctx)).config)).napi_cpu_affinity_mask;
    } // label: exit
    return rc;
    0 as i32
}

// source line 163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_napi_destroy(mut force: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut hdd_napi_map: u32 = hdd_napi_get_map();
    if (hdd_napi_map) != 0 {
        let mut hif_ctx: *mut hif_opaque_softc = ((__cds_get_context((((61 as i32)) as u32), ((b"hdd_napi_destroy\0".as_ptr()) as *const u8))) as *mut hif_opaque_softc);
        if core::hint::unlikely((!(!(hif_ctx).is_null()))) {
            if (!(!(hif_ctx).is_null())) {
            }
        } else {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((12 as i32)))) { break '__kf_loop_1; }
                    if (((hdd_napi_map) & ((((((1 as i32)) << ((i) as u32))) as u32)))) != 0 {
                        if (((0 as i32)) <= (hif_napi_destroy(hif_ctx, ((((i).wrapping_add((1 as i32)))) as u8), force))) {
                            { let __old = rc; let __nv = (__old).wrapping_add(1); rc = __nv; __old };
                            { let __old = hdd_napi_map; let __nv = (__old & ((((!((((1 as i32)) << ((i) as u32))))) as u32))); hdd_napi_map = __nv; __nv };
                        } else {
                            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cannot destroy napi %d: (pipe:%d), f=%d\n\0".as_ptr()) as *const u8), ((b"hdd_napi_destroy\0".as_ptr()) as *const u8), i, ((i).wrapping_add((1 as i32))), force);
                        }
                    }
                }
            }
        }
    } else {
        let mut hif_ctx: *mut hif_opaque_softc = ((__cds_get_context((((61 as i32)) as u32), ((b"hdd_napi_destroy\0".as_ptr()) as *const u8))) as *mut hif_opaque_softc);
        if core::hint::unlikely((!(!(hif_ctx).is_null()))) {
            if (!(!(hif_ctx).is_null())) {
            }
        } else {
            rc = hif_napi_cpu_deinit(hif_ctx);
        }
    }
    if (force) != 0 {
        if (!(((hdd_napi_map) == ((0 as u32))))) {
        }
    }
    if (((0 as u32)) == (hdd_napi_map)) {
        hdd_napi_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qca_napi_data);
    }
    return rc;
}

// source line 221
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_napi_enabled(mut id: i32) -> i32 {
    let mut hif: *mut hif_opaque_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_opaque_softc);
    let mut rc: i32 = (0 as i32);
    hif = ((__cds_get_context((((61 as i32)) as u32), ((b"hdd_napi_enabled\0".as_ptr()) as *const u8))) as *mut hif_opaque_softc);
    if core::hint::unlikely((!(!(hif).is_null()))) {
        if (!(!(hif).is_null())) {
        }
    } else {
        if ((((1 as i32)).wrapping_neg()) == (id)) {
            rc = hif_napi_enabled(hif, id);
        } else {
            rc = hif_napi_enabled(hif, ((id).wrapping_sub((1 as i32))));
        }
    }
    return rc;
}

// source line 248
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_napi_event(mut event: u32, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = ((14 as i32)).wrapping_neg();
    let mut hif: *mut hif_opaque_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_opaque_softc);
    hif = ((__cds_get_context((((61 as i32)) as u32), ((b"hdd_napi_event\0".as_ptr()) as *const u8))) as *mut hif_opaque_softc);
    if core::hint::unlikely((!(!(hif).is_null()))) {
        if (!(!(hif).is_null())) {
        }
    } else {
        rc = hif_napi_event(hif, event, data);
    }
    return rc;
}

// source line 461
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_napi_poll(mut napi: *mut napi_struct, mut budget: i32) -> i32 {
    return hif_napi_poll(((__cds_get_context((((61 as i32)) as u32), ((b"hdd_napi_poll\0".as_ptr()) as *const u8))) as *mut hif_opaque_softc), napi, budget);
}

// source line 471
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_display_napi_stats() -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut k: i32 = 0 as i32;
    let mut n: i32 = 0 as i32;
    let mut max: i32 = 0 as i32;
    let mut napid: *mut qca_napi_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qca_napi_data);
    let mut napii: *mut qca_napi_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qca_napi_info);
    let mut napis: *mut qca_napi_stat = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qca_napi_stat);
    let mut buf: [u8; 25] = { let mut __init: [u8; 25] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    napid = hdd_napi_get_all();
    if (!(!(napid).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to retrieve napi structure\0".as_ptr()) as *const u8), ((b"hdd_display_napi_stats\0".as_ptr()) as *const u8));
        return ((14 as i32)).wrapping_neg();
    }
    qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"[NAPI %u][BL %d]:  scheds   polls   comps    done t-lim p-lim  corr  max_time napi-buckets(%d)\0".as_ptr()) as *const u8), (*(napid)).napi_mode, hif_napi_cpu_denylist(napid, (0 as u32)), (4 as i32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((12 as i32)))) { break '__kf_loop_1; }
            if ((((*(napid)).ce_map) & ((((((1 as i32)) << ((i) as u32))) as u32)))) != 0 {
                napii = (*((((&raw mut (*(napid)).napis)) as *mut *mut qca_napi_info)).wrapping_offset((i) as isize));
                if (!(!(napii).is_null())) {
                    continue '__kf_loop_1;
                }
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < (num_possible_cpus()))) { break '__kf_loop_2; }
                        napis = (((((((&raw mut (*(napii)).stats)) as *mut qca_napi_stat)).wrapping_offset((j) as isize))) as *mut qca_napi_stat);
                        n = (0 as i32);
                        max = (((25u64)) as i32);
                        {
                            k = (0 as i32);
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                                if !(((k) < ((4 as i32)))) { break '__kf_loop_3; }
                                { let __old = n; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((n) as isize), ((((max).wrapping_sub(n))) as u64), ((b" %d\0".as_ptr()) as *const u8), (*((((&raw mut (*(napis)).napi_budget_uses)) as *mut u32)).wrapping_offset((k) as isize)))); n = __nv; __nv };
                            }
                        }
                        if (((*(napis)).napi_schedules) != ((0 as u32))) {
                            qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"NAPI[%2d]CPU[%d]: %7d %7d %7d %7d %5d %5d %5d %9llu %s\0".as_ptr()) as *const u8), i, j, (*(napis)).napi_schedules, (*(napis)).napi_polls, (*(napis)).napi_completes, (*(napis)).napi_workdone, (*(napis)).time_limit_reached, (*(napis)).rxpkt_thresh_reached, (*(napis)).cpu_corrected, (*(napis)).napi_max_poll_time, (((&raw mut (buf))) as *mut u8));
                        }
                    }
                }
            }
        }
    }
    hif_napi_stats(napid);
    return (0 as i32);
}

// source line 538
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_clear_napi_stats() -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut napid: *mut qca_napi_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qca_napi_data);
    let mut napii: *mut qca_napi_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qca_napi_info);
    let mut napis: *mut qca_napi_stat = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qca_napi_stat);
    napid = hdd_napi_get_all();
    if (!(!(napid).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to retrieve napi structure\0".as_ptr()) as *const u8), ((b"hdd_clear_napi_stats\0".as_ptr()) as *const u8));
        return ((14 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((12 as i32)))) { break '__kf_loop_1; }
            if ((((*(napid)).ce_map) & ((((((1 as i32)) << ((i) as u32))) as u32)))) != 0 {
                napii = (*((((&raw mut (*(napid)).napis)) as *mut *mut qca_napi_info)).wrapping_offset((i) as isize));
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((32 as i32)))) { break '__kf_loop_2; }
                        napis = (((((((&raw mut (*(napii)).stats)) as *mut qca_napi_stat)).wrapping_offset((j) as isize))) as *mut qca_napi_stat);
                        qdf_mem_zero(((napis) as *mut core::ffi::c_void), (((72u64)) as u32));
                    }
                }
            }
        }
    }
    return (0 as i32);
}

