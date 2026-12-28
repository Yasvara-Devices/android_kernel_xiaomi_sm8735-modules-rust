// ===========================================================================
// LAYER 1: Module Core Logic — hif_irq_affinity
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/hif_irq_affinity.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 52
unsafe extern "C" fn hnc_dump_cpus(mut napid: *mut qca_napi_data) {
}

// source line 100
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_exec_event(mut hif_ctx: *mut hif_opaque_softc, mut event: u32, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut prev_state: u32 = 0 as u32;
    let mut hif: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    let mut napid: *mut qca_napi_data = (((&raw mut (*(hif)).napi_data)) as *mut qca_napi_data);
    let mut tput_mode: u32 = (0 as u32);
    let mut denylist_pending: u32 = (0 as u32);
    qdf_spin_lock_bh((((&raw mut (*(napid)).lock)) as *mut qdf_spinlock), ((b"hif_exec_event\0".as_ptr()) as *const u8));
    prev_state = (*(napid)).state;
    match ((event) as i128) {
        1 | 2 | 3 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            {
                let mut cpu: i32 = ((((((data) as u64)) >> (((16 as i32)) as u32))) as i32);
                let mut val: i32 = ((((((data) as u64)) & ((((255 as i32)) as u64)))) as i32);
                if ((((((val) == ((1 as i32)))) && ((((*(napid)).napi_mode) == ((((2 as i32)) as u32)))))) && (((((*((((&raw mut (*(napid)).napi_cpu)) as *mut qca_napi_cpu)).wrapping_offset((cpu) as isize))).napis) != ((0 as u32))))) {
                    rc = hif_exec_cpu_migrate(napid, cpu, (0 as i32));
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
                    rc = hif_exec_cpu_migrate(napid, ((1 as i32)).wrapping_neg(), ((1 as i32)).wrapping_neg());
                    denylist_pending = (((1 as i32)) as u32);
                }
                (*(napid)).napi_mode = tput_mode;
                break '__kf_sw_1;
            }
        },
        6 => '__kf_sw_1: {
            {
                let mut users: u64 = ((data) as u64);
                rc = hif_exec_cpu_migrate(napid, ((1 as i32)).wrapping_neg(), (1 as i32));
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
                qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unknown event: %d (data=0x%0lx)\0".as_ptr()) as *const u8), ((b"hif_exec_event\0".as_ptr()) as *const u8), event, ((data) as u64));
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
    qdf_spin_unlock_bh((((&raw mut (*(napid)).lock)) as *mut qdf_spinlock));
    return rc;
}

// source line 244
unsafe extern "C" fn hncm_exec_migrate_to(mut napid: *mut qca_napi_data, mut ctx_id: u8, mut didx: i32) -> i32 {
    let mut exec_ctx: *mut hif_exec_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_exec_context);
    let mut cpumask: *mut qdf_cpu_mask = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_cpu_mask);
    let mut rc: i32 = (0 as i32);
    let mut status: i32 = (0 as i32);
    let mut ind: i32 = 0 as i32;
    exec_ctx = hif_exec_get_ctx(((hif_softc::__fld_ptr_osc((((*(napid)).hif_softc) as *mut hif_softc))) as *mut hif_opaque_softc), ctx_id);
    if (!(!(exec_ctx).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut ((*(exec_ctx)).cpumask).bits)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = (((((1 as i32)) << ((didx) as u32))) as u64);
    {
        ind = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ind; let __nv = (__old).wrapping_add(1); ind = __nv; __old }; }
            if !(((((ind) as u32)) < ((*(exec_ctx)).numirq))) { break '__kf_loop_1; }
            if ((*((((&raw mut (*(exec_ctx)).os_irq)) as *mut u32)).wrapping_offset((ind) as isize))) != 0 {
                qdf_dev_modify_irq_status((*((((&raw mut (*(exec_ctx)).os_irq)) as *mut u32)).wrapping_offset((ind) as isize)), (((8192 as i32)) as u64), (0 as u64));
                cpumask = (((((&raw mut (*(exec_ctx)).cpumask)) as *mut cpumask)) as *mut qdf_cpu_mask);
                rc = ((qdf_dev_set_irq_affinity((*((((&raw mut (*(exec_ctx)).os_irq)) as *mut u32)).wrapping_offset((ind) as isize)), cpumask)) as i32);
                if (rc) != 0 {
                    status = rc;
                }
            }
        }
    }
    { let __lp = ((&raw mut ((*((((&raw mut (*(napid)).napi_cpu)) as *mut qca_napi_cpu)).wrapping_offset(((*(exec_ctx)).cpu) as isize))).napis)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((((ctx_id) as i32)) as u32))))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((*((((&raw mut (*(napid)).napi_cpu)) as *mut qca_napi_cpu)).wrapping_offset((didx) as isize))).napis)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((((ctx_id) as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    (*(exec_ctx)).cpu = ((didx) as u8);
    return status;
}

// source line 298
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
                destidx = smallidx;
                if ((((destidx) < ((0 as i32)))) && (((head) == ((*(napid)).bigcl_head)))) {
                    head = { let __v: i32 = (*(napid)).lilcl_head; i = __v; __v };
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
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

// source line 371
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_exec_cpu_migrate(mut napid: *mut qca_napi_data, mut cpu: i32, mut action: i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut cpup: *mut qca_napi_cpu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qca_napi_cpu);
    let mut i: i32 = 0 as i32;
    let mut dind: i32 = 0 as i32;
    let mut napis: u32 = 0 as u32;
    '__lbl_hncm_return: {
        rc = (0 as i32);
        if (((*(napid)).exec_map) == ((0 as u32))) {
            break '__lbl_hncm_return;
        }
        cpup = (((&raw mut (*(napid)).napi_cpu)) as *mut qca_napi_cpu);
        match ((action) as i128) {
            0 | -1 | 1 => '__kf_sw_1: {
                {
                    if ((cpu) == (((1 as i32)).wrapping_neg())) {
                        napis = (*(napid)).exec_map;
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
                            if !(((i) < ((18 as i32)))) { break '__kf_loop_3; }
                            if (((napis) & ((((((1 as i32)) << ((i) as u32))) as u32)))) != 0 {
                                dind = hncm_dest_cpu(napid, action);
                                if ((dind) >= ((0 as i32))) {
                                    rc = hncm_exec_migrate_to(napid, ((i) as u8), dind);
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

// source line 439
#[inline(always)]
unsafe extern "C" fn hif_exec_dl_irq(mut napid: *mut qca_napi_data, mut dl_flag: bool) {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut exec_ctx: *mut hif_exec_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_exec_context);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((18 as i32)))) { break '__kf_loop_1; }
            if (!(((((*(napid)).exec_map) & ((((((1 as i32)) << ((i) as u32))) as u32)))) != 0)) {
                continue '__kf_loop_1;
            }
            exec_ctx = hif_exec_get_ctx(((hif_softc::__fld_ptr_osc((((*(napid)).hif_softc) as *mut hif_softc))) as *mut hif_opaque_softc), ((i) as u8));
            if (!(!(exec_ctx).is_null())) {
                continue '__kf_loop_1;
            }
            if ((((dl_flag) as i32)) == ((1 as i32))) {
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < ((*(exec_ctx)).numirq))) { break '__kf_loop_2; }
                        qdf_dev_modify_irq_status((*((((&raw mut (*(exec_ctx)).os_irq)) as *mut u32)).wrapping_offset((j) as isize)), (0 as u64), (((8192 as i32)) as u64));
                    }
                }
            } else {
                {
                    j = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < ((*(exec_ctx)).numirq))) { break '__kf_loop_3; }
                        qdf_dev_modify_irq_status((*((((&raw mut (*(exec_ctx)).os_irq)) as *mut u32)).wrapping_offset((j) as isize)), (((8192 as i32)) as u64), (0 as u64));
                    }
                }
            }
            __qdf_trace_noop((((61 as i32)) as u32), ((b"dl_flag %d CE %d\0".as_ptr()) as *const u8), ((dl_flag) as i32), i);
        }
    }
}

// source line 484
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_exec_cpu_denylist(mut napid: *mut qca_napi_data, mut op: u32) -> i32 {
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
                    hif_exec_dl_irq(napid, ((1 as i32)) != 0);
                }
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                if (ref_count) != 0 {
                    { let __old = ref_count; let __nv = (__old).wrapping_sub(1); ref_count = __nv; __old };
                }
                rc = (0 as i32);
                if ((ref_count) == ((0 as i32))) {
                    rc = hif_napi_core_ctl_set_boost(((0 as i32)) != 0);
                    hif_exec_dl_irq(napid, ((0 as i32)) != 0);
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

