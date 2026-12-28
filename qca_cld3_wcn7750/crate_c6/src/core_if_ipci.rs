// ===========================================================================
// LAYER 1: Module Core Logic — if_ipci
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ipcie/if_ipci.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 47
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ipci_enable_power_management(mut hif_sc: *mut hif_softc, mut is_packet_log_enabled: bool) {
    hif_rtpm_start(hif_sc);
}

// source line 53
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ipci_disable_power_management(mut hif_ctx: *mut hif_softc) {
    hif_rtpm_stop(hif_ctx);
}

// source line 58
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ipci_display_stats(mut hif_ctx: *mut hif_softc) {
    hif_display_ce_stats(hif_ctx);
}

// source line 63
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ipci_clear_stats(mut hif_ctx: *mut hif_softc) {
    let mut ipci_ctx: *mut hif_ipci_softc = ((hif_ctx) as *mut hif_ipci_softc);
    if (!(!(ipci_ctx).is_null())) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hif_ctx null\0".as_ptr()) as *const u8), ((b"hif_ipci_clear_stats\0".as_ptr()) as *const u8));
        return;
    }
    hif_clear_ce_stats((((&raw mut (*(ipci_ctx)).ce_sc)) as *mut HIF_CE_state));
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ipci_open(mut hif_ctx: *mut hif_softc, mut bus_type: i32) -> u32 {
    let mut sc: *mut hif_ipci_softc = ((hif_ctx) as *mut hif_ipci_softc);
    (*(hif_ctx)).bus_type = bus_type;
    hif_rtpm_open(hif_ctx);
    qdf_spinlock_create((((&raw mut (*(sc)).irq_lock)) as *mut qdf_spinlock), ((b"hif_ipci_open\0".as_ptr()) as *const u8), (81 as i32));
    return hif_ce_open(hif_ctx);
}

// source line 93
unsafe extern "C" fn hif_ce_msi_map_ce_to_irq(mut scn: *mut hif_softc, mut ce_id: i32) -> i32 {
    let mut ipci_scn: *mut hif_ipci_softc = ((scn) as *mut hif_ipci_softc);
    return (*((((&raw mut (*(ipci_scn)).ce_msi_irq_num)) as *mut i32)).wrapping_offset((ce_id) as isize));
}

// source line 100
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ipci_bus_configure(mut hif_sc: *mut hif_softc) -> i32 {
    let mut status: i32 = 0 as i32;
    let mut wake_ce_id: u8 = 0 as u8;
    let mut unused: u64 = 0 as u64;
    let mut unused__1: u64 = 0 as u64;
    let mut unused__2: u64 = 0 as u64;
    '__lbl_disable_wlan: {
        '__lbl_unconfig_ce: {
            status = (0 as i32);
            hif_ce_prepare_config(hif_sc);
            status = hif_wlan_enable(hif_sc);
            if (status) != 0 {
                qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hif_wlan_enable error = %d\0".as_ptr()) as *const u8), ((b"hif_ipci_bus_configure\0".as_ptr()) as *const u8), status);
                return status;
            }
            {
                unused = ((hif_sc) as u64);
                unused = unused;
            }
            status = hif_config_ce(hif_sc);
            if (status) != 0 {
                break '__lbl_disable_wlan;
            }
            status = hif_get_wake_ce_id(hif_sc, (((&raw mut (wake_ce_id))) as *mut u8));
            if (status) != 0 {
                break '__lbl_unconfig_ce;
            }
            status = hif_configure_irq(hif_sc);
            if ((status) < ((0 as i32))) {
                break '__lbl_unconfig_ce;
            }
            (*(hif_sc)).wake_irq = hif_ce_msi_map_ce_to_irq(hif_sc, ((wake_ce_id) as i32));
            (*(hif_sc)).wake_irq_type = (((2 as i32)) as u32);
            qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: expecting wake from ce %d, irq %d\0".as_ptr()) as *const u8), ((b"hif_ipci_bus_configure\0".as_ptr()) as *const u8), ((wake_ce_id) as i32), (*(hif_sc)).wake_irq);
            {
                unused__1 = ((hif_sc) as u64);
                unused__1 = unused__1;
            }
            return status;
        } // label: unconfig_ce
        hif_unconfig_ce(hif_sc);
    } // label: disable_wlan
    {
        unused__2 = ((hif_sc) as u64);
        unused__2 = unused__2;
    }
    hif_wlan_disable(hif_sc);
    qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed, status = %d\0".as_ptr()) as *const u8), ((b"hif_ipci_bus_configure\0".as_ptr()) as *const u8), status);
    return status;
    0 as i32
}

// source line 147
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ipci_close(mut hif_sc: *mut hif_softc) {
    hif_rtpm_close(hif_sc);
    hif_ce_close(hif_sc);
}

// source line 159
unsafe extern "C" fn hif_ce_srng_msi_free_irq(mut scn: *mut hif_softc) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut ce_id: i32 = 0 as i32;
    let mut irq: i32 = 0 as i32;
    let mut msi_data_start: u32 = 0 as u32;
    let mut msi_data_count: u32 = 0 as u32;
    let mut msi_irq_start: u32 = 0 as u32;
    let mut ce_sc: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    ret = pld_get_user_msi_assignment((*((*(scn)).qdf_dev)).dev, ((b"CE\0".as_ptr()) as *mut u8), (((((&raw mut (msi_data_count))) as *mut u32)) as *mut i32), (((&raw mut (msi_data_start))) as *mut u32), (((&raw mut (msi_irq_start))) as *mut u32));
    if (ret) != 0 {
        return ret;
    }
    {
        ce_id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ce_id; let __nv = (__old).wrapping_add(1); ce_id = __nv; __old }; }
            if !(((((ce_id) as u32)) < ((*(scn)).ce_count))) { break '__kf_loop_1; }
            let mut msi_data: u32 = 0 as u32;
            if (!(((*((((&raw mut (*(ce_sc)).tasklets)) as *mut ce_tasklet_entry)).wrapping_offset((ce_id) as isize))).inited)) {
                continue '__kf_loop_1;
            }
            msi_data = (({ let __a: u32 = ((ce_id) as u32); let __b: u32 = msi_data_count; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }).wrapping_add(msi_irq_start));
            irq = pld_get_msi_irq((*((*(scn)).qdf_dev)).dev, msi_data);
            hif_ce_irq_remove_affinity_hint(irq);
            __qdf_trace_noop((((61 as i32)) as u32), ((b"%s: (ce_id %d, msi_data %d, irq %d)\0".as_ptr()) as *const u8), ((b"hif_ce_srng_msi_free_irq\0".as_ptr()) as *const u8), ce_id, msi_data, irq);
            pfrm_free_irq((*((*(scn)).qdf_dev)).dev, irq, (((((((((&raw mut (*(ce_sc)).tasklets)) as *mut ce_tasklet_entry)).wrapping_offset((ce_id) as isize))) as *mut ce_tasklet_entry)) as *mut core::ffi::c_void));
        }
    }
    return ret;
}

