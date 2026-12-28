// ===========================================================================
// LAYER 1: Module Core Logic — multibus
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/dispatcher/multibus.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_target_sleep_state_adjust: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_target_sleep_state_adjust ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_irq_enable: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_irq_enable ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_bus_get_device_handle: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_bus_get_device_handle ; .previous");

// source line 45
unsafe extern "C" fn hif_initialize_default_ops(mut hif_sc: *mut hif_softc) {
    let mut bus_ops: *mut hif_bus_ops = (((&raw mut (*(hif_sc)).bus_ops)) as *mut hif_bus_ops);
    (*(bus_ops)).hif_bus_close = (Option::<unsafe extern "C" fn(*mut hif_softc)>::None);
    (*(bus_ops)).hif_display_stats = Some(hif_dummy_display_stats);
    (*(bus_ops)).hif_clear_stats = Some(hif_dummy_clear_stats);
    (*(bus_ops)).hif_set_bundle_mode = Some(hif_dummy_set_bundle_mode);
    (*(bus_ops)).hif_bus_reset_resume = Some(hif_dummy_bus_reset_resume);
    (*(bus_ops)).hif_bus_suspend_noirq = Some(hif_dummy_bus_suspend_noirq);
    (*(bus_ops)).hif_bus_resume_noirq = Some(hif_dummy_bus_resume_noirq);
    (*(bus_ops)).hif_bus_early_suspend = Some(hif_dummy_bus_suspend);
    (*(bus_ops)).hif_bus_late_resume = Some(hif_dummy_bus_resume);
    (*(bus_ops)).hif_map_ce_to_irq = Some(hif_dummy_map_ce_to_irq);
    (*(bus_ops)).hif_grp_irq_configure = Some(hif_dummy_grp_irq_configure);
    (*(bus_ops)).hif_grp_irq_deconfigure = Some(hif_dummy_grp_irq_deconfigure);
    (*(bus_ops)).hif_config_irq_affinity = Some(hif_dummy_config_irq_affinity);
    (*(bus_ops)).hif_config_irq_by_ceid = Some(hif_dummy_config_irq_by_ceid);
    (*(bus_ops)).hif_enable_grp_irqs = Some(hif_dummy_enable_grp_irqs);
    (*(bus_ops)).hif_disable_grp_irqs = Some(hif_dummy_enable_grp_irqs);
    (*(bus_ops)).hif_config_irq_clear_cpu_affinity = Some(hif_dummy_config_irq_clear_cpu_affinity);
    (*(bus_ops)).hif_set_grp_intr_affinity = Some(hif_dummy_set_grp_intr_affinity);
    (*(bus_ops)).hif_affinity_mgr_set_affinity = Some(hif_dummy_affinity_mgr_set_affinity);
    (*(bus_ops)).hif_bus_get_device_handle = Some(hif_dummy_bus_get_device_handle);
}

// source line 93
unsafe extern "C" fn hif_verify_basic_ops(mut hif_sc: *mut hif_softc) -> u32 {
    let mut bus_ops: *mut hif_bus_ops = (((&raw mut (*(hif_sc)).bus_ops)) as *mut hif_bus_ops);
    let mut ops_array: *mut *mut core::ffi::c_void = ((((bus_ops) as *mut core::ffi::c_void)) as *mut *mut core::ffi::c_void);
    let mut status: u32 = (0 as u32);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((50 as u64)))) { break '__kf_loop_1; }
            if (!(!((*(ops_array).wrapping_offset((i) as isize))).is_null())) {
                qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ops_array[%d] is null\0".as_ptr()) as *const u8), ((b"hif_verify_basic_ops\0".as_ptr()) as *const u8), i);
                status = (((11 as i32)) as u32);
            }
        }
    }
    return status;
}

// source line 115
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_bus_get_context_size(mut bus_type: i32) -> i32 {
    match ((bus_type) as i128) {
        0 => '__kf_sw_1: {
            return hif_pci_get_context_size();
        },
        6 => '__kf_sw_1: {
            return hif_ipci_get_context_size();
        },
        1 => '__kf_sw_1: {
            return hif_ahb_get_context_size();
        },
        2 => '__kf_sw_1: {
            return hif_snoc_get_context_size();
        },
        4 => '__kf_sw_1: {
            return hif_sdio_get_context_size();
        },
        5 => '__kf_sw_1: {
            return hif_usb_get_context_size();
        },
        _ => '__kf_sw_1: {
            return (0 as i32);
        },
    }
    0 as i32
}