// source line 203
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ipci_deconfigure_grp_irq(mut scn: *mut hif_softc) {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut irq: i32 = 0 as i32;
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    let mut hif_ext_group: *mut hif_exec_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_exec_context);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(hif_state)).hif_num_extgroup))) { break '__kf_loop_1; }
            hif_ext_group = (*((((&raw mut (*(hif_state)).hif_ext_group)) as *mut *mut hif_exec_context)).wrapping_offset((i) as isize));
            if (*(hif_ext_group)).irq_requested {
                (*(hif_ext_group)).irq_requested = ((0 as i32)) != 0;
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < ((*(hif_ext_group)).numirq))) { break '__kf_loop_2; }
                        irq = (((*((((&raw mut (*(hif_ext_group)).os_irq)) as *mut u32)).wrapping_offset((j) as isize))) as i32);
                        pfrm_free_irq((*((*(scn)).qdf_dev)).dev, irq, ((hif_ext_group) as *mut core::ffi::c_void));
                    }
                }
                (*(hif_ext_group)).numirq = (0 as u32);
            }
        }
    }
}

// source line 223
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ipci_nointrs(mut scn: *mut hif_softc) {
    let mut ret: i32 = 0 as i32;
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    (*(scn)).free_irq_done = ((1 as i32)) != 0;
    ce_unregister_irq(hif_state, (((65535 as i32)) as u32));
    if (((((*(scn)).request_irq_done) as i32)) == ((0 as i32))) {
        return;
    }
    hif_ipci_deconfigure_grp_irq(scn);
    ret = hif_ce_srng_msi_free_irq(scn);
    (*(scn)).request_irq_done = ((0 as i32)) != 0;
}

// source line 241
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ipci_disable_bus(mut scn: *mut hif_softc) {
    let mut sc: *mut hif_ipci_softc = ((scn) as *mut hif_ipci_softc);
    let mut mem: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(sc).is_null())) {
        return;
    }
    mem = (*(sc)).mem;
    if !(mem).is_null() {
        hif_dump_pipe_debug_count(scn);
        if (*(scn)).athdiag_procfs_inited {
            athdiag_procfs_remove();
            (*(scn)).athdiag_procfs_inited = ((0 as i32)) != 0;
        }
        (*(scn)).mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: X\0".as_ptr()) as *const u8), ((b"hif_ipci_disable_bus\0".as_ptr()) as *const u8));
}

// source line 277
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ipci_prevent_linkdown(mut scn: *mut hif_softc, mut flag: bool) {
}

// source line 282
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ipci_bus_suspend(mut scn: *mut hif_softc) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_disable_irq_fail: {
        '__lbl_enable_wake_irq_fail: {
            '__lbl_drain_tasks_fail: {
                ret = hif_apps_disable_irqs_except_wake_irq(((scn) as *mut hif_opaque_softc));
                if (ret) != 0 {
                    qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to disable IRQs\0".as_ptr()) as *const u8), ((b"hif_ipci_bus_suspend\0".as_ptr()) as *const u8));
                    break '__lbl_disable_irq_fail;
                }
                ret = hif_apps_enable_irq_wake(((scn) as *mut hif_opaque_softc));
                if (ret) != 0 {
                    qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to enable Wake-IRQ\0".as_ptr()) as *const u8), ((b"hif_ipci_bus_suspend\0".as_ptr()) as *const u8));
                    break '__lbl_enable_wake_irq_fail;
                }
                if (((0 as u32)) != (hif_try_complete_tasks(scn))) {
                    qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hif_try_complete_tasks timed-out, so abort suspend\0".as_ptr()) as *const u8), ((b"hif_ipci_bus_suspend\0".as_ptr()) as *const u8));
                    ret = ((16 as i32)).wrapping_neg();
                    break '__lbl_drain_tasks_fail;
                }
                ret = hif_drain_fw_diag_ce(scn);
                if (ret) != 0 {
                    qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: draining fw_diag_ce goes infinite, so abort suspend\0".as_ptr()) as *const u8), ((b"hif_ipci_bus_suspend\0".as_ptr()) as *const u8));
                    break '__lbl_drain_tasks_fail;
                }
                (*(scn)).bus_suspended = ((1 as i32)) != 0;
                return (0 as i32);
            } // label: drain_tasks_fail
            hif_apps_disable_irq_wake(((scn) as *mut hif_opaque_softc));
        } // label: enable_wake_irq_fail
        hif_apps_enable_irqs_except_wake_irq(((scn) as *mut hif_opaque_softc));
    } // label: disable_irq_fail
    return ret;
    0 as i32
}