// source line 142
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_bus_open(mut hif_sc: *mut hif_softc, mut bus_type: i32) -> u32 {
    let mut status: u32 = (((4 as i32)) as u32);
    hif_initialize_default_ops(hif_sc);
    match ((bus_type) as i128) {
        0 => '__kf_sw_1: {
            status = hif_initialize_pci_ops(hif_sc);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            status = hif_initialize_ipci_ops(hif_sc);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            status = hif_initialize_snoc_ops((((&raw mut (*(hif_sc)).bus_ops)) as *mut hif_bus_ops));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            status = hif_initialize_ahb_ops((((&raw mut (*(hif_sc)).bus_ops)) as *mut hif_bus_ops));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            status = hif_initialize_sdio_ops(hif_sc);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            status = hif_initialize_usb_ops((((&raw mut (*(hif_sc)).bus_ops)) as *mut hif_bus_ops));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = (((11 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: bus_type: %d not supported\0".as_ptr()) as *const u8), ((b"hif_bus_open\0".as_ptr()) as *const u8), bus_type);
        return status;
    }
    status = hif_verify_basic_ops(hif_sc);
    if ((status) != ((0 as u32))) {
        return status;
    }
    return ((((*(hif_sc)).bus_ops).hif_bus_open).unwrap_unchecked())(hif_sc, bus_type);
}

// source line 189
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_bus_close(mut hif_sc: *mut hif_softc) {
    ((((*(hif_sc)).bus_ops).hif_bus_close).unwrap_unchecked())(hif_sc);
}

// source line 201
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_bus_prevent_linkdown(mut hif_sc: *mut hif_softc, mut flag: bool) {
    ((((*(hif_sc)).bus_ops).hif_bus_prevent_linkdown).unwrap_unchecked())(hif_sc, flag);
}

// source line 207
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_reset_soc(mut hif_ctx: *mut hif_opaque_softc) {
    let mut hif_sc: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    ((((*(hif_sc)).bus_ops).hif_reset_soc).unwrap_unchecked())(hif_sc);
}

// source line 214
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_bus_early_suspend(mut hif_ctx: *mut hif_opaque_softc) -> i32 {
    let mut hif_sc: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    return ((((*(hif_sc)).bus_ops).hif_bus_early_suspend).unwrap_unchecked())(hif_sc);
}

// source line 221
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_bus_late_resume(mut hif_ctx: *mut hif_opaque_softc) -> i32 {
    let mut hif_sc: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    return ((((*(hif_sc)).bus_ops).hif_bus_late_resume).unwrap_unchecked())(hif_sc);
}

// source line 228
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_bus_suspend(mut hif_ctx: *mut hif_opaque_softc) -> i32 {
    let mut hif_sc: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    return ((((*(hif_sc)).bus_ops).hif_bus_suspend).unwrap_unchecked())(hif_sc);
}

// source line 235
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_bus_resume(mut hif_ctx: *mut hif_opaque_softc) -> i32 {
    let mut hif_sc: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    return ((((*(hif_sc)).bus_ops).hif_bus_resume).unwrap_unchecked())(hif_sc);
}

// source line 242
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_bus_suspend_noirq(mut hif_ctx: *mut hif_opaque_softc) -> i32 {
    let mut hif_sc: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    return ((((*(hif_sc)).bus_ops).hif_bus_suspend_noirq).unwrap_unchecked())(hif_sc);
}

// source line 249
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_bus_resume_noirq(mut hif_ctx: *mut hif_opaque_softc) -> i32 {
    let mut hif_sc: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    return ((((*(hif_sc)).bus_ops).hif_bus_resume_noirq).unwrap_unchecked())(hif_sc);
}

// source line 256
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_target_sleep_state_adjust(mut hif_sc: *mut hif_softc, mut sleep_ok: bool, mut wait_for_it: bool) -> i32 {
    return ((((*(hif_sc)).bus_ops).hif_target_sleep_state_adjust).unwrap_unchecked())(hif_sc, sleep_ok, wait_for_it);
}

// source line 264
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_disable_isr(mut hif_hdl: *mut hif_opaque_softc) {
    let mut hif_sc: *mut hif_softc = ((hif_hdl) as *mut hif_softc);
    ((((*(hif_sc)).bus_ops).hif_disable_isr).unwrap_unchecked())(hif_sc);
}

// source line 271
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_nointrs(mut hif_sc: *mut hif_softc) {
    ((((*(hif_sc)).bus_ops).hif_nointrs).unwrap_unchecked())(hif_sc);
}

// source line 276
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_enable_bus(mut hif_sc: *mut hif_softc, mut dev: *mut device, mut bdev: *mut core::ffi::c_void, mut bid: *const hif_bus_id, mut r#type: u32) -> u32 {
    return ((((*(hif_sc)).bus_ops).hif_enable_bus).unwrap_unchecked())(hif_sc, dev, bdev, bid, r#type);
}

// source line 283
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_disable_bus(mut hif_sc: *mut hif_softc) {
    ((((*(hif_sc)).bus_ops).hif_disable_bus).unwrap_unchecked())(hif_sc);
}

// source line 288
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_bus_configure(mut hif_sc: *mut hif_softc) -> i32 {
    return ((((*(hif_sc)).bus_ops).hif_bus_configure).unwrap_unchecked())(hif_sc);
}

// source line 293
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_get_config_item(mut hif_ctx: *mut hif_opaque_softc, mut opcode: i32, mut config: *mut core::ffi::c_void, mut config_len: u32) -> u32 {
    let mut hif_sc: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    return ((((*(hif_sc)).bus_ops).hif_get_config_item).unwrap_unchecked())(hif_sc, opcode, config, config_len);
}

// source line 302
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_set_mailbox_swap(mut hif_ctx: *mut hif_opaque_softc) {
    let mut hif_sc: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    ((((*(hif_sc)).bus_ops).hif_set_mailbox_swap).unwrap_unchecked())(hif_sc);
}

// source line 309
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_claim_device(mut hif_ctx: *mut hif_opaque_softc) {
    let mut hif_sc: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    ((((*(hif_sc)).bus_ops).hif_claim_device).unwrap_unchecked())(hif_sc);
}

// source line 316
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_shutdown_device(mut hif_ctx: *mut hif_opaque_softc) {
    let mut hif_sc: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    ((((*(hif_sc)).bus_ops).hif_shutdown_device).unwrap_unchecked())(hif_sc);
}

// source line 323
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_stop(mut hif_ctx: *mut hif_opaque_softc) {
    let mut hif_sc: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    ((((*(hif_sc)).bus_ops).hif_stop).unwrap_unchecked())(hif_sc);
}

// source line 330
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_cancel_deferred_target_sleep(mut hif_sc: *mut hif_softc) {
    ((((*(hif_sc)).bus_ops).hif_cancel_deferred_target_sleep).unwrap_unchecked())(hif_sc);
    return;
}

// source line 335
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_irq_enable(mut hif_sc: *mut hif_softc, mut irq_id: i32) {
    ((((*(hif_sc)).bus_ops).hif_irq_enable).unwrap_unchecked())(hif_sc, irq_id);
}

// source line 341
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_irq_disable(mut hif_sc: *mut hif_softc, mut irq_id: i32) {
    ((((*(hif_sc)).bus_ops).hif_irq_disable).unwrap_unchecked())(hif_sc, irq_id);
}

// source line 346
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_grp_irq_configure(mut hif_sc: *mut hif_softc, mut hif_exec: *mut hif_exec_context) -> i32 {
    return ((((*(hif_sc)).bus_ops).hif_grp_irq_configure).unwrap_unchecked())(hif_sc, hif_exec);
}

// source line 352
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_grp_irq_deconfigure(mut hif_sc: *mut hif_softc) {
    ((((*(hif_sc)).bus_ops).hif_grp_irq_deconfigure).unwrap_unchecked())(hif_sc);
}

// source line 357
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_dump_registers(mut hif_hdl: *mut hif_opaque_softc) -> i32 {
    let mut hif_sc: *mut hif_softc = ((hif_hdl) as *mut hif_softc);
    return ((((*(hif_sc)).bus_ops).hif_dump_registers).unwrap_unchecked())(hif_sc);
}

// source line 364
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_dump_target_memory(mut hif_hdl: *mut hif_opaque_softc, mut ramdump_base: *mut core::ffi::c_void, mut address: u32, mut size: u32) {
    let mut hif_sc: *mut hif_softc = ((hif_hdl) as *mut hif_softc);
    ((((*(hif_sc)).bus_ops).hif_dump_target_memory).unwrap_unchecked())(hif_sc, ramdump_base, address, size);
}

// source line 374
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ipa_get_ce_resource(mut hif_hdl: *mut hif_opaque_softc, mut ce_sr: *mut *mut qdf_shared_mem, mut ce_sr_ring_size: *mut u32, mut ce_reg_paddr: *mut u64) {
    let mut hif_sc: *mut hif_softc = ((hif_hdl) as *mut hif_softc);
    ((((*(hif_sc)).bus_ops).hif_ipa_get_ce_resource).unwrap_unchecked())(hif_sc, ce_sr, ce_sr_ring_size, ce_reg_paddr);
}

// source line 385
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_mask_interrupt_call(mut hif_hdl: *mut hif_opaque_softc) {
    let mut hif_sc: *mut hif_softc = ((hif_hdl) as *mut hif_softc);
    ((((*(hif_sc)).bus_ops).hif_mask_interrupt_call).unwrap_unchecked())(hif_sc);
}

// source line 392
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_display_bus_stats(mut scn: *mut hif_opaque_softc) {
    let mut hif_sc: *mut hif_softc = ((scn) as *mut hif_softc);
    ((((*(hif_sc)).bus_ops).hif_display_stats).unwrap_unchecked())(hif_sc);
}

// source line 399
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_clear_bus_stats(mut scn: *mut hif_opaque_softc) {
    let mut hif_sc: *mut hif_softc = ((scn) as *mut hif_softc);
    ((((*(hif_sc)).bus_ops).hif_clear_stats).unwrap_unchecked())(hif_sc);
}

// source line 415
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_enable_power_management(mut hif_hdl: *mut hif_opaque_softc, mut is_packet_log_enabled: bool) {
    let mut hif_sc: *mut hif_softc = ((hif_hdl) as *mut hif_softc);
    ((((*(hif_sc)).bus_ops).hif_enable_power_management).unwrap_unchecked())(hif_sc, is_packet_log_enabled);
}

// source line 432
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_disable_power_management(mut hif_hdl: *mut hif_opaque_softc) {
    let mut hif_sc: *mut hif_softc = ((hif_hdl) as *mut hif_softc);
    ((((*(hif_sc)).bus_ops).hif_disable_power_management).unwrap_unchecked())(hif_sc);
}

// source line 447
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_set_bundle_mode(mut scn: *mut hif_opaque_softc, mut enabled: bool, mut rx_bundle_cnt: i32) {
    let mut hif_sc: *mut hif_softc = ((scn) as *mut hif_softc);
    ((((*(hif_sc)).bus_ops).hif_set_bundle_mode).unwrap_unchecked())(hif_sc, enabled, rx_bundle_cnt);
}

// source line 465
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_bus_reset_resume(mut scn: *mut hif_opaque_softc) -> i32 {
    let mut hif_sc: *mut hif_softc = ((scn) as *mut hif_softc);
    return ((((*(hif_sc)).bus_ops).hif_bus_reset_resume).unwrap_unchecked())(hif_sc);
}

// source line 472
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_apps_irqs_disable(mut hif_ctx: *mut hif_opaque_softc) -> i32 {
    let mut scn: *mut hif_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_softc);
    let mut i: i32 = 0 as i32;
    {
        if (!(!(hif_ctx).is_null())) {
        }
    }
    scn = ((hif_ctx) as *mut hif_softc);
    if (!(!(scn).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if pld_is_one_msi((*((*(scn)).qdf_dev)).dev) {
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u32)) < ((*(scn)).ce_count))) { break '__kf_loop_1; }
            let mut irq: i32 = ((((*(scn)).bus_ops).hif_map_ce_to_irq).unwrap_unchecked())(scn, i);
            if ((irq) != ((*(scn)).wake_irq)) {
                disable_irq(((irq) as u32));
            }
        }
    }
    return (0 as i32);
}

// source line 496
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_apps_irqs_enable(mut hif_ctx: *mut hif_opaque_softc) -> i32 {
    let mut scn: *mut hif_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_softc);
    let mut i: i32 = 0 as i32;
    {
        if (!(!(hif_ctx).is_null())) {
        }
    }
    scn = ((hif_ctx) as *mut hif_softc);
    if (!(!(scn).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if pld_is_one_msi((*((*(scn)).qdf_dev)).dev) {
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u32)) < ((*(scn)).ce_count))) { break '__kf_loop_1; }
            let mut irq: i32 = ((((*(scn)).bus_ops).hif_map_ce_to_irq).unwrap_unchecked())(scn, i);
            if ((irq) != ((*(scn)).wake_irq)) {
                enable_irq(((irq) as u32));
            }
        }
    }
    return (0 as i32);
}