// source line 328
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ipci_bus_resume(mut scn: *mut hif_softc) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_fail: {
        ret = (0 as i32);
        ret = hif_apps_disable_irq_wake(((scn) as *mut hif_opaque_softc));
        if (ret) != 0 {
            qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to disable Wake-IRQ\0".as_ptr()) as *const u8), ((b"hif_ipci_bus_resume\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        ret = hif_apps_enable_irqs_except_wake_irq(((scn) as *mut hif_opaque_softc));
        if (ret) != 0 {
            qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to enable IRQs\0".as_ptr()) as *const u8), ((b"hif_ipci_bus_resume\0".as_ptr()) as *const u8));
        }
        (*(scn)).bus_suspended = ((0 as i32)) != 0;
    } // label: fail
    return ret;
    0 as i32
}

// source line 348
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ipci_bus_suspend_noirq(mut scn: *mut hif_softc) -> i32 {
    if (((!((hif_rtpm_get_monitor_wake_intr()) != 0))) && ((hif_get_num_active_tasklets(scn)) != 0)) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Tasklets are pending, abort sys suspend_noirq\0".as_ptr()) as *const u8), ((b"hif_ipci_bus_suspend_noirq\0".as_ptr()) as *const u8));
        return ((16 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 369
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ipci_bus_resume_noirq(mut scn: *mut hif_softc) -> i32 {
    return (0 as i32);
}

// source line 374
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ipci_disable_isr(mut scn: *mut hif_softc) {
    let mut sc: *mut hif_ipci_softc = ((scn) as *mut hif_ipci_softc);
    hif_exec_kill((((&raw mut (*(scn)).osc)) as *mut hif_opaque_softc));
    hif_nointrs(scn);
    ce_tasklet_kill(scn);
    tasklet_kill((((&raw mut (*(sc)).intr_tq)) as *mut tasklet_struct));
    qdf_atomic_set((((&raw mut (*(scn)).active_tasklet_cnt)) as *mut atomic_t), (0 as i32));
    qdf_atomic_set((((&raw mut (*(scn)).active_grp_tasklet_cnt)) as *mut atomic_t), (0 as i32));
}

// source line 387
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ipci_dump_registers(mut hif_ctx: *mut hif_softc) -> i32 {
    let mut status: i32 = 0 as i32;
    let mut scn: *mut hif_softc = hif_ctx;
    status = hif_dump_ce_registers(scn);
    if (status) != 0 {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Dump CE Registers Failed\0".as_ptr()) as *const u8), ((b"hif_ipci_dump_registers\0".as_ptr()) as *const u8));
    }
    return (0 as i32);
}

// source line 407
unsafe extern "C" fn hif_ce_interrupt_handler(mut irq: i32, mut context: *mut core::ffi::c_void) -> u32 {
    let mut tasklet_entry: *mut ce_tasklet_entry = ((context) as *mut ce_tasklet_entry);
    hif_rtpm_check_and_request_resume(((0 as i32)) != 0);
    return ce_dispatch_interrupt((((*(tasklet_entry)).ce_id) as i32), tasklet_entry);
}

// source line 423
unsafe extern "C" fn hif_ce_srng_msi_irq_disable(mut hif_sc: *mut hif_softc, mut ce_id: i32) {
    pfrm_disable_irq_nosync((*((*(hif_sc)).qdf_dev)).dev, hif_ce_msi_map_ce_to_irq(hif_sc, ce_id));
}

// source line 436
unsafe extern "C" fn hif_ce_srng_msi_irq_enable(mut hif_sc: *mut hif_softc, mut ce_id: i32) {
    pfrm_enable_irq((*((*(hif_sc)).qdf_dev)).dev, hif_ce_msi_map_ce_to_irq(hif_sc, ce_id));
}

// source line 448
unsafe extern "C" fn hif_ce_msi_configure_irq(mut scn: *mut hif_softc) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut ce_id: i32 = 0 as i32;
    let mut irq: i32 = 0 as i32;
    let mut msi_data_start: u32 = 0 as u32;
    let mut msi_data_count: u32 = 0 as u32;
    let mut msi_irq_start: u32 = 0 as u32;
    let mut ce_sc: *mut HIF_CE_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut HIF_CE_state);
    let mut ipci_sc: *mut hif_ipci_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_ipci_softc);
    let mut wake_ce_id: u8 = 0 as u8;
    let mut irqflags: u64 = 0 as u64;
    let mut msi_data: u32 = 0 as u32;
    let mut msi_data__1: u32 = 0 as u32;
    '__lbl_free_irq: {
        ce_sc = ((scn) as *mut HIF_CE_state);
        ipci_sc = ((scn) as *mut hif_ipci_softc);
        ret = hif_get_wake_ce_id(scn, (((&raw mut (wake_ce_id))) as *mut u8));
        if (ret) != 0 {
            return ret;
        }
        ret = pld_get_user_msi_assignment((*((*(scn)).qdf_dev)).dev, ((b"CE\0".as_ptr()) as *mut u8), (((((&raw mut (msi_data_count))) as *mut u32)) as *mut i32), (((&raw mut (msi_data_start))) as *mut u32), (((&raw mut (msi_irq_start))) as *mut u32));
        if (ret) != 0 {
            return ret;
        }
        ((*(scn)).bus_ops).hif_irq_disable = Some(hif_ce_srng_msi_irq_disable);
        ((*(scn)).bus_ops).hif_irq_enable = Some(hif_ce_srng_msi_irq_enable);
        ((*(scn)).bus_ops).hif_map_ce_to_irq = Some(hif_ce_msi_map_ce_to_irq);
        {
            ce_id = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ce_id; let __nv = (__old).wrapping_add(1); ce_id = __nv; __old }; }
                if !(((((ce_id) as u32)) < ((*(scn)).ce_count))) { break '__kf_loop_1; }
                irqflags = (((128 as i32)) as u64);
                msi_data = (({ let __a: u32 = ((ce_id) as u32); let __b: u32 = msi_data_count; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }).wrapping_add(msi_irq_start));
                irq = pld_get_msi_irq((*((*(scn)).qdf_dev)).dev, msi_data);
                __qdf_trace_noop((((61 as i32)) as u32), ((b"(ce_id %d, msi_data %d, irq %d tasklet %pK)\0".as_ptr()) as *const u8), ce_id, msi_data, irq, (((((((&raw mut (*(ce_sc)).tasklets)) as *mut ce_tasklet_entry)).wrapping_offset((ce_id) as isize))) as *mut ce_tasklet_entry));
                if (!(((*((((&raw mut (*(ce_sc)).tasklets)) as *mut ce_tasklet_entry)).wrapping_offset((ce_id) as isize))).inited)) {
                    continue '__kf_loop_1;
                }
                (*((((&raw mut (*(ipci_sc)).ce_msi_irq_num)) as *mut i32)).wrapping_offset((ce_id) as isize)) = irq;
                ret = pfrm_request_irq((*((*(scn)).qdf_dev)).dev, ((irq) as u32), Some(hif_ce_interrupt_handler), irqflags, (*((((&raw mut (ce_name))) as *mut *const u8)).wrapping_offset((ce_id) as isize)), (((((((((&raw mut (*(ce_sc)).tasklets)) as *mut ce_tasklet_entry)).wrapping_offset((ce_id) as isize))) as *mut ce_tasklet_entry)) as *mut core::ffi::c_void));
                if (ret) != 0 {
                    break '__lbl_free_irq;
                }
            }
        }
        return ret;
    } // label: free_irq
    '__kf_loop_2: while ((((ce_id) > ((0 as i32)))) && (((((ce_id) as u32)) < ((*(scn)).ce_count)))) {
        { let __old = ce_id; let __nv = (__old).wrapping_sub(1); ce_id = __nv; __old };
        msi_data__1 = (({ let __a: u32 = ((ce_id) as u32); let __b: u32 = msi_data_count; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }).wrapping_add(msi_irq_start));
        irq = pld_get_msi_irq((*((*(scn)).qdf_dev)).dev, msi_data__1);
        pfrm_free_irq((*((*(scn)).qdf_dev)).dev, irq, (((((((((&raw mut (*(ce_sc)).tasklets)) as *mut ce_tasklet_entry)).wrapping_offset((ce_id) as isize))) as *mut ce_tasklet_entry)) as *mut core::ffi::c_void));
    }
    return ret;
    0 as i32
}