// source line 520
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_apps_wake_irq_disable(mut hif_ctx: *mut hif_opaque_softc) -> i32 {
    let mut scn: *mut hif_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_softc);
    {
        if (!(!(hif_ctx).is_null())) {
        }
    }
    scn = ((hif_ctx) as *mut hif_softc);
    if (!(!(scn).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    disable_irq((((*(scn)).wake_irq) as u32));
    return (0 as i32);
}

// source line 534
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_apps_wake_irq_enable(mut hif_ctx: *mut hif_opaque_softc) -> i32 {
    let mut scn: *mut hif_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_softc);
    {
        if (!(!(hif_ctx).is_null())) {
        }
    }
    scn = ((hif_ctx) as *mut hif_softc);
    if (!(!(scn).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    enable_irq((((*(scn)).wake_irq) as u32));
    return (0 as i32);
}

// source line 548
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_apps_disable_irq_wake(mut hif_ctx: *mut hif_opaque_softc) -> i32 {
    let mut scn: *mut hif_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_softc);
    {
        if (!(!(hif_ctx).is_null())) {
        }
    }
    scn = ((hif_ctx) as *mut hif_softc);
    if (!(!(scn).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    return disable_irq_wake((((*(scn)).wake_irq) as u32));
}

// source line 560
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_apps_enable_irq_wake(mut hif_ctx: *mut hif_opaque_softc) -> i32 {
    let mut scn: *mut hif_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_softc);
    {
        if (!(!(hif_ctx).is_null())) {
        }
    }
    scn = ((hif_ctx) as *mut hif_softc);
    if (!(!(scn).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    return enable_irq_wake((((*(scn)).wake_irq) as u32));
}

// source line 572
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_apps_disable_irqs_except_wake_irq(mut hif_ctx: *mut hif_opaque_softc) -> i32 {
    let mut scn: *mut hif_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_softc);
    let mut i: i32 = 0 as i32;
    {
        if (!(!(hif_ctx).is_null())) {
        }
    }
    scn = ((hif_ctx) as *mut hif_softc);
    if (!(!(scn).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u32)) < ((*(scn)).ce_count))) { break '__kf_loop_1; }
            let mut irq: i32 = ((((*(scn)).bus_ops).hif_map_ce_to_irq).unwrap_unchecked())(scn, i);
            if ((irq) != ((*(scn)).wake_irq)) {
                disable_irq(((irq) as u32));
            }
        }
    }
    return (0 as i32);
}