// source line 522
unsafe extern "C" fn hif_exec_grp_irq_disable(mut hif_ext_group: *mut hif_exec_context) {
    let mut i: i32 = 0 as i32;
    let mut scn: *mut hif_softc = (((*(hif_ext_group)).hif) as *mut hif_softc);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(hif_ext_group)).numirq))) { break '__kf_loop_1; }
            pfrm_disable_irq_nosync((*((*(scn)).qdf_dev)).dev, (((*((((&raw mut (*(hif_ext_group)).os_irq)) as *mut u32)).wrapping_offset((i) as isize))) as i32));
        }
    }
}

// source line 538
unsafe extern "C" fn hif_exec_grp_irq_enable(mut hif_ext_group: *mut hif_exec_context) {
    let mut i: i32 = 0 as i32;
    let mut scn: *mut hif_softc = (((*(hif_ext_group)).hif) as *mut hif_softc);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(hif_ext_group)).numirq))) { break '__kf_loop_1; }
            pfrm_enable_irq((*((*(scn)).qdf_dev)).dev, (((*((((&raw mut (*(hif_ext_group)).os_irq)) as *mut u32)).wrapping_offset((i) as isize))) as i32));
        }
    }
}

// source line 547
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ipci_get_irq_name(mut irq_no: i32) -> *const u8 {
    return ((b"pci-dummy\0".as_ptr()) as *const u8);
}