// source line 592
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_apps_enable_irqs_except_wake_irq(mut hif_ctx: *mut hif_opaque_softc) -> i32 {
    let mut scn: *mut hif_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_softc);
    let mut i: i32 = 0 as i32;
    {
        if (!(!(hif_ctx).is_null())) {
        }
    }
    scn = ((hif_ctx) as *mut hif_softc);
    if (!(!(scn).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u32)) < ((*(scn)).ce_count))) { break '__kf_loop_1; }
            let mut irq: i32 = ((((*(scn)).bus_ops).hif_map_ce_to_irq).unwrap_unchecked())(scn, i);
            if ((irq) != ((*(scn)).wake_irq)) {
                enable_irq(((irq) as u32));
            }
        }
    }
    return (0 as i32);
}

// source line 622
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_config_irq_affinity(mut hif_sc: *mut hif_softc) {
    ((((*(hif_sc)).bus_ops).hif_config_irq_affinity).unwrap_unchecked())(hif_sc);
}

// source line 627
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_config_irq_by_ceid(mut hif_sc: *mut hif_softc, mut ce_id: i32) -> i32 {
    return ((((*(hif_sc)).bus_ops).hif_config_irq_by_ceid).unwrap_unchecked())(hif_sc, ce_id);
}

// source line 646
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_log_bus_info(mut hif_sc: *mut hif_softc, mut data: *mut u8, mut offset: *mut u32) -> bool {
    if (((*(hif_sc)).bus_ops).hif_log_bus_info).is_some() {
        return ((((*(hif_sc)).bus_ops).hif_log_bus_info).unwrap_unchecked())(hif_sc, data, offset);
    }
    return ((0 as i32)) != 0;
}