// source line 554
unsafe extern "C" fn hif_ipci_irq_set_affinity_hint(mut hif_ext_group: *mut hif_exec_context, mut cpumask: u32, mut perf: bool) {
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut cpus: u32 = 0 as u32;
    let mut mask_set: bool = false;
    let mut package_id: i32 = 0 as i32;
    let mut cpu_cluster: i32 = 0 as i32;
    let mut new_cpu_mask: cpumask = core::mem::zeroed::<cpumask>();
    '__lbl_apply_affinity: {
        mask_set = ((0 as i32)) != 0;
        cpu_cluster = (((if (((perf) as i32)) != 0 { ((hif_get_perf_cluster_bitmap()) as u64) } else { (1 as u64) })) as i32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(hif_ext_group)).numirq))) { break '__kf_loop_1; }
                qdf_cpumask_clear((((((((&raw mut (*(hif_ext_group)).new_cpu_mask)) as *mut cpumask)).wrapping_offset((i) as isize))) as *mut cpumask));
            }
        }
        if (((((perf) as i32)) != 0) && ((cpumask) != 0)) {
            qdf_cpumask_clear((((&raw mut (new_cpu_mask))) as *mut cpumask));
            {
                cpus = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = cpus; let __nv = (__old).wrapping_add(1); cpus = __nv; __old }; }
                    if !({ { let __v: u32 = ((find_next_bit((((&raw const (*((((((&raw mut (__cpu_online_mask))) as *mut cpumask)) as *const cpumask))).bits)) as *const u64), (((((32 as i32)) as u32)) as u64), ((cpus) as u64))) as u32); cpus = __v; __v }; ((cpus) < ((((32 as i32)) as u32))) }) { break '__kf_loop_2; }
                    if ((((((1 as u64)) << ((cpus) as u32))) & (((cpumask) as u64)))) != 0 {
                        qdf_cpumask_set_cpu(((i) as u32), (((&raw mut (new_cpu_mask))) as *mut cpumask));
                    }
                }
            }
            if (!(qdf_cpumask_empty((((((&raw mut (new_cpu_mask))) as *mut cpumask)) as *const cpumask)))) {
                {
                    i = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(hif_ext_group)).numirq))) { break '__kf_loop_3; }
                        qdf_cpumask_copy((((((((&raw mut (*(hif_ext_group)).new_cpu_mask)) as *mut cpumask)).wrapping_offset((i) as isize))) as *mut cpumask), (((((&raw mut (new_cpu_mask))) as *mut cpumask)) as *const cpumask));
                    }
                }
                mask_set = ((1 as i32)) != 0;
                break '__lbl_apply_affinity;
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(hif_ext_group)).numirq))) { break '__kf_loop_4; }
                {
                    cpus = (0 as u32);
                    let mut __kf_first_5: bool = true;
                    '__kf_loop_5: loop {
                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = cpus; let __nv = (__old).wrapping_add(1); cpus = __nv; __old }; }
                        if !({ { let __v: u32 = ((find_next_bit((((&raw const (*((((((&raw mut (__cpu_online_mask))) as *mut cpumask)) as *const cpumask))).bits)) as *const u64), (((((32 as i32)) as u32)) as u64), ((cpus) as u64))) as u32); cpus = __v; __v }; ((cpus) < ((((32 as i32)) as u32))) }) { break '__kf_loop_5; }
                        package_id = qdf_topology_physical_package_id(cpus);
                        if ((((package_id) >= ((0 as i32)))) && (((((((1 as u64)) << ((package_id) as u32))) & (((cpu_cluster) as u64)))) != 0)) {
                            qdf_cpumask_set_cpu(cpus, (((((((&raw mut (*(hif_ext_group)).new_cpu_mask)) as *mut cpumask)).wrapping_offset((i) as isize))) as *mut cpumask));
                            mask_set = ((1 as i32)) != 0;
                        }
                    }
                }
            }
        }
    } // label: apply_affinity
    {
        i = (0 as i32);
        let mut __kf_first_6: bool = true;
        '__kf_loop_6: loop {
            if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(hif_ext_group)).numirq))) && (((i) < ((25 as i32)))))) { break '__kf_loop_6; }
            if mask_set {
                ret = ((hif_affinity_mgr_set_qrg_irq_affinity((((*(hif_ext_group)).hif) as *mut hif_softc), (*((((&raw mut (*(hif_ext_group)).os_irq)) as *mut u32)).wrapping_offset((i) as isize)), (*(hif_ext_group)).grp_id, ((i) as u32), (((((((&raw mut (*(hif_ext_group)).new_cpu_mask)) as *mut cpumask)).wrapping_offset((i) as isize))) as *mut cpumask))) as i32);
                if (ret) != 0 {
                    __qdf_trace_noop((((56 as i32)) as u32), ((b"Set affinity %*pbl fails for IRQ %d \0".as_ptr()) as *const u8), nr_cpu_ids, (((&raw mut (*((((((((&raw mut (*(hif_ext_group)).new_cpu_mask)) as *mut cpumask)).wrapping_offset((i) as isize))) as *mut cpumask))).bits)) as *mut u64), (*((((&raw mut (*(hif_ext_group)).os_irq)) as *mut u32)).wrapping_offset((i) as isize)));
                }
            } else {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Offline CPU: Set affinity fails for IRQ: %d\0".as_ptr()) as *const u8), ((b"hif_ipci_irq_set_affinity_hint\0".as_ptr()) as *const u8), (*((((&raw mut (*(hif_ext_group)).os_irq)) as *mut u32)).wrapping_offset((i) as isize)));
            }
        }
    }
}

// source line 615
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ipci_set_grp_intr_affinity(mut scn: *mut hif_softc, mut grp_intr_bitmask: u32, mut cpumask: u32, mut perf: bool) {
    let mut i: i32 = 0 as i32;
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    let mut hif_ext_group: *mut hif_exec_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_exec_context);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(hif_state)).hif_num_extgroup))) { break '__kf_loop_1; }
            if (!((((((grp_intr_bitmask) as u64)) & ((((1 as u64)) << ((i) as u32))))) != 0)) {
                continue '__kf_loop_1;
            }
            hif_ext_group = (*((((&raw mut (*(hif_state)).hif_ext_group)) as *mut *mut hif_exec_context)).wrapping_offset((i) as isize));
            hif_ipci_irq_set_affinity_hint(hif_ext_group, cpumask, perf);
            qdf_atomic_set((((&raw mut (*(hif_ext_group)).force_napi_complete)) as *mut atomic_t), ((1 as i32)).wrapping_neg());
        }
    }
}

// source line 725
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ipci_configure_grp_irq(mut scn: *mut hif_softc, mut hif_ext_group: *mut hif_exec_context) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut irq: i32 = (0 as i32);
    let mut j: i32 = 0 as i32;
    (*(hif_ext_group)).irq_enable = Some(hif_exec_grp_irq_enable);
    (*(hif_ext_group)).irq_disable = Some(hif_exec_grp_irq_disable);
    (*(hif_ext_group)).irq_name = Some(hif_ipci_get_irq_name);
    (*(hif_ext_group)).work_complete = Some(hif_dummy_grp_done);
    {
        j = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as u32)) < ((*(hif_ext_group)).numirq))) { break '__kf_loop_1; }
            irq = (((*((((&raw mut (*(hif_ext_group)).irq)) as *mut u32)).wrapping_offset((j) as isize))) as i32);
            qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: request_irq = %d for grp %d\0".as_ptr()) as *const u8), ((b"hif_ipci_configure_grp_irq\0".as_ptr()) as *const u8), irq, (*(hif_ext_group)).grp_id);
            ret = pfrm_request_irq((*((*(scn)).qdf_dev)).dev, ((irq) as u32), Some(hif_ext_group_interrupt_handler), (((16512 as i32)) as u64), ((b"wlan_EXT_GRP\0".as_ptr()) as *const u8), ((hif_ext_group) as *mut core::ffi::c_void));
            if (ret) != 0 {
                qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: request_irq failed ret = %d\0".as_ptr()) as *const u8), ((b"hif_ipci_configure_grp_irq\0".as_ptr()) as *const u8), ret);
                return ((14 as i32)).wrapping_neg();
            }
            (*((((&raw mut (*(hif_ext_group)).os_irq)) as *mut u32)).wrapping_offset((j) as isize)) = ((irq) as u32);
        }
    }
    (*(hif_ext_group)).irq_requested = ((1 as i32)) != 0;
    return (0 as i32);
}

// source line 757
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_configure_irq(mut scn: *mut hif_softc) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_end: {
        ret = (0 as i32);
        if hif_is_polled_mode_enabled(((scn) as *mut hif_opaque_softc)) {
            (*(scn)).request_irq_done = ((0 as i32)) != 0;
            return (0 as i32);
        }
        ret = hif_ce_msi_configure_irq(scn);
        if ((ret) == ((0 as i32))) {
            break '__lbl_end;
        }
        if ((ret) < ((0 as i32))) {
            qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hif_ipci_configure_irq error = %d\0".as_ptr()) as *const u8), ((b"hif_configure_irq\0".as_ptr()) as *const u8), ret);
            return ret;
        }
    } // label: end
    (*(scn)).request_irq_done = ((1 as i32)) != 0;
    return (0 as i32);
    0 as i32
}

// source line 786
unsafe extern "C" fn hif_ipci_get_soc_info_pld(mut sc: *mut hif_ipci_softc, mut dev: *mut device) {
    let mut info: pld_soc_info = core::mem::zeroed::<pld_soc_info>();
    let mut scn: *mut hif_softc = ((sc) as *mut hif_softc);
    pld_get_soc_info(dev, (((&raw mut (info))) as *mut pld_soc_info));
    (*(sc)).mem = (info).v_addr;
    (((*(sc)).ce_sc).ol_sc).mem = (info).v_addr;
    (((*(sc)).ce_sc).ol_sc).mem_pa = (info).p_addr;
    (*(scn)).cmem_start = ((*((((&raw mut (info).dev_mem_info)) as *mut pld_dev_mem_info)).wrapping_offset(((0 as i32)) as isize))).start;
    (*(scn)).cmem_size = ((*((((&raw mut (info).dev_mem_info)) as *mut pld_dev_mem_info)).wrapping_offset(((0 as i32)) as isize))).size;
    ((*(scn)).target_info).target_version = (info).soc_id;
    ((*(scn)).target_info).target_revision = (0 as u32);
}

// source line 812
unsafe extern "C" fn hif_ipci_get_soc_info_nopld(mut sc: *mut hif_ipci_softc, mut dev: *mut device) {
}

// source line 823
unsafe extern "C" fn hif_is_pld_based_target(mut sc: *mut hif_ipci_softc, mut device_id: i32) -> bool {
    if (!(pld_have_platform_driver_support((*(sc)).dev))) {
        return ((0 as i32)) != 0;
    }
    match ((device_id) as i128) {
        4360 | 4368 => '__kf_sw_1: {
            return ((1 as i32)) != 0;
        },
        _ => {}
    }
    return ((0 as i32)) != 0;
}

// source line 847
unsafe extern "C" fn hif_ipci_init_deinit_ops_attach(mut sc: *mut hif_ipci_softc, mut device_id: i32) {
    if hif_is_pld_based_target(sc, device_id) {
        (*(sc)).hif_ipci_get_soc_info = Some(hif_ipci_get_soc_info_pld);
    } else {
        (*(sc)).hif_ipci_get_soc_info = Some(hif_ipci_get_soc_info_nopld);
    }
}