// source line 656
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_apps_grp_irqs_enable(mut hif_ctx: *mut hif_opaque_softc) -> i32 {
    let mut hif_exec: *mut hif_exec_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_exec_context);
    let mut scn: *mut hif_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_softc);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    {
        if (!(!(hif_ctx).is_null())) {
        }
    }
    scn = ((hif_ctx) as *mut hif_softc);
    if (!(!(scn).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((18 as i32)))) { break '__kf_loop_1; }
            hif_exec = hif_exec_get_ctx(hif_ctx, ((i) as u8));
            if (!(!(hif_exec).is_null())) {
                continue '__kf_loop_1;
            }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < ((*(hif_exec)).numirq))) { break '__kf_loop_2; }
                    pfrm_enable_irq((*((*(scn)).qdf_dev)).dev, (((*((((&raw mut (*(hif_exec)).os_irq)) as *mut u32)).wrapping_offset((j) as isize))) as i32));
                }
            }
        }
    }
    return (0 as i32);
}

// source line 680
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_apps_grp_irqs_disable(mut hif_ctx: *mut hif_opaque_softc) -> i32 {
    let mut hif_exec: *mut hif_exec_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_exec_context);
    let mut scn: *mut hif_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_softc);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    {
        if (!(!(hif_ctx).is_null())) {
        }
    }
    scn = ((hif_ctx) as *mut hif_softc);
    if (!(!(scn).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((18 as i32)))) { break '__kf_loop_1; }
            hif_exec = hif_exec_get_ctx(hif_ctx, ((i) as u8));
            if (!(!(hif_exec).is_null())) {
                continue '__kf_loop_1;
            }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < ((*(hif_exec)).numirq))) { break '__kf_loop_2; }
                    pfrm_disable_irq((*((*(scn)).qdf_dev)).dev, (((*((((&raw mut (*(hif_exec)).os_irq)) as *mut u32)).wrapping_offset((j) as isize))) as i32));
                }
            }
        }
    }
    return (0 as i32);
}