// source line 856
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ipci_enable_bus(mut ol_sc: *mut hif_softc, mut dev: *mut device, mut bdev: *mut core::ffi::c_void, mut bid: *const hif_bus_id, mut r#type: u32) -> u32 {
    let mut ret: i32 = (0 as i32);
    let mut hif_type: u32 = 0 as u32;
    let mut target_type: u32 = 0 as u32;
    let mut sc: *mut hif_ipci_softc = ((ol_sc) as *mut hif_ipci_softc);
    let mut hif_hdl: *mut hif_opaque_softc = ((ol_sc) as *mut hif_opaque_softc);
    let mut revision_id: u16 = (0 as u16);
    let mut tgt_info: *mut hif_target_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_target_info);
    let mut device_id: i32 = (4368 as i32);
    if (!(!(ol_sc).is_null())) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hif_ctx is NULL\0".as_ptr()) as *const u8), ((b"hif_ipci_enable_bus\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    ret = qdf_set_dma_coherent_mask(dev, (((37 as i32)) as u8));
    if (ret) != 0 {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set dma mask error = %d\0".as_ptr()) as *const u8), ((b"hif_ipci_enable_bus\0".as_ptr()) as *const u8), ret);
        return qdf_status_from_os_return(ret);
    }
    (*(sc)).dev = dev;
    tgt_info = hif_get_target_info_handle(hif_hdl);
    hif_ipci_init_deinit_ops_attach(sc, device_id);
    (((*(sc)).hif_ipci_get_soc_info).unwrap_unchecked())(sc, dev);
    __qdf_trace_noop((((61 as i32)) as u32), ((b"hif_enable_pci done\0".as_ptr()) as *const u8));
    ret = hif_get_device_type(((device_id) as u32), ((revision_id) as u32), (((&raw mut (hif_type))) as *mut u32), (((&raw mut (target_type))) as *mut u32));
    if ((ret) < ((0 as i32))) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid device id/revision_id\0".as_ptr()) as *const u8), ((b"hif_ipci_enable_bus\0".as_ptr()) as *const u8));
        return (((10 as i32)) as u32);
    }
    __qdf_trace_noop((((61 as i32)) as u32), ((b"hif_type = 0x%x, target_type = 0x%x\0".as_ptr()) as *const u8), hif_type, target_type);
    hif_register_tbl_attach(ol_sc, hif_type);
    hif_target_register_tbl_attach(ol_sc, target_type);
    (*(sc)).use_register_windowing = ((0 as i32)) != 0;
    (*(tgt_info)).target_type = target_type;
    if (!(((*(ol_sc)).mem_pa) != 0)) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BAR0 uninitialized\0".as_ptr()) as *const u8), ((b"hif_ipci_enable_bus\0".as_ptr()) as *const u8));
        return (((10 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 909
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ipci_needs_bmi(mut scn: *mut hif_softc) -> bool {
    return (!(ce_srng_based(scn)));
}

// source line 915
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_force_wake_request(mut hif_handle: *mut hif_opaque_softc) -> i32 {
    let mut scn: *mut hif_softc = ((hif_handle) as *mut hif_softc);
    let mut ipci_scn: *mut hif_ipci_softc = ((scn) as *mut hif_ipci_softc);
    let mut start_time: u32 = 0 as u32;
    let mut curr_time: u32 = 0 as u32;
    let mut end_time: u32 = 0 as u32;
    if qdf_is_fw_down() {
        qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: F.W is down failed to send force wake request\0".as_ptr()) as *const u8), ((b"hif_force_wake_request\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (pld_force_wake_request((*((*(scn)).qdf_dev)).dev)) != 0 {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: force wake request send failed\0".as_ptr()) as *const u8), ((b"hif_force_wake_request\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    {
        { let __lp = ((&raw mut ((*(ipci_scn)).stats).mhi_force_wake_request_vote)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
    }
    start_time = { let __v: u32 = qdf_system_ticks_to_msecs(qdf_system_ticks()); curr_time = __v; __v };
    end_time = ((start_time).wrapping_add((((1000 as i32)) as u32)));
    '__kf_loop_1: while (((!((pld_is_device_awake((*((*(scn)).qdf_dev)).dev)) != 0))) && (((((((end_time).wrapping_sub(curr_time))) as i32)) > ((0 as i32))))) {
        if (((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0 {
            qdf_mdelay((5 as i32));
        } else {
            qdf_sleep_uninterruptible((((5 as i32)) as u32));
        }
        curr_time = qdf_system_ticks_to_msecs(qdf_system_ticks());
    }
    if ((pld_is_device_awake((*((*(scn)).qdf_dev)).dev)) <= ((0 as i32))) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to wake up mhi, start time %u end time %u current time %u ref count %d\0".as_ptr()) as *const u8), ((b"hif_force_wake_request\0".as_ptr()) as *const u8), start_time, end_time, curr_time, pld_is_device_awake((*((*(scn)).qdf_dev)).dev));
        {
            { let __lp = ((&raw mut ((*(ipci_scn)).stats).mhi_force_wake_failure)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
        }
        hif_force_wake_release(hif_handle);
        return ((22 as i32)).wrapping_neg();
    }
    {
        { let __lp = ((&raw mut ((*(ipci_scn)).stats).mhi_force_wake_success)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut ((*(ipci_scn)).stats).soc_force_wake_success)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
    }
    return (0 as i32);
}

// source line 961
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_force_wake_release(mut hif_handle: *mut hif_opaque_softc) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut scn: *mut hif_softc = ((hif_handle) as *mut hif_softc);
    let mut ipci_scn: *mut hif_ipci_softc = ((scn) as *mut hif_ipci_softc);
    if qdf_is_fw_down() {
        {
            { let __lp = ((&raw mut ((*(ipci_scn)).stats).mhi_force_wake_release_failure)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
        }
        qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: F.W is recovering/down skip successful force_wake_release\0".as_ptr()) as *const u8), ((b"hif_force_wake_release\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    ret = pld_force_wake_release((*((*(scn)).qdf_dev)).dev);
    if (ret) != 0 {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: force wake release failure\0".as_ptr()) as *const u8), ((b"hif_force_wake_release\0".as_ptr()) as *const u8));
        {
            { let __lp = ((&raw mut ((*(ipci_scn)).stats).mhi_force_wake_release_failure)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
        }
        return ret;
    }
    {
        { let __lp = ((&raw mut ((*(ipci_scn)).stats).mhi_force_wake_release_success)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut ((*(ipci_scn)).stats).soc_force_wake_release_success)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
    }
    return (0 as i32);
}

// source line 986
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_print_ipci_stats(mut ipci_handle: *mut hif_ipci_softc) {
    __qdf_trace_noop((((61 as i32)) as u32), ((b"mhi_force_wake_request_vote: %d\0".as_ptr()) as *const u8), ((*(ipci_handle)).stats).mhi_force_wake_request_vote);
    __qdf_trace_noop((((61 as i32)) as u32), ((b"mhi_force_wake_failure: %d\0".as_ptr()) as *const u8), ((*(ipci_handle)).stats).mhi_force_wake_failure);
    __qdf_trace_noop((((61 as i32)) as u32), ((b"mhi_force_wake_success: %d\0".as_ptr()) as *const u8), ((*(ipci_handle)).stats).mhi_force_wake_success);
    __qdf_trace_noop((((61 as i32)) as u32), ((b"soc_force_wake_register_write_success: %d\0".as_ptr()) as *const u8), ((*(ipci_handle)).stats).soc_force_wake_register_write_success);
    __qdf_trace_noop((((61 as i32)) as u32), ((b"soc_force_wake_failure: %d\0".as_ptr()) as *const u8), ((*(ipci_handle)).stats).soc_force_wake_failure);
    __qdf_trace_noop((((61 as i32)) as u32), ((b"soc_force_wake_success: %d\0".as_ptr()) as *const u8), ((*(ipci_handle)).stats).soc_force_wake_success);
    __qdf_trace_noop((((61 as i32)) as u32), ((b"mhi_force_wake_release_failure: %d\0".as_ptr()) as *const u8), ((*(ipci_handle)).stats).mhi_force_wake_release_failure);
    __qdf_trace_noop((((61 as i32)) as u32), ((b"mhi_force_wake_release_success: %d\0".as_ptr()) as *const u8), ((*(ipci_handle)).stats).mhi_force_wake_release_success);
    __qdf_trace_noop((((61 as i32)) as u32), ((b"oc_force_wake_release_success: %d\0".as_ptr()) as *const u8), ((*(ipci_handle)).stats).soc_force_wake_release_success);
}

// source line 1011
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_prevent_link_low_power_states(mut hif: *mut hif_opaque_softc) -> i32 {
    let mut scn: *mut hif_softc = ((hif) as *mut hif_softc);
    let mut ipci_scn: *mut hif_ipci_softc = ((scn) as *mut hif_ipci_softc);
    let mut start_time: u32 = (0 as u32);
    let mut curr_time: u32 = (0 as u32);
    let mut count: u32 = (0 as u32);
    if ((pld_is_pci_ep_awake((*((*(scn)).qdf_dev)).dev)) == (((524 as i32)).wrapping_neg())) {
        return (0 as i32);
    }
    if hif_is_ep_vote_access_disabled(scn) {
        qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: EP access disabled in flight skip vote\0".as_ptr()) as *const u8), ((b"hif_prevent_link_low_power_states\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    start_time = { let __v: u32 = qdf_system_ticks_to_msecs(qdf_system_ticks()); curr_time = __v; __v };
    '__kf_loop_1: while (((pld_is_pci_ep_awake((*((*(scn)).qdf_dev)).dev)) != 0) && (((curr_time) <= (((start_time).wrapping_add((((10 as i32)) as u32))))))) {
        if ((count) < ((((3 as i32)) as u32))) {
            qdf_udelay((50 as i32));
            { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
        } else {
            qdf_sleep_us((((50 as i32)) as u32));
        }
        curr_time = qdf_system_ticks_to_msecs(qdf_system_ticks());
    }
    if (pld_is_pci_ep_awake((*((*(scn)).qdf_dev)).dev)) != 0 {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  EP state reset is not done to prevent l1\0".as_ptr()) as *const u8), ((b"hif_prevent_link_low_power_states\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        { let __lp = ((&raw mut (*(ipci_scn)).ep_awake_reset_fail)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return (0 as i32);
    }
    if (pld_prevent_l1((*((*(scn)).qdf_dev)).dev)) != 0 {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pld prevent l1 failed\0".as_ptr()) as *const u8), ((b"hif_prevent_link_low_power_states\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        { let __lp = ((&raw mut (*(ipci_scn)).prevent_l1_fail)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return (0 as i32);
    }
    count = (0 as u32);
    (*(ipci_scn)).prevent_l1 = ((1 as i32)) != 0;
    start_time = { let __v: u32 = qdf_system_ticks_to_msecs(qdf_system_ticks()); curr_time = __v; __v };
    '__kf_loop_2: while (((!((pld_is_pci_ep_awake((*((*(scn)).qdf_dev)).dev)) != 0))) && (((curr_time) <= (((start_time).wrapping_add((((10 as i32)) as u32))))))) {
        if ((count) < ((((3 as i32)) as u32))) {
            qdf_udelay((50 as i32));
            { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
        } else {
            qdf_sleep_us((((200 as i32)) as u32));
        }
        curr_time = qdf_system_ticks_to_msecs(qdf_system_ticks());
    }
    if ((pld_is_pci_ep_awake((*((*(scn)).qdf_dev)).dev)) <= ((0 as i32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to wakeup pci ep\0".as_ptr()) as *const u8), ((b"hif_prevent_link_low_power_states\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        { let __lp = ((&raw mut (*(ipci_scn)).ep_awake_set_fail)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return (0 as i32);
    }
    return (0 as i32);
}

// source line 1075
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_allow_link_low_power_states(mut hif: *mut hif_opaque_softc) {
    let mut scn: *mut hif_softc = ((hif) as *mut hif_softc);
    let mut ipci_scn: *mut hif_ipci_softc = ((scn) as *mut hif_ipci_softc);
    if core::hint::likely((*(ipci_scn)).prevent_l1) {
        pld_allow_l1((*((*(scn)).qdf_dev)).dev);
        (*(ipci_scn)).prevent_l1 = ((0 as i32)) != 0;
    }
}

// source line 1088
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ipci_enable_grp_irqs(mut scn: *mut hif_softc) -> i32 {
    let mut ipci_scn: *mut hif_ipci_softc = ((scn) as *mut hif_ipci_softc);
    let mut status: i32 = 0 as i32;
    if (!((*(ipci_scn)).grp_irqs_disabled)) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unbalanced group IRQs Enable called\0".as_ptr()) as *const u8), ((b"hif_ipci_enable_grp_irqs\0".as_ptr()) as *const u8));
        {
            {
                { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"0\0".as_ptr()) as *mut u8), ((b"hif_ipci_enable_grp_irqs\0".as_ptr()) as *const u8), ((b"cmn/hif/src/ipcie/if_ipci.c\0".as_ptr()) as *mut u8), (1095 as i32)) };
                dump_stack();
                {
                    {
                    }
                }
            }
        }
    }
    status = hif_apps_grp_irqs_enable(((scn) as *mut hif_opaque_softc));
    if (!((status) != 0)) {
        (*(ipci_scn)).grp_irqs_disabled = ((0 as i32)) != 0;
    }
    return status;
}

// source line 1105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ipci_disable_grp_irqs(mut scn: *mut hif_softc) -> i32 {
    let mut ipci_scn: *mut hif_ipci_softc = ((scn) as *mut hif_ipci_softc);
    let mut status: i32 = 0 as i32;
    if (*(ipci_scn)).grp_irqs_disabled {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unbalanced group IRQs disable called\0".as_ptr()) as *const u8), ((b"hif_ipci_disable_grp_irqs\0".as_ptr()) as *const u8));
        {
            {
                { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"0\0".as_ptr()) as *mut u8), ((b"hif_ipci_disable_grp_irqs\0".as_ptr()) as *const u8), ((b"cmn/hif/src/ipcie/if_ipci.c\0".as_ptr()) as *mut u8), (1112 as i32)) };
                dump_stack();
                {
                    {
                    }
                }
            }
        }
    }
    status = hif_apps_grp_irqs_disable(((scn) as *mut hif_opaque_softc));
    if (!((status) != 0)) {
        (*(ipci_scn)).grp_irqs_disabled = ((1 as i32)) != 0;
    }
    return status;
}