// source line 704
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_disable_grp_irqs(mut scn: *mut hif_opaque_softc) -> i32 {
    let mut hif_sc: *mut hif_softc = ((scn) as *mut hif_softc);
    return ((((*(hif_sc)).bus_ops).hif_disable_grp_irqs).unwrap_unchecked())(hif_sc);
}

// source line 711
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_enable_grp_irqs(mut scn: *mut hif_opaque_softc) -> i32 {
    let mut hif_sc: *mut hif_softc = ((scn) as *mut hif_softc);
    return ((((*(hif_sc)).bus_ops).hif_enable_grp_irqs).unwrap_unchecked())(hif_sc);
}

// source line 719
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_set_grp_intr_affinity(mut scn: *mut hif_opaque_softc, mut grp_intr_bitmask: u32, mut cpumask: u32, mut perf: bool) {
    let mut hif_sc: *mut hif_softc = ((scn) as *mut hif_softc);
    if (!(!(hif_sc).is_null())) {
        return;
    }
    ((((*(hif_sc)).bus_ops).hif_set_grp_intr_affinity).unwrap_unchecked())(hif_sc, grp_intr_bitmask, cpumask, perf);
}

// source line 733
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_affinity_mgr_set_affinity(mut scn: *mut hif_opaque_softc) {
    let mut hif_sc: *mut hif_softc = ((scn) as *mut hif_softc);
    if (!(!(hif_sc).is_null())) {
        return;
    }
    if (!((((*(hif_sc)).bus_ops).hif_affinity_mgr_set_affinity).is_some())) {
        return;
    }
    ((((*(hif_sc)).bus_ops).hif_affinity_mgr_set_affinity).unwrap_unchecked())(hif_sc);
}

// source line 746
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_bus_get_device_handle(mut hif_ctx: *mut hif_opaque_softc, mut handle: *mut *mut core::ffi::c_void) -> u32 {
    let mut hif_sc: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    if (((!(!(hif_sc).is_null()))) || ((!(!(handle).is_null())))) {
        return (((29 as i32)) as u32);
    }
    if (((*(hif_sc)).bus_ops).hif_bus_get_device_handle).is_some() {
        return ((((*(hif_sc)).bus_ops).hif_bus_get_device_handle).unwrap_unchecked())(hif_sc, handle);
    }
    return (((16 as i32)) as u32);
}

