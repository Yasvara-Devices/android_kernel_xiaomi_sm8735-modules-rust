// ===========================================================================
// LAYER 1: Module Core Logic — dp_rings_main
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rings_main.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_t61_hal_read32_mb"]
    fn hal_read32_mb(hal_soc: *mut hal_soc, offset: u32) -> u32;
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut default_dscp_tid_map: [u8; 70] = unsafe { { let mut __init: [u8; 70] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (0 as u8);
__init[2] = (0 as u8);
__init[3] = (0 as u8);
__init[4] = (0 as u8);
__init[5] = (0 as u8);
__init[6] = (0 as u8);
__init[7] = (0 as u8);
__init[8] = (((1 as i32)) as u8);
__init[9] = (((1 as i32)) as u8);
__init[10] = (0 as u8);
__init[11] = (((1 as i32)) as u8);
__init[12] = (0 as u8);
__init[13] = (((1 as i32)) as u8);
__init[14] = (0 as u8);
__init[15] = (((1 as i32)) as u8);
__init[16] = (0 as u8);
__init[17] = (((2 as i32)) as u8);
__init[18] = (((3 as i32)) as u8);
__init[19] = (((2 as i32)) as u8);
__init[20] = (((3 as i32)) as u8);
__init[21] = (((2 as i32)) as u8);
__init[22] = (((3 as i32)) as u8);
__init[23] = (((2 as i32)) as u8);
__init[24] = (((4 as i32)) as u8);
__init[25] = (((3 as i32)) as u8);
__init[26] = (((4 as i32)) as u8);
__init[27] = (((3 as i32)) as u8);
__init[28] = (((4 as i32)) as u8);
__init[29] = (((3 as i32)) as u8);
__init[30] = (((4 as i32)) as u8);
__init[31] = (((3 as i32)) as u8);
__init[32] = (((4 as i32)) as u8);
__init[33] = (((4 as i32)) as u8);
__init[34] = (((4 as i32)) as u8);
__init[35] = (((4 as i32)) as u8);
__init[36] = (((4 as i32)) as u8);
__init[37] = (((4 as i32)) as u8);
__init[38] = (((4 as i32)) as u8);
__init[39] = (((4 as i32)) as u8);
__init[40] = (((5 as i32)) as u8);
__init[41] = (((5 as i32)) as u8);
__init[42] = (((5 as i32)) as u8);
__init[43] = (((5 as i32)) as u8);
__init[44] = (((6 as i32)) as u8);
__init[45] = (((5 as i32)) as u8);
__init[46] = (((6 as i32)) as u8);
__init[47] = (((5 as i32)) as u8);
__init[48] = (((7 as i32)) as u8);
__init[49] = (((6 as i32)) as u8);
__init[50] = (((6 as i32)) as u8);
__init[51] = (((6 as i32)) as u8);
__init[52] = (((6 as i32)) as u8);
__init[53] = (((6 as i32)) as u8);
__init[54] = (((6 as i32)) as u8);
__init[55] = (((6 as i32)) as u8);
__init[56] = (((7 as i32)) as u8);
__init[57] = (((7 as i32)) as u8);
__init[58] = (((7 as i32)) as u8);
__init[59] = (((7 as i32)) as u8);
__init[60] = (((7 as i32)) as u8);
__init[61] = (((7 as i32)) as u8);
__init[62] = (((7 as i32)) as u8);
__init[63] = (((7 as i32)) as u8);
__init } };
    pub static mut default_pcp_tid_map: [u8; 8] = unsafe { { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((1 as i32)) as u8);
__init[2] = (((2 as i32)) as u8);
__init[3] = (((3 as i32)) as u8);
__init[4] = (((4 as i32)) as u8);
__init[5] = (((5 as i32)) as u8);
__init[6] = (((6 as i32)) as u8);
__init[7] = (((7 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut dp_cpu_ring_map: [[u8; 18]; 5] = unsafe { { let mut __init: [[u8; 18]; 5] = core::mem::zeroed();
__init[0][0] = (0 as u8);
__init[0][1] = (((1 as i32)) as u8);
__init[0][2] = (((2 as i32)) as u8);
__init[0][3] = (0 as u8);
__init[0][4] = (0 as u8);
__init[0][5] = (((1 as i32)) as u8);
__init[0][6] = (((2 as i32)) as u8);
__init[0][7] = (0 as u8);
__init[0][8] = (0 as u8);
__init[0][9] = (((1 as i32)) as u8);
__init[0][10] = (((2 as i32)) as u8);
__init[1][0] = (((1 as i32)) as u8);
__init[1][1] = (((2 as i32)) as u8);
__init[1][2] = (((1 as i32)) as u8);
__init[1][3] = (((2 as i32)) as u8);
__init[1][4] = (((1 as i32)) as u8);
__init[1][5] = (((2 as i32)) as u8);
__init[1][6] = (((1 as i32)) as u8);
__init[1][7] = (((2 as i32)) as u8);
__init[1][8] = (((1 as i32)) as u8);
__init[1][9] = (((2 as i32)) as u8);
__init[1][10] = (((1 as i32)) as u8);
__init[2][0] = (0 as u8);
__init[2][1] = (((2 as i32)) as u8);
__init[2][2] = (0 as u8);
__init[2][3] = (((2 as i32)) as u8);
__init[2][4] = (0 as u8);
__init[2][5] = (((2 as i32)) as u8);
__init[2][6] = (0 as u8);
__init[2][7] = (((2 as i32)) as u8);
__init[2][8] = (0 as u8);
__init[2][9] = (((2 as i32)) as u8);
__init[2][10] = (0 as u8);
__init[3][0] = (((2 as i32)) as u8);
__init[3][1] = (((2 as i32)) as u8);
__init[3][2] = (((2 as i32)) as u8);
__init[3][3] = (((2 as i32)) as u8);
__init[3][4] = (((2 as i32)) as u8);
__init[3][5] = (((2 as i32)) as u8);
__init[3][6] = (((2 as i32)) as u8);
__init[3][7] = (((2 as i32)) as u8);
__init[3][8] = (((2 as i32)) as u8);
__init[3][9] = (((2 as i32)) as u8);
__init[3][10] = (((2 as i32)) as u8);
__init[4][0] = (((3 as i32)) as u8);
__init[4][1] = (((3 as i32)) as u8);
__init[4][2] = (((3 as i32)) as u8);
__init[4][3] = (((3 as i32)) as u8);
__init[4][4] = (((3 as i32)) as u8);
__init[4][5] = (((3 as i32)) as u8);
__init[4][6] = (((3 as i32)) as u8);
__init[4][7] = (((3 as i32)) as u8);
__init[4][8] = (((3 as i32)) as u8);
__init[4][9] = (((3 as i32)) as u8);
__init[4][10] = (((3 as i32)) as u8);
__init } };
}
use __globals::default_dscp_tid_map;
use __globals::default_pcp_tid_map;
pub use __globals::dp_cpu_ring_map;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dp_cpu_ring_map: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dp_cpu_ring_map ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dp_srng_init_idx: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dp_srng_init_idx ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dp_hw_link_desc_pool_banks_free: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dp_hw_link_desc_pool_banks_free ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dp_hw_link_desc_pool_banks_alloc: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dp_hw_link_desc_pool_banks_alloc ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dp_soc_set_txrx_ring_map: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dp_soc_set_txrx_ring_map ; .previous");

// source line 142
unsafe extern "C" fn dp_soc_ring_if_nss_offloaded(mut soc: *mut dp_soc, mut ring_type: u32, mut ring_num: i32) -> u8 {
    let mut nss_config: u8 = ((wlan_cfg_get_dp_soc_nss_cfg((*(soc)).wlan_cfg_ctx)) as u8);
    let mut status: u8 = (0 as u8);
    match ((ring_type) as i128) {
        13 | 0 | 14 | 1 => '__kf_sw_1: {
            status = ((((((nss_config) as i32)) & ((((1 as i32)) << ((ring_num) as u32))))) as u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 405
#[inline(always)]
unsafe extern "C" fn dp_srng_set_nf_thresholds(mut soc: *mut dp_soc, mut srng: *mut dp_srng, mut ring_params: *mut hal_srng_params) {
}

// source line 419
unsafe extern "C" fn dp_get_num_msi_available(mut soc: *mut dp_soc, mut interrupt_mode: i32) -> i32 {
    return (0 as i32);
}

// source line 466
unsafe extern "C" fn dp_srng_configure_pointer_update_thresholds(mut soc: *mut dp_soc, mut ring_params: *mut hal_srng_params, mut ring_type: i32, mut ring_num: i32, mut num_entries: i32) {
    if ((ring_type) == ((0 as i32))) {
        (*(ring_params)).pointer_timer_threshold = wlan_cfg_get_pointer_timer_threshold_rx((*(soc)).wlan_cfg_ctx);
        (*(ring_params)).pointer_num_threshold = wlan_cfg_get_pointer_num_threshold_rx((*(soc)).wlan_cfg_ctx);
    }
}

// source line 482
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_srng_init_idx(mut soc: *mut dp_soc, mut srng: *mut dp_srng, mut ring_type: i32, mut ring_num: i32, mut mac_id: i32, mut idx: u32) -> u32 {
    let mut idle_check: bool = false;
    let mut hal_soc: *mut hal_soc_handle = (*(soc)).hal_soc;
    let mut ring_params: hal_srng_params = core::mem::zeroed::<hal_srng_params>();
    if !((*(srng)).hal_srng).is_null() {
        qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Ring type: %d, num:%d is already initialized\0".as_ptr()) as *const u8), ((b"dp_srng_init_idx\0".as_ptr()) as *const u8), soc, ring_type, ring_num);
        return (0 as u32);
    }
    qdf_mem_zero((((((&raw mut (ring_params))) as *mut hal_srng_params)) as *mut core::ffi::c_void), (((88u64)) as u32));
    (ring_params).ring_base_paddr = (*(srng)).base_paddr_aligned;
    (ring_params).ring_base_vaddr = (*(srng)).base_vaddr_aligned;
    (ring_params).num_entries = (*(srng)).num_entries;
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Ring type: %d, num:%d vaddr %pK paddr %pK entries %u\0".as_ptr()) as *const u8), ((b"dp_srng_init_idx\0".as_ptr()) as *const u8), ring_type, ring_num, (ring_params).ring_base_vaddr, (((ring_params).ring_base_paddr) as *mut core::ffi::c_void), (ring_params).num_entries);
    if (((((((*(soc)).intr_mode) as i32)) == ((1 as i32)))) && ((!(dp_skip_msi_cfg(soc, ring_type))))) {
        dp_srng_msi_setup(soc, srng, (((&raw mut (ring_params))) as *mut hal_srng_params), ring_type, ring_num);
        __qdf_trace_noop((((69 as i32)) as u32), ((b"Using MSI for ring_type: %d, ring_num %d\0".as_ptr()) as *const u8), ring_type, ring_num);
    } else {
        (ring_params).msi_data = (0 as u32);
        (ring_params).msi_addr = (0 as u64);
        dp_srng_set_msi2_ring_params(soc, (((&raw mut (ring_params))) as *mut hal_srng_params), (0 as u64), (0 as u32));
        __qdf_trace_noop((((69 as i32)) as u32), ((b"Skipping MSI for ring_type: %d, ring_num %d\0".as_ptr()) as *const u8), ring_type, ring_num);
        if (((*(soc)).arch_ops).dp_register_ppeds_interrupts).is_some() {
            if (((((*(soc)).arch_ops).dp_register_ppeds_interrupts).unwrap_unchecked())(soc, srng, (0 as i32), ring_type, ring_num)) != 0 {
                return (((16 as i32)) as u32);
            }
        }
    }
    dp_srng_configure_interrupt_thresholds(soc, (((&raw mut (ring_params))) as *mut hal_srng_params), ring_type, ring_num, (((*(srng)).num_entries) as i32));
    dp_srng_set_nf_thresholds(soc, srng, (((&raw mut (ring_params))) as *mut hal_srng_params));
    dp_srng_configure_pointer_update_thresholds(soc, (((&raw mut (ring_params))) as *mut hal_srng_params), ring_type, ring_num, (((*(srng)).num_entries) as i32));
    if ((*(srng)).cached) != 0 {
        { let __lp = ((&raw mut (ring_params).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((262144 as i32)) as u32))); *__lp = __nv; __nv };
    }
    idle_check = dp_check_umac_reset_in_progress(soc);
    (*(srng)).hal_srng = ((hal_srng_setup_idx(((hal_soc) as *mut core::ffi::c_void), ring_type, ring_num, mac_id, (((&raw mut (ring_params))) as *mut hal_srng_params), idle_check, idx)) as *mut hal_ring_handle);
    if (!(!((*(srng)).hal_srng).is_null())) {
        dp_srng_free(soc, srng);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 583
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_service_srngs(mut dp_ctx: *mut core::ffi::c_void, mut dp_budget: u32, mut cpu: i32) -> u32 {
    let mut int_ctx: *mut dp_intr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_intr);
    let mut intr_stats: *mut dp_intr_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_intr_stats);
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut ring: i32 = 0 as i32;
    let mut index: i32 = 0 as i32;
    let mut work_done: u32 = 0 as u32;
    let mut budget: i32 = 0 as i32;
    let mut remaining_quota: u32 = 0 as u32;
    let mut tx_mask: u8 = 0 as u8;
    let mut rx_mask: u8 = 0 as u8;
    let mut rx_err_mask: u8 = 0 as u8;
    let mut rx_wbm_rel_mask: u8 = 0 as u8;
    let mut reo_status_mask: u8 = 0 as u8;
    '__lbl_budget_done: {
        int_ctx = ((dp_ctx) as *mut dp_intr);
        intr_stats = (((&raw mut (*(int_ctx)).intr_stats)) as *mut dp_intr_stats);
        soc = (*(int_ctx)).soc;
        ring = (0 as i32);
        work_done = (0 as u32);
        budget = ((dp_budget) as i32);
        remaining_quota = dp_budget;
        tx_mask = (0 as u8);
        rx_mask = (0 as u8);
        rx_err_mask = (0 as u8);
        rx_wbm_rel_mask = (0 as u8);
        reo_status_mask = (0 as u8);
        qdf_atomic_set_bit(cpu, (((((&raw mut (*(soc)).service_rings_running)) as *mut u64)) as *mut u64));
        tx_mask = (*(int_ctx)).tx_ring_mask;
        rx_mask = (*(int_ctx)).rx_ring_mask;
        rx_err_mask = (*(int_ctx)).rx_err_ring_mask;
        rx_wbm_rel_mask = (*(int_ctx)).rx_wbm_rel_ring_mask;
        reo_status_mask = (*(int_ctx)).reo_status_ring_mask;
        __qdf_trace_noop((((69 as i32)) as u32), ((b"tx %x rx %x rx_err %x rx_wbm_rel %x reo_status %x rx_mon_ring %x host2rxdma %x rxdma2host %x\0".as_ptr()) as *const u8), ((tx_mask) as i32), ((rx_mask) as i32), ((rx_err_mask) as i32), ((rx_wbm_rel_mask) as i32), ((reo_status_mask) as i32), (((*(int_ctx)).rx_mon_ring_mask) as i32), (((*(int_ctx)).host2rxdma_ring_mask) as i32), (((*(int_ctx)).rxdma2host_ring_mask) as i32));
        {
            index = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
                if !(((index) < ((((*(soc)).num_tx_comp_rings) as i32)))) { break '__kf_loop_1; }
                if (!(((((((1 as i32)) << ((wlan_cfg_get_wbm_ring_num_for_index((*(soc)).wlan_cfg_ctx, index)) as u32))) & (((tx_mask) as i32)))) != 0)) {
                    continue '__kf_loop_1;
                }
                work_done = dp_tx_comp_handler(int_ctx, soc, ((*((((&raw mut (*(soc)).tx_comp_ring)) as *mut dp_srng)).wrapping_offset((index) as isize))).hal_srng, ((index) as u8), remaining_quota);
                if (work_done) != 0 {
                    { let __lp = ((((((&raw mut (*(intr_stats)).num_tx_ring_masks)) as *mut u32)).wrapping_offset((index) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    __qdf_trace_noop((((69 as i32)) as u32), ((b"tx mask 0x%x index %d, budget %d, work_done %d\0".as_ptr()) as *const u8), ((tx_mask) as i32), index, budget, work_done);
                }
                { let __old = budget; let __nv = __old.wrapping_sub(((work_done) as i32)); budget = __nv; __nv };
                if ((budget) <= ((0 as i32))) {
                    break '__lbl_budget_done;
                }
                remaining_quota = ((budget) as u32);
            }
        }
        if (rx_err_mask) != 0 {
            work_done = dp_rx_err_process(int_ctx, soc, ((*(soc)).reo_exception_ring).hal_srng, remaining_quota);
            if (work_done) != 0 {
                { let __lp = ((&raw mut (*(intr_stats)).num_rx_err_ring_masks)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                __qdf_trace_noop((((69 as i32)) as u32), ((b"REO Exception Ring: work_done %d budget %d\0".as_ptr()) as *const u8), work_done, budget);
            }
            { let __old = budget; let __nv = __old.wrapping_sub(((work_done) as i32)); budget = __nv; __nv };
            if ((budget) <= ((0 as i32))) {
                break '__lbl_budget_done;
            }
            remaining_quota = ((budget) as u32);
        }
        if (rx_wbm_rel_mask) != 0 {
            work_done = dp_rx_wbm_err_process(int_ctx, soc, ((*(soc)).rx_rel_ring).hal_srng, remaining_quota);
            if (work_done) != 0 {
                { let __lp = ((&raw mut (*(intr_stats)).num_rx_wbm_rel_ring_masks)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                __qdf_trace_noop((((69 as i32)) as u32), ((b"WBM Release Ring: work_done %d budget %d\0".as_ptr()) as *const u8), work_done, budget);
            }
            { let __old = budget; let __nv = __old.wrapping_sub(((work_done) as i32)); budget = __nv; __nv };
            if ((budget) <= ((0 as i32))) {
                break '__lbl_budget_done;
            }
            remaining_quota = ((budget) as u32);
        }
        if (rx_mask) != 0 {
            {
                ring = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = ring; let __nv = (__old).wrapping_add(1); ring = __nv; __old }; }
                    if !(((ring) < ((((*(soc)).num_reo_dest_rings) as i32)))) { break '__kf_loop_2; }
                    if (!((((((rx_mask) as i32)) & ((((1 as i32)) << ((ring) as u32))))) != 0)) {
                        continue '__kf_loop_2;
                    }
                    work_done = ((((*(soc)).arch_ops).dp_rx_process).unwrap_unchecked())(int_ctx, ((*((((&raw mut (*(soc)).reo_dest_ring)) as *mut dp_srng)).wrapping_offset((ring) as isize))).hal_srng, ((ring) as u8), remaining_quota);
                    if (work_done) != 0 {
                        { let __lp = ((((((&raw mut (*(intr_stats)).num_rx_ring_masks)) as *mut u32)).wrapping_offset((ring) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        __qdf_trace_noop((((69 as i32)) as u32), ((b"rx mask 0x%x ring %d, work_done %d budget %d\0".as_ptr()) as *const u8), ((rx_mask) as i32), ring, work_done, budget);
                        { let __old = budget; let __nv = __old.wrapping_sub(((work_done) as i32)); budget = __nv; __nv };
                        if ((budget) <= ((0 as i32))) {
                            break '__lbl_budget_done;
                        }
                        remaining_quota = ((budget) as u32);
                    }
                }
            }
        }
        if (reo_status_mask) != 0 {
            if (dp_reo_status_ring_handler(int_ctx, soc)) != 0 {
                { let __lp = ((&raw mut ((*(int_ctx)).intr_stats).num_reo_status_ring_masks)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
        }
        if core::hint::unlikely((!(dp_monitor_is_vdev_timer_running(soc)))) {
            work_done = ((dp_process_lmac_rings(int_ctx, ((remaining_quota) as i32))) as u32);
            if (work_done) != 0 {
                { let __old = budget; let __nv = __old.wrapping_sub(((work_done) as i32)); budget = __nv; __nv };
                if ((budget) <= ((0 as i32))) {
                    break '__lbl_budget_done;
                }
                remaining_quota = ((budget) as u32);
            }
        }
        qdf_lro_flush((*(int_ctx)).lro_ctx);
        { let __lp = ((&raw mut (*(intr_stats)).num_masks)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } // label: budget_done
    qdf_atomic_clear_bit(cpu, (((((&raw mut (*(soc)).service_rings_running)) as *mut u64)) as *mut u64));
    dp_umac_reset_trigger_pre_reset_notify_cb(soc);
    return ((dp_budget).wrapping_sub(((budget) as u32)));
    0 as u32
}

// source line 757
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_soc_attach_poll(mut txrx_soc: *mut cdp_soc_t) -> u32 {
    let mut soc: *mut dp_soc = ((txrx_soc) as *mut dp_soc);
    let mut i: i32 = 0 as i32;
    let mut lmac_id: i32 = (0 as i32);
    qdf_mem_set((((((&raw mut (*(soc)).mon_intr_id_lmac_map)) as *mut [i32; 2])) as *mut core::ffi::c_void), (((8u64)) as u32), ((((1 as i32)).wrapping_neg()) as u32));
    (*(soc)).intr_mode = (((2 as i32)) as u8);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (wlan_cfg_get_num_contexts((*(soc)).wlan_cfg_ctx)))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).dp_intr_id = ((i) as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).tx_ring_mask = ((wlan_cfg_get_tx_ring_mask((*(soc)).wlan_cfg_ctx, i)) as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).rx_ring_mask = ((wlan_cfg_get_rx_ring_mask((*(soc)).wlan_cfg_ctx, i)) as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).rx_mon_ring_mask = ((wlan_cfg_get_rx_mon_ring_mask((*(soc)).wlan_cfg_ctx, i)) as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).rx_err_ring_mask = ((wlan_cfg_get_rx_err_ring_mask((*(soc)).wlan_cfg_ctx, i)) as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).rx_wbm_rel_ring_mask = ((wlan_cfg_get_rx_wbm_rel_ring_mask((*(soc)).wlan_cfg_ctx, i)) as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).reo_status_ring_mask = ((wlan_cfg_get_reo_status_ring_mask((*(soc)).wlan_cfg_ctx, i)) as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).rxdma2host_ring_mask = ((wlan_cfg_get_rxdma2host_ring_mask((*(soc)).wlan_cfg_ctx, i)) as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).soc = soc;
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).lro_ctx = qdf_lro_init();
            if dp_is_mon_mask_valid(soc, (((((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))) as *mut dp_intr)) {
                hif_event_history_init((*(soc)).hif_handle, ((i) as u8));
                (*((((&raw mut (*(soc)).mon_intr_id_lmac_map)) as *mut i32)).wrapping_offset((lmac_id) as isize)) = i;
                { let __old = lmac_id; let __nv = (__old).wrapping_add(1); lmac_id = __nv; __old };
            }
        }
    }
    qdf_timer_init((((*(soc)).osdev) as *mut core::ffi::c_void), (((&raw mut (*(soc)).int_timer)) as *mut __qdf_timer_t), Some(dp_interrupt_timer), ((soc) as *mut core::ffi::c_void), (((1 as i32)) as u32));
    return (0 as u32);
}

// source line 823
#[inline(always)]
unsafe extern "C" fn dp_soc_near_full_interrupt_attach(mut soc: *mut dp_soc, mut num_irq: i32, mut irq_id_map: *mut i32, mut intr_id: i32) -> i32 {
    return (0 as i32);
}

// source line 831
#[inline(always)]
unsafe extern "C" fn dp_skip_rx_mon_ring_mask_set(mut soc: *mut dp_soc) -> bool {
    return (!((!((((((((*(((*(soc)).cdp_soc).ol_ops)).get_con_mode).unwrap_unchecked())()) != ((((4 as i32)) as u32)))) && ((!(dp_mon_mode_local_pkt_capture(soc)))))))));
}

// source line 844
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_soc_interrupt_detach(mut txrx_soc: *mut cdp_soc_t) {
    let mut soc: *mut dp_soc = ((txrx_soc) as *mut dp_soc);
    let mut i: i32 = 0 as i32;
    if (((((*(soc)).intr_mode) as i32)) == ((2 as i32))) {
        qdf_timer_free((((&raw mut (*(soc)).int_timer)) as *mut __qdf_timer_t));
    } else {
        hif_deconfigure_ext_group_interrupts((*(soc)).hif_handle);
        hif_deregister_exec_group((*(soc)).hif_handle, ((b"dp_intr\0".as_ptr()) as *const u8));
        hif_deregister_exec_group((*(soc)).hif_handle, ((b"dp_nf_intr\0".as_ptr()) as *const u8));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (wlan_cfg_get_num_contexts((*(soc)).wlan_cfg_ctx)))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).tx_ring_mask = (0 as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).rx_ring_mask = (0 as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).rx_mon_ring_mask = (0 as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).rx_err_ring_mask = (0 as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).rx_wbm_rel_ring_mask = (0 as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).reo_status_ring_mask = (0 as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).rxdma2host_ring_mask = (0 as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).host2rxdma_ring_mask = (0 as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).host2rxdma_mon_ring_mask = (0 as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).rx_near_full_grp_1_mask = (0 as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).rx_near_full_grp_2_mask = (0 as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).tx_ring_near_full_mask = (0 as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).tx_mon_ring_mask = (0 as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).host2txmon_ring_mask = (0 as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).umac_reset_intr_mask = (0 as u8);
            hif_event_history_deinit((*(soc)).hif_handle, ((i) as u8));
            qdf_lro_deinit(((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).lro_ctx);
        }
    }
    qdf_mem_set((((((&raw mut (*(soc)).mon_intr_id_lmac_map)) as *mut [i32; 2])) as *mut core::ffi::c_void), (((8u64)) as u32), ((((1 as i32)).wrapping_neg()) as u32));
}

// source line 883
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_soc_interrupt_attach(mut txrx_soc: *mut cdp_soc_t) -> u32 {
    let mut soc: *mut dp_soc = ((txrx_soc) as *mut dp_soc);
    let mut i: i32 = (0 as i32);
    let mut num_irq: i32 = (0 as i32);
    let mut rx_err_ring_intr_ctxt_id: i32 = (18 as i32);
    let mut lmac_id: i32 = (0 as i32);
    let mut napi_scale: i32 = 0 as i32;
    qdf_mem_set((((((&raw mut (*(soc)).mon_intr_id_lmac_map)) as *mut [i32; 2])) as *mut core::ffi::c_void), (((8u64)) as u32), ((((1 as i32)).wrapping_neg()) as u32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (wlan_cfg_get_num_contexts((*(soc)).wlan_cfg_ctx)))) { break '__kf_loop_1; }
            let mut ret: i32 = (0 as i32);
            let mut irq_id_map: [i32; 25] = core::mem::zeroed::<[i32; 25]>();
            let mut tx_mask: i32 = wlan_cfg_get_tx_ring_mask((*(soc)).wlan_cfg_ctx, i);
            let mut rx_mask: i32 = wlan_cfg_get_rx_ring_mask((*(soc)).wlan_cfg_ctx, i);
            let mut rx_mon_mask: i32 = ((dp_soc_get_mon_mask_for_interrupt_mode(soc, i)) as i32);
            let mut tx_mon_ring_mask: i32 = wlan_cfg_get_tx_mon_ring_mask((*(soc)).wlan_cfg_ctx, i);
            let mut rx_err_ring_mask: i32 = wlan_cfg_get_rx_err_ring_mask((*(soc)).wlan_cfg_ctx, i);
            let mut rx_wbm_rel_ring_mask: i32 = wlan_cfg_get_rx_wbm_rel_ring_mask((*(soc)).wlan_cfg_ctx, i);
            let mut reo_status_ring_mask: i32 = wlan_cfg_get_reo_status_ring_mask((*(soc)).wlan_cfg_ctx, i);
            let mut rxdma2host_ring_mask: i32 = wlan_cfg_get_rxdma2host_ring_mask((*(soc)).wlan_cfg_ctx, i);
            let mut host2rxdma_ring_mask: i32 = wlan_cfg_get_host2rxdma_ring_mask((*(soc)).wlan_cfg_ctx, i);
            let mut host2rxdma_mon_ring_mask: i32 = wlan_cfg_get_host2rxdma_mon_ring_mask((*(soc)).wlan_cfg_ctx, i);
            let mut rx_near_full_grp_1_mask: i32 = wlan_cfg_get_rx_near_full_grp_1_mask((*(soc)).wlan_cfg_ctx, i);
            let mut rx_near_full_grp_2_mask: i32 = wlan_cfg_get_rx_near_full_grp_2_mask((*(soc)).wlan_cfg_ctx, i);
            let mut tx_ring_near_full_mask: i32 = wlan_cfg_get_tx_ring_near_full_mask((*(soc)).wlan_cfg_ctx, i);
            let mut host2txmon_ring_mask: i32 = wlan_cfg_get_host2txmon_ring_mask((*(soc)).wlan_cfg_ctx, i);
            let mut umac_reset_intr_mask: i32 = wlan_cfg_get_umac_reset_intr_mask((*(soc)).wlan_cfg_ctx, i);
            if dp_skip_rx_mon_ring_mask_set(soc) {
                rx_mon_mask = (0 as i32);
            }
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).dp_intr_id = ((i) as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).tx_ring_mask = ((tx_mask) as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).rx_ring_mask = ((rx_mask) as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).rx_mon_ring_mask = ((rx_mon_mask) as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).rx_err_ring_mask = ((rx_err_ring_mask) as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).rxdma2host_ring_mask = ((rxdma2host_ring_mask) as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).host2rxdma_ring_mask = ((host2rxdma_ring_mask) as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).rx_wbm_rel_ring_mask = ((rx_wbm_rel_ring_mask) as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).reo_status_ring_mask = ((reo_status_ring_mask) as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).host2rxdma_mon_ring_mask = ((host2rxdma_mon_ring_mask) as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).rx_near_full_grp_1_mask = ((rx_near_full_grp_1_mask) as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).rx_near_full_grp_2_mask = ((rx_near_full_grp_2_mask) as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).tx_ring_near_full_mask = ((tx_ring_near_full_mask) as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).tx_mon_ring_mask = ((tx_mon_ring_mask) as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).host2txmon_ring_mask = ((host2txmon_ring_mask) as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).umac_reset_intr_mask = ((umac_reset_intr_mask) as u8);
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).soc = soc;
            num_irq = (0 as i32);
            dp_soc_interrupt_map_calculate(soc, i, (((((((&raw mut (irq_id_map))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as *mut i32), (((&raw mut (num_irq))) as *mut i32));
            if (((((rx_near_full_grp_1_mask) | (rx_near_full_grp_2_mask))) | (tx_ring_near_full_mask))) != 0 {
                dp_soc_near_full_interrupt_attach(soc, num_irq, (((&raw mut (irq_id_map))) as *mut i32), i);
            } else {
                napi_scale = ((wlan_cfg_get_napi_scale_factor((*(soc)).wlan_cfg_ctx)) as i32);
                if (!((napi_scale) != 0)) {
                    napi_scale = (4 as i32);
                }
                ret = ((hif_register_ext_group((*(soc)).hif_handle, ((num_irq) as u32), (((((&raw mut (irq_id_map))) as *mut i32)) as *mut u32), Some(dp_service_srngs_wrapper), (((((((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))) as *mut dp_intr)) as *mut core::ffi::c_void), ((b"dp_intr\0".as_ptr()) as *const u8), (0 as u32), ((napi_scale) as u32))) as i32);
            }
            __qdf_trace_noop((((69 as i32)) as u32), ((b" int ctx %u num_irq %u irq_id_map %u %u\0".as_ptr()) as *const u8), i, num_irq, (*((((&raw mut (irq_id_map))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (irq_id_map))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)));
            if (ret) != 0 {
                qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: failed, ret = %d\0".as_ptr()) as *const u8), ((b"dp_soc_interrupt_attach\0".as_ptr()) as *const u8), soc, ret);
                dp_soc_interrupt_detach(txrx_soc);
                return (((16 as i32)) as u32);
            }
            hif_event_history_init((*(soc)).hif_handle, ((i) as u8));
            ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).lro_ctx = qdf_lro_init();
            if (rx_err_ring_mask) != 0 {
                rx_err_ring_intr_ctxt_id = i;
            }
            if dp_is_mon_mask_valid(soc, (((((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))) as *mut dp_intr)) {
                (*((((&raw mut (*(soc)).mon_intr_id_lmac_map)) as *mut i32)).wrapping_offset((lmac_id) as isize)) = i;
                { let __old = lmac_id; let __nv = (__old).wrapping_add(1); lmac_id = __nv; __old };
            }
        }
    }
    hif_configure_ext_group_interrupts((*(soc)).hif_handle);
    if ((rx_err_ring_intr_ctxt_id) != ((18 as i32))) {
        hif_config_irq_clear_cpu_affinity((*(soc)).hif_handle, rx_err_ring_intr_ctxt_id, (0 as i32));
    }
    return (0 as u32);
}

// source line 1020
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_skip_ftm_mode_wbm_ring_init(mut soc: *mut dp_soc) -> bool {
    if ((((*(((*(soc)).cdp_soc).ol_ops)).get_con_mode).is_some()) && ((((((*(((*(soc)).cdp_soc).ol_ops)).get_con_mode).unwrap_unchecked())()) == ((((5 as i32)) as u32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1030
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_hw_link_desc_pool_banks_free(mut soc: *mut dp_soc, mut mac_id: u32) {
    let mut pages: *mut qdf_mem_multi_page_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mem_multi_page_t);
    if ((mac_id) != ((4294967295 as u32))) {
        pages = dp_monitor_get_link_desc_pages(soc, mac_id);
    } else {
        pages = (((&raw mut (*(soc)).link_desc_pages)) as *mut qdf_mem_multi_page_t);
    }
    if (!(!(pages).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can not get link desc pages\0".as_ptr()) as *const u8), ((b"dp_hw_link_desc_pool_banks_free\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return;
    }
    if !((*(pages)).dma_pages).is_null() {
        wlan_minidump_remove((((*((*(pages)).dma_pages)).page_v_addr_start) as *mut core::ffi::c_void), (((((*(pages)).num_pages) as u64)).wrapping_mul((*(pages)).page_size)), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((37 as i32)) as u32), ((b"hw_link_desc_bank\0".as_ptr()) as *const u8));
        dp_desc_multi_pages_mem_free(soc, (((9 as i32)) as u32), pages, (0 as u64), ((0 as i32)) != 0);
    }
}

// source line 1060
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_hw_link_desc_pool_banks_alloc(mut soc: *mut dp_soc, mut mac_id: u32) -> u32 {
    let mut hal_soc: *mut hal_soc_handle = (*(soc)).hal_soc;
    let mut link_desc_size: i32 = ((hal_get_link_desc_size((*(soc)).hal_soc)) as i32);
    let mut link_desc_align: i32 = ((hal_get_link_desc_align((*(soc)).hal_soc)) as i32);
    let mut max_clients: u32 = wlan_cfg_get_max_clients((*(soc)).wlan_cfg_ctx);
    let mut num_mpdus_per_link_desc: u32 = hal_num_mpdus_per_link_desc(hal_soc);
    let mut num_msdus_per_link_desc: u32 = hal_num_msdus_per_link_desc(hal_soc);
    let mut num_mpdu_links_per_queue_desc: u32 = hal_num_mpdu_links_per_queue_desc(hal_soc);
    let mut max_alloc_size: u32 = wlan_cfg_max_alloc_size((*(soc)).wlan_cfg_ctx);
    let mut total_link_descs: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut total_mem_size: u32 = 0 as u32;
    let mut num_mpdu_link_descs: u32 = 0 as u32;
    let mut num_mpdu_queue_descs: u32 = 0 as u32;
    let mut num_tx_msdu_link_descs: u32 = 0 as u32;
    let mut num_rx_msdu_link_descs: u32 = 0 as u32;
    let mut num_entries: u32 = 0 as u32;
    let mut pages: *mut qdf_mem_multi_page_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mem_multi_page_t);
    let mut dp_srng: *mut dp_srng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_srng);
    let mut minidump_str: [u8; 25] = core::mem::zeroed::<[u8; 25]>();
    if ((mac_id) != ((4294967295 as u32))) {
        pages = dp_monitor_get_link_desc_pages(soc, mac_id);
        if (!(!(pages).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can not get link desc pages\0".as_ptr()) as *const u8), ((b"dp_hw_link_desc_pool_banks_alloc\0".as_ptr()) as *const u8));
            {
                {
                }
            }
            return (((5 as i32)) as u32);
        }
        dp_srng = (((((((&raw mut (*(soc)).rxdma_mon_desc_ring)) as *mut dp_srng)).wrapping_offset((mac_id) as isize))) as *mut dp_srng);
        num_entries = { let __a: u32 = (*(dp_srng)).alloc_size; let __b: u32 = hal_srng_get_entrysize((((*(soc)).hal_soc) as *mut core::ffi::c_void), (19 as i32)); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        total_link_descs = dp_monitor_get_total_link_descs(soc, mac_id);
        qdf_str_lcopy((((&raw mut (minidump_str))) as *mut u8), ((b"mon_link_desc_bank\0".as_ptr()) as *const u8), (((25 as i32)) as u32));
    } else {
        num_mpdu_link_descs = { let __a: u32 = ((((max_clients).wrapping_mul((((2 as i32)) as u32)))).wrapping_mul((((128 as i32)) as u32))); let __b: u32 = num_mpdus_per_link_desc; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        num_mpdu_queue_descs = { let __a: u32 = num_mpdu_link_descs; let __b: u32 = num_mpdu_links_per_queue_desc; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        num_tx_msdu_link_descs = { let __a: u32 = ((((((max_clients).wrapping_mul((((2 as i32)) as u32)))).wrapping_mul((((2 as i32)) as u32)))).wrapping_mul((((128 as i32)) as u32))); let __b: u32 = num_msdus_per_link_desc; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        num_rx_msdu_link_descs = { let __a: u32 = ((((((max_clients).wrapping_mul((((2 as i32)) as u32)))).wrapping_mul((((128 as i32)) as u32)))).wrapping_mul((((4 as i32)) as u32))); let __b: u32 = (((6 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        num_entries = ((((((num_mpdu_link_descs).wrapping_add(num_mpdu_queue_descs))).wrapping_add(num_tx_msdu_link_descs))).wrapping_add(num_rx_msdu_link_descs));
        pages = (((&raw mut (*(soc)).link_desc_pages)) as *mut qdf_mem_multi_page_t);
        total_link_descs = (((&raw mut (*(soc)).total_link_descs)) as *mut u32);
        qdf_str_lcopy((((&raw mut (minidump_str))) as *mut u8), ((b"link_desc_bank\0".as_ptr()) as *const u8), (((25 as i32)) as u32));
    }
    if ((*(pages)).num_pages) != 0 {
        return (0 as u32);
    }
    (*(total_link_descs)) = (((1 as i32)) as u32);
    '__kf_loop_1: while (((*(total_link_descs))) < (num_entries)) {
        { let __lp = (total_link_descs) as *mut u32; let __old = *__lp; let __nv = (__old << (((1 as i32)) as u32)); *__lp = __nv; __nv };
    }
    qdf_trace_msg((((124 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: total_link_descs: %u, link_desc_size: %d\0".as_ptr()) as *const u8), ((b"dp_hw_link_desc_pool_banks_alloc\0".as_ptr()) as *const u8), soc, (*(total_link_descs)), link_desc_size);
    total_mem_size = (((*(total_link_descs))).wrapping_mul(((link_desc_size) as u32)));
    { let __old = total_mem_size; let __nv = __old.wrapping_add(((link_desc_align) as u32)); total_mem_size = __nv; __nv };
    qdf_trace_msg((((124 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: total_mem_size: %d\0".as_ptr()) as *const u8), ((b"dp_hw_link_desc_pool_banks_alloc\0".as_ptr()) as *const u8), soc, total_mem_size);
    dp_set_max_page_size(pages, max_alloc_size);
    dp_desc_multi_pages_mem_alloc(soc, (((9 as i32)) as u32), pages, ((link_desc_size) as u64), (*(total_link_descs)), (0 as u64), ((0 as i32)) != 0);
    if (!(((*(pages)).num_pages) != 0)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Multi page alloc fail for hw link desc pool\0".as_ptr()) as *const u8), ((b"dp_hw_link_desc_pool_banks_alloc\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    wlan_minidump_log((((*((*(pages)).dma_pages)).page_v_addr_start) as *mut core::ffi::c_void), (((((*(pages)).num_pages) as u64)).wrapping_mul((*(pages)).page_size)), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((37 as i32)) as u32), ((b"hw_link_desc_bank\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 1161
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_hw_link_desc_ring_free(mut soc: *mut dp_soc) {
    let mut i: u32 = 0 as u32;
    let mut size: u32 = (*(soc)).wbm_idle_scatter_buf_size;
    let mut vaddr: *mut core::ffi::c_void = ((*(soc)).wbm_idle_link_ring).base_vaddr_unaligned;
    let mut paddr: u64 = 0 as u64;
    if dp_skip_ftm_mode_wbm_ring_init(soc) {
        return;
    }
    if !((*((((&raw mut (*(soc)).wbm_idle_scatter_buf_base_vaddr)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize))).is_null() {
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((16 as i32)) as u32)))) { break '__kf_loop_1; }
                vaddr = (*((((&raw mut (*(soc)).wbm_idle_scatter_buf_base_vaddr)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize));
                paddr = (*((((&raw mut (*(soc)).wbm_idle_scatter_buf_base_paddr)) as *mut u64)).wrapping_offset((i) as isize));
                if !(vaddr).is_null() {
                    __qdf_mem_free_consistent((*(soc)).osdev, (((*((*(soc)).osdev)).dev) as *mut core::ffi::c_void), ((size) as u64), vaddr, paddr, (0 as u64));
                    vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                }
            }
        }
    } else {
        wlan_minidump_remove(((*(soc)).wbm_idle_link_ring).base_vaddr_unaligned, ((((*(soc)).wbm_idle_link_ring).alloc_size) as u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((37 as i32)) as u32), ((b"wbm_idle_link_ring\0".as_ptr()) as *const u8));
        dp_srng_free(soc, (((&raw mut (*(soc)).wbm_idle_link_ring)) as *mut dp_srng));
    }
}

// source line 1195
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_hw_link_desc_ring_alloc(mut soc: *mut dp_soc) -> u32 {
    let mut entry_size: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut total_mem_size: u32 = 0 as u32;
    let mut baseaddr: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut dp_srng: *mut dp_srng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_srng);
    let mut ring_type: u32 = 0 as u32;
    let mut max_alloc_size: u32 = 0 as u32;
    let mut tlds: u32 = 0 as u32;
    let mut num_scatter_bufs: u32 = 0 as u32;
    let mut buf_size: u32 = 0 as u32;
    let mut vaddr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut paddr: u64 = 0 as u64;
    '__lbl_fail: {
        baseaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
        max_alloc_size = wlan_cfg_max_alloc_size((*(soc)).wlan_cfg_ctx);
        if dp_skip_ftm_mode_wbm_ring_init(soc) {
            return (0 as u32);
        }
        ring_type = (((11 as i32)) as u32);
        dp_srng = (((&raw mut (*(soc)).wbm_idle_link_ring)) as *mut dp_srng);
        tlds = (*(soc)).total_link_descs;
        entry_size = hal_srng_get_entrysize((((*(soc)).hal_soc) as *mut core::ffi::c_void), ((ring_type) as i32));
        total_mem_size = ((entry_size).wrapping_mul(tlds));
        if ((total_mem_size) <= (max_alloc_size)) {
            if (dp_srng_alloc(soc, dp_srng, ((ring_type) as i32), tlds, ((0 as i32)) != 0)) != 0 {
                qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Link desc idle ring setup failed\0".as_ptr()) as *const u8), ((b"dp_hw_link_desc_ring_alloc\0".as_ptr()) as *const u8), soc);
                break '__lbl_fail;
            }
            wlan_minidump_log(((*(soc)).wbm_idle_link_ring).base_vaddr_unaligned, ((((*(soc)).wbm_idle_link_ring).alloc_size) as u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((37 as i32)) as u32), ((b"wbm_idle_link_ring\0".as_ptr()) as *const u8));
        } else {
            buf_size = (0 as u32);
            (*(soc)).wbm_idle_scatter_buf_size = hal_idle_list_scatter_buf_size((*(soc)).hal_soc);
            num_scatter_bufs = hal_idle_list_num_scatter_bufs((*(soc)).hal_soc, total_mem_size, (*(soc)).wbm_idle_scatter_buf_size);
            if ((num_scatter_bufs) > ((((16 as i32)) as u32))) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scatter bufs size out of bounds\0".as_ptr()) as *const u8), ((b"dp_hw_link_desc_ring_alloc\0".as_ptr()) as *const u8));
                break '__lbl_fail;
            }
            {
                i = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (num_scatter_bufs))) { break '__kf_loop_1; }
                    baseaddr = (((((((&raw mut (*(soc)).wbm_idle_scatter_buf_base_paddr)) as *mut u64)).wrapping_offset((i) as isize))) as *mut u64);
                    buf_size = (*(soc)).wbm_idle_scatter_buf_size;
                    (*((((&raw mut (*(soc)).wbm_idle_scatter_buf_base_vaddr)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize)) = __qdf_mem_alloc_consistent((*(soc)).osdev, (((*((*(soc)).osdev)).dev) as *mut core::ffi::c_void), ((buf_size) as u64), baseaddr, ((b"dp_hw_link_desc_ring_alloc\0".as_ptr()) as *const u8), (((1250 as i32)) as u32));
                    if (!(!((*((((&raw mut (*(soc)).wbm_idle_scatter_buf_base_vaddr)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize))).is_null())) {
                        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Scatter lst memory alloc fail\0".as_ptr()) as *const u8), ((b"dp_hw_link_desc_ring_alloc\0".as_ptr()) as *const u8));
                        break '__lbl_fail;
                    }
                }
            }
            (*(soc)).num_scatter_bufs = num_scatter_bufs;
        }
        return (0 as u32);
    } // label: fail
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((16 as i32)) as u32)))) { break '__kf_loop_2; }
            vaddr = (*((((&raw mut (*(soc)).wbm_idle_scatter_buf_base_vaddr)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize));
            paddr = (*((((&raw mut (*(soc)).wbm_idle_scatter_buf_base_paddr)) as *mut u64)).wrapping_offset((i) as isize));
            if !(vaddr).is_null() {
                __qdf_mem_free_consistent((*(soc)).osdev, (((*((*(soc)).osdev)).dev) as *mut core::ffi::c_void), (((*(soc)).wbm_idle_scatter_buf_size) as u64), vaddr, paddr, (0 as u64));
                vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            }
        }
    }
    return (((2 as i32)) as u32);
    0 as u32
}

// source line 1281
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_hw_link_desc_ring_init(mut soc: *mut dp_soc) -> u32 {
    let mut dp_srng: *mut dp_srng = (((&raw mut (*(soc)).wbm_idle_link_ring)) as *mut dp_srng);
    if !((*(dp_srng)).base_vaddr_unaligned).is_null() {
        if (dp_srng_init(soc, dp_srng, (11 as i32), (0 as i32), (0 as i32))) != 0 {
            return (((16 as i32)) as u32);
        }
    }
    return (0 as u32);
}

// source line 1292
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_hw_link_desc_ring_deinit(mut soc: *mut dp_soc) {
    dp_srng_deinit(soc, (((&raw mut (*(soc)).wbm_idle_link_ring)) as *mut dp_srng), (11 as i32), (0 as i32));
}

// source line 1397
unsafe extern "C" fn dp_ipa_init_alt_tx_ring(mut soc: *mut dp_soc) -> i32 {
    return (0 as i32);
}

// source line 1402
unsafe extern "C" fn dp_ipa_deinit_alt_tx_ring(mut soc: *mut dp_soc) {
}

// source line 1406
unsafe extern "C" fn dp_ipa_alloc_alt_tx_ring(mut soc: *mut dp_soc) -> i32 {
    return (0 as i32);
}

// source line 1411
unsafe extern "C" fn dp_ipa_free_alt_tx_ring(mut soc: *mut dp_soc) {
}

// source line 1415
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_ipa_hal_tx_init_alt_data_ring(mut soc: *mut dp_soc) {
}

// source line 1427
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_soc_reset_cpu_ring_map(mut soc: *mut dp_soc) {
    let mut i: u8 = 0 as u8;
    let mut nss_config: i32 = wlan_cfg_get_dp_soc_nss_cfg((*(soc)).wlan_cfg_ctx);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((18 as i32)))) { break '__kf_loop_1; }
            match ((nss_config) as i128) {
                1 => '__kf_sw_2: {
                    (*((((&raw mut (*(soc)).tx_ring_map)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((((((&raw mut (dp_cpu_ring_map))) as *mut [u8; 18])).wrapping_offset(((1 as i32)) as isize))) as *mut u8)).wrapping_offset((i) as isize));
                    break '__kf_sw_2;
                },
                2 => '__kf_sw_2: {
                    (*((((&raw mut (*(soc)).tx_ring_map)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((((((&raw mut (dp_cpu_ring_map))) as *mut [u8; 18])).wrapping_offset(((2 as i32)) as isize))) as *mut u8)).wrapping_offset((i) as isize));
                    break '__kf_sw_2;
                },
                3 => '__kf_sw_2: {
                    (*((((&raw mut (*(soc)).tx_ring_map)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((((((&raw mut (dp_cpu_ring_map))) as *mut [u8; 18])).wrapping_offset(((3 as i32)) as isize))) as *mut u8)).wrapping_offset((i) as isize));
                    break '__kf_sw_2;
                },
                7 => '__kf_sw_2: {
                    (*((((&raw mut (*(soc)).tx_ring_map)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((((((&raw mut (dp_cpu_ring_map))) as *mut [u8; 18])).wrapping_offset(((4 as i32)) as isize))) as *mut u8)).wrapping_offset((i) as isize));
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ring_map failed due to invalid nss cfg\0".as_ptr()) as *const u8), ((b"dp_soc_reset_cpu_ring_map\0".as_ptr()) as *const u8));
                    break '__kf_sw_2;
                },
            }
        }
    }
}

// source line 1479
unsafe extern "C" fn dp_soc_disable_unused_mac_intr_mask(mut soc: *mut dp_soc, mut mac_num: i32) {
    let mut grp_mask: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut group_number: i32 = 0 as i32;
    grp_mask = (((((((&raw mut (*((*(soc)).wlan_cfg_ctx)).int_host2rxdma_ring_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
    group_number = dp_srng_find_ring_in_mask(mac_num, grp_mask);
    if ((group_number) < ((0 as i32))) {
        __qdf_trace_noop((((124 as i32)) as u32), ((b"%pK: ring not part of any group; ring_type: RXDMA_BUF, mac_num %d\0".as_ptr()) as *const u8), soc, mac_num);
    } else {
        wlan_cfg_set_host2rxdma_ring_mask((*(soc)).wlan_cfg_ctx, group_number, (0 as i32));
    }
    grp_mask = (((((((&raw mut (*((*(soc)).wlan_cfg_ctx)).int_rx_mon_ring_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
    group_number = dp_srng_find_ring_in_mask(mac_num, grp_mask);
    if ((group_number) < ((0 as i32))) {
        __qdf_trace_noop((((124 as i32)) as u32), ((b"%pK: ring not part of any group; ring_type: RXDMA_MONITOR_DST, mac_num %d\0".as_ptr()) as *const u8), soc, mac_num);
    } else {
        wlan_cfg_set_rx_mon_ring_mask((*(soc)).wlan_cfg_ctx, group_number, (0 as i32));
    }
    grp_mask = (((((((&raw mut (*((*(soc)).wlan_cfg_ctx)).int_rxdma2host_ring_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
    group_number = dp_srng_find_ring_in_mask(mac_num, grp_mask);
    if ((group_number) < ((0 as i32))) {
        __qdf_trace_noop((((124 as i32)) as u32), ((b"%pK: ring not part of any group; ring_type: RXDMA_DST, mac_num %d\0".as_ptr()) as *const u8), soc, mac_num);
    } else {
        wlan_cfg_set_rxdma2host_ring_mask((*(soc)).wlan_cfg_ctx, group_number, (0 as i32));
    }
    grp_mask = (((((((&raw mut (*((*(soc)).wlan_cfg_ctx)).int_host2rxdma_mon_ring_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
    group_number = dp_srng_find_ring_in_mask(mac_num, grp_mask);
    if ((group_number) < ((0 as i32))) {
        __qdf_trace_noop((((124 as i32)) as u32), ((b"%pK: ring not part of any group; ring_type: RXDMA_MONITOR_BUF, mac_num %d\0".as_ptr()) as *const u8), soc, mac_num);
    } else {
        wlan_cfg_set_host2rxdma_mon_ring_mask((*(soc)).wlan_cfg_ctx, group_number, (0 as i32));
    }
}

// source line 1608
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_soc_reset_ipa_vlan_intr_mask(mut soc: *mut dp_soc) {
}

// source line 1619
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_soc_reset_intr_mask(mut soc: *mut dp_soc) {
    let mut j: u8 = 0 as u8;
    let mut grp_mask: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut group_number: i32 = 0 as i32;
    let mut mask: i32 = 0 as i32;
    let mut num_ring: i32 = 0 as i32;
    num_ring = (((*(soc)).num_tcl_data_rings) as i32);
    grp_mask = (((((((&raw mut (*((*(soc)).wlan_cfg_ctx)).int_tx_ring_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
    {
        j = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            group_number = dp_srng_find_ring_in_mask(((j) as i32), grp_mask);
            if ((group_number) < ((0 as i32))) {
                __qdf_trace_noop((((124 as i32)) as u32), ((b"%pK: ring not part of any group; ring_type: %d,ring_num %d\0".as_ptr()) as *const u8), soc, (13 as i32), ((j) as i32));
                continue '__kf_loop_1;
            }
            mask = wlan_cfg_get_tx_ring_mask((*(soc)).wlan_cfg_ctx, group_number);
            if (((!((dp_soc_ring_if_nss_offloaded(soc, (((13 as i32)) as u32), ((j) as i32))) != 0))) && ((!((mask) != 0)))) {
                continue '__kf_loop_1;
            }
            { let __old = mask; let __nv = (__old & ((!((((1 as i32)) << ((((j) as i32)) as u32)))))); mask = __nv; __nv };
            wlan_cfg_set_tx_ring_mask((*(soc)).wlan_cfg_ctx, group_number, mask);
        }
    }
    num_ring = (((*(soc)).num_reo_dest_rings) as i32);
    grp_mask = (((((((&raw mut (*((*(soc)).wlan_cfg_ctx)).int_rx_ring_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
    {
        j = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as i32)) < ((8 as i32)))) { break '__kf_loop_2; }
            group_number = dp_srng_find_ring_in_mask(((j) as i32), grp_mask);
            if ((group_number) < ((0 as i32))) {
                __qdf_trace_noop((((124 as i32)) as u32), ((b"%pK: ring not part of any group; ring_type: %d,ring_num %d\0".as_ptr()) as *const u8), soc, (0 as i32), ((j) as i32));
                continue '__kf_loop_2;
            }
            mask = wlan_cfg_get_rx_ring_mask((*(soc)).wlan_cfg_ctx, group_number);
            if (((!((dp_soc_ring_if_nss_offloaded(soc, (0 as u32), ((j) as i32))) != 0))) && ((!((mask) != 0)))) {
                continue '__kf_loop_2;
            }
            { let __old = mask; let __nv = (__old & ((!((((1 as i32)) << ((((j) as i32)) as u32)))))); mask = __nv; __nv };
            wlan_cfg_set_rx_ring_mask((*(soc)).wlan_cfg_ctx, group_number, mask);
        }
    }
    grp_mask = (((((((&raw mut (*((*(soc)).wlan_cfg_ctx)).int_host2rxdma_ring_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
    {
        j = (0 as u8);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as i32)) < ((1 as i32)))) { break '__kf_loop_3; }
            let mut lmac_id: i32 = wlan_cfg_get_hw_mac_idx((*(soc)).wlan_cfg_ctx, ((j) as i32));
            if (!((dp_soc_ring_if_nss_offloaded(soc, (((14 as i32)) as u32), ((j) as i32))) != 0)) {
                continue '__kf_loop_3;
            }
            group_number = dp_srng_find_ring_in_mask(lmac_id, grp_mask);
            if ((group_number) < ((0 as i32))) {
                __qdf_trace_noop((((124 as i32)) as u32), ((b"%pK: ring not part of any group; ring_type: %d,ring_num %d\0".as_ptr()) as *const u8), soc, (0 as i32), lmac_id);
                continue '__kf_loop_3;
            }
            mask = wlan_cfg_get_host2rxdma_ring_mask((*(soc)).wlan_cfg_ctx, group_number);
            { let __old = mask; let __nv = (__old & ((!((((1 as i32)) << ((lmac_id) as u32)))))); mask = __nv; __nv };
            wlan_cfg_set_host2rxdma_ring_mask((*(soc)).wlan_cfg_ctx, group_number, mask);
        }
    }
    grp_mask = (((((((&raw mut (*((*(soc)).wlan_cfg_ctx)).int_rx_err_ring_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
    {
        j = (0 as u8);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as i32)) < (num_ring))) { break '__kf_loop_4; }
            if (!((dp_soc_ring_if_nss_offloaded(soc, (((1 as i32)) as u32), ((j) as i32))) != 0)) {
                continue '__kf_loop_4;
            }
            group_number = dp_srng_find_ring_in_mask(((j) as i32), grp_mask);
            if ((group_number) < ((0 as i32))) {
                __qdf_trace_noop((((124 as i32)) as u32), ((b"%pK: ring not part of any group; ring_type: %d,ring_num %d\0".as_ptr()) as *const u8), soc, (1 as i32), ((j) as i32));
                continue '__kf_loop_4;
            }
            wlan_cfg_set_rx_err_ring_mask((*(soc)).wlan_cfg_ctx, group_number, (0 as i32));
        }
    }
}

// source line 1863
unsafe extern "C" fn dp_reo_ring_selection(mut value: u32, mut ring: *mut u32) -> u8 {
    let mut num: u8 = (0 as u8);
    match ((value) as i128) {
        255 => '__kf_sw_1: {
            num = (((8 as i32)) as u8);
            (*(ring).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as u32);
            (*(ring).wrapping_offset(((1 as i32)) as isize)) = (((2 as i32)) as u32);
            (*(ring).wrapping_offset(((2 as i32)) as isize)) = (((3 as i32)) as u32);
            (*(ring).wrapping_offset(((3 as i32)) as isize)) = (((4 as i32)) as u32);
            (*(ring).wrapping_offset(((4 as i32)) as isize)) = (((7 as i32)) as u32);
            (*(ring).wrapping_offset(((5 as i32)) as isize)) = (((8 as i32)) as u32);
            (*(ring).wrapping_offset(((6 as i32)) as isize)) = (((9 as i32)) as u32);
            (*(ring).wrapping_offset(((7 as i32)) as isize)) = (((10 as i32)) as u32);
            break '__kf_sw_1;
        },
        63 => '__kf_sw_1: {
            num = (((6 as i32)) as u8);
            (*(ring).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as u32);
            (*(ring).wrapping_offset(((1 as i32)) as isize)) = (((2 as i32)) as u32);
            (*(ring).wrapping_offset(((2 as i32)) as isize)) = (((3 as i32)) as u32);
            (*(ring).wrapping_offset(((3 as i32)) as isize)) = (((4 as i32)) as u32);
            (*(ring).wrapping_offset(((4 as i32)) as isize)) = (((7 as i32)) as u32);
            (*(ring).wrapping_offset(((5 as i32)) as isize)) = (((8 as i32)) as u32);
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            num = (((4 as i32)) as u8);
            (*(ring).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as u32);
            (*(ring).wrapping_offset(((1 as i32)) as isize)) = (((2 as i32)) as u32);
            (*(ring).wrapping_offset(((2 as i32)) as isize)) = (((3 as i32)) as u32);
            (*(ring).wrapping_offset(((3 as i32)) as isize)) = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            num = (((3 as i32)) as u8);
            (*(ring).wrapping_offset(((0 as i32)) as isize)) = (((2 as i32)) as u32);
            (*(ring).wrapping_offset(((1 as i32)) as isize)) = (((3 as i32)) as u32);
            (*(ring).wrapping_offset(((2 as i32)) as isize)) = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            num = (((3 as i32)) as u8);
            (*(ring).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as u32);
            (*(ring).wrapping_offset(((1 as i32)) as isize)) = (((3 as i32)) as u32);
            (*(ring).wrapping_offset(((2 as i32)) as isize)) = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            num = (((2 as i32)) as u8);
            (*(ring).wrapping_offset(((0 as i32)) as isize)) = (((3 as i32)) as u32);
            (*(ring).wrapping_offset(((1 as i32)) as isize)) = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            num = (((3 as i32)) as u8);
            (*(ring).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as u32);
            (*(ring).wrapping_offset(((1 as i32)) as isize)) = (((2 as i32)) as u32);
            (*(ring).wrapping_offset(((2 as i32)) as isize)) = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            num = (((2 as i32)) as u8);
            (*(ring).wrapping_offset(((0 as i32)) as isize)) = (((2 as i32)) as u32);
            (*(ring).wrapping_offset(((1 as i32)) as isize)) = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            num = (((2 as i32)) as u8);
            (*(ring).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as u32);
            (*(ring).wrapping_offset(((1 as i32)) as isize)) = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            num = (((1 as i32)) as u8);
            (*(ring).wrapping_offset(((0 as i32)) as isize)) = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            num = (((3 as i32)) as u8);
            (*(ring).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as u32);
            (*(ring).wrapping_offset(((1 as i32)) as isize)) = (((2 as i32)) as u32);
            (*(ring).wrapping_offset(((2 as i32)) as isize)) = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            num = (((2 as i32)) as u8);
            (*(ring).wrapping_offset(((0 as i32)) as isize)) = (((2 as i32)) as u32);
            (*(ring).wrapping_offset(((1 as i32)) as isize)) = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            num = (((2 as i32)) as u8);
            (*(ring).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as u32);
            (*(ring).wrapping_offset(((1 as i32)) as isize)) = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            num = (((1 as i32)) as u8);
            (*(ring).wrapping_offset(((0 as i32)) as isize)) = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            num = (((2 as i32)) as u8);
            (*(ring).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as u32);
            (*(ring).wrapping_offset(((1 as i32)) as isize)) = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            num = (((1 as i32)) as u8);
            (*(ring).wrapping_offset(((0 as i32)) as isize)) = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            num = (((1 as i32)) as u8);
            (*(ring).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unknown reo ring map 0x%x\0".as_ptr()) as *const u8), ((b"dp_reo_ring_selection\0".as_ptr()) as *const u8), value);
            {
                {
                }
            }
        },
    }
    return num;
}

// source line 1975
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_reo_remap_config(mut soc: *mut dp_soc, mut remap0: *mut u32, mut remap1: *mut u32, mut remap2: *mut u32) -> bool {
    let mut offload_radio: u8 = ((wlan_cfg_get_dp_soc_nss_cfg((*(soc)).wlan_cfg_ctx)) as u8);
    let mut reo_config: u32 = wlan_cfg_get_reo_rings_mapping((*(soc)).wlan_cfg_ctx);
    let mut num: u8 = 0 as u8;
    let mut ring: [u32; 8] = core::mem::zeroed::<[u32; 8]>();
    let mut value: u32 = 0 as u32;
    match ((((offload_radio) as i32)) as i128) {
        0 => '__kf_sw_1: {
            value = ((reo_config) & ((((255 as i32)) as u32)));
            num = dp_reo_ring_selection(value, (((&raw mut (ring))) as *mut u32));
            hal_compute_reo_remap_ix2_ix3((*(soc)).hal_soc, (((&raw mut (ring))) as *mut u32), ((num) as u32), remap1, remap2);
            hal_compute_reo_remap_ix0((*(soc)).hal_soc, remap0);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            value = ((reo_config) & ((((14 as i32)) as u32)));
            num = dp_reo_ring_selection(value, (((&raw mut (ring))) as *mut u32));
            hal_compute_reo_remap_ix2_ix3((*(soc)).hal_soc, (((&raw mut (ring))) as *mut u32), ((num) as u32), remap1, remap2);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            value = ((reo_config) & ((((13 as i32)) as u32)));
            num = dp_reo_ring_selection(value, (((&raw mut (ring))) as *mut u32));
            hal_compute_reo_remap_ix2_ix3((*(soc)).hal_soc, (((&raw mut (ring))) as *mut u32), ((num) as u32), remap1, remap2);
            break '__kf_sw_1;
        },
        3 | 7 => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
        _ => {}
    }
    __qdf_trace_noop((((69 as i32)) as u32), ((b"remap1 %x remap2 %x offload_radio %u\0".as_ptr()) as *const u8), (*(remap1)), (*(remap2)), ((offload_radio) as i32));
    return ((1 as i32)) != 0;
}

// source line 2020
unsafe extern "C" fn dp_ipa_get_tx_ring_size(mut ring_num: i32, mut tx_ipa_ring_sz: *mut i32, mut soc_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt) {
}

// source line 2025
unsafe extern "C" fn dp_ipa_get_tx_comp_ring_size(mut tx_comp_ring_num: i32, mut tx_comp_ipa_ring_sz: *mut i32, mut soc_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt) {
}

// source line 2050
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_reo_frag_dst_set(mut soc: *mut dp_soc, mut frag_dst_ring: *mut u8) {
    let mut offload_radio: u8 = ((wlan_cfg_get_dp_soc_nss_cfg((*(soc)).wlan_cfg_ctx)) as u8);
    match ((((offload_radio) as i32)) as i128) {
        0 => '__kf_sw_1: {
            (*(frag_dst_ring)) = (0 as u8);
            break '__kf_sw_1;
        },
        1 | 3 | 7 => '__kf_sw_1: {
            (*(frag_dst_ring)) = (((7 as i32)) as u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_reo_frag_dst_set invalid offload radio config\0".as_ptr()) as *const u8), ((b"dp_reo_frag_dst_set\0".as_ptr()) as *const u8), soc);
            break '__kf_sw_1;
        },
    }
}

// source line 2074
#[inline(always)]
unsafe extern "C" fn dp_create_ext_stats_event(mut soc: *mut dp_soc) {
    qdf_event_create((((&raw mut (*(soc)).rx_hw_stats_event)) as *mut qdf_evt));
}

// source line 2084
unsafe extern "C" fn dp_deinit_tx_pair_by_index(mut soc: *mut dp_soc, mut index: i32) {
    let mut tcl_ring_num: i32 = 0 as i32;
    let mut wbm_ring_num: i32 = 0 as i32;
    wlan_cfg_get_tcl_wbm_ring_num_for_index((*(soc)).wlan_cfg_ctx, index, (((&raw mut (tcl_ring_num))) as *mut i32), (((&raw mut (wbm_ring_num))) as *mut i32));
    if ((tcl_ring_num) == (((1 as i32)).wrapping_neg())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: incorrect tcl ring num for index %u\0".as_ptr()) as *const u8), ((b"dp_deinit_tx_pair_by_index\0".as_ptr()) as *const u8), index);
        return;
    }
    dp_ssr_dump_srng_unregister(((b"tcl_data_ring\0".as_ptr()) as *mut u8), index);
    dp_ssr_dump_srng_unregister(((b"tx_comp_ring\0".as_ptr()) as *mut u8), index);
    wlan_minidump_remove(((*((((&raw mut (*(soc)).tcl_data_ring)) as *mut dp_srng)).wrapping_offset((index) as isize))).base_vaddr_unaligned, ((((*((((&raw mut (*(soc)).tcl_data_ring)) as *mut dp_srng)).wrapping_offset((index) as isize))).alloc_size) as u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((32 as i32)) as u32), ((b"tcl_data_ring\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: index %u tcl %u wbm %u\0".as_ptr()) as *const u8), ((b"dp_deinit_tx_pair_by_index\0".as_ptr()) as *const u8), index, tcl_ring_num, wbm_ring_num);
    dp_srng_deinit(soc, (((((((&raw mut (*(soc)).tcl_data_ring)) as *mut dp_srng)).wrapping_offset((index) as isize))) as *mut dp_srng), (5 as i32), tcl_ring_num);
    if ((wbm_ring_num) == ((15 as i32))) {
        return;
    }
    wlan_minidump_remove(((*((((&raw mut (*(soc)).tx_comp_ring)) as *mut dp_srng)).wrapping_offset((index) as isize))).base_vaddr_unaligned, ((((*((((&raw mut (*(soc)).tx_comp_ring)) as *mut dp_srng)).wrapping_offset((index) as isize))).alloc_size) as u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((35 as i32)) as u32), ((b"tcl_comp_ring\0".as_ptr()) as *const u8));
    dp_srng_deinit(soc, (((((((&raw mut (*(soc)).tx_comp_ring)) as *mut dp_srng)).wrapping_offset((index) as isize))) as *mut dp_srng), (13 as i32), wbm_ring_num);
}

// source line 2130
unsafe extern "C" fn dp_init_tx_ring_pair_by_index(mut soc: *mut dp_soc, mut index: u8) -> u32 {
    let mut tcl_ring_num: i32 = 0 as i32;
    let mut wbm_ring_num: i32 = 0 as i32;
    let mut bm_id: u8 = 0 as u8;
    '__lbl_fail1: {
        '__lbl_set_rbm: {
            if ((((index) as i32)) >= ((5 as i32))) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unexpected index!\0".as_ptr()) as *const u8), ((b"dp_init_tx_ring_pair_by_index\0".as_ptr()) as *const u8));
                {
                    {
                    }
                }
                break '__lbl_fail1;
            }
            wlan_cfg_get_tcl_wbm_ring_num_for_index((*(soc)).wlan_cfg_ctx, ((index) as i32), (((&raw mut (tcl_ring_num))) as *mut i32), (((&raw mut (wbm_ring_num))) as *mut i32));
            if ((tcl_ring_num) == (((1 as i32)).wrapping_neg())) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: incorrect tcl ring num for index %u\0".as_ptr()) as *const u8), ((b"dp_init_tx_ring_pair_by_index\0".as_ptr()) as *const u8), ((index) as i32));
                break '__lbl_fail1;
            }
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: index %u tcl %u wbm %u\0".as_ptr()) as *const u8), ((b"dp_init_tx_ring_pair_by_index\0".as_ptr()) as *const u8), ((index) as i32), tcl_ring_num, wbm_ring_num);
            if (dp_srng_init(soc, (((((((&raw mut (*(soc)).tcl_data_ring)) as *mut dp_srng)).wrapping_offset((index) as isize))) as *mut dp_srng), (5 as i32), tcl_ring_num, (0 as i32))) != 0 {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dp_srng_init failed for tcl_data_ring\0".as_ptr()) as *const u8), ((b"dp_init_tx_ring_pair_by_index\0".as_ptr()) as *const u8));
                break '__lbl_fail1;
            }
            wlan_minidump_log(((*((((&raw mut (*(soc)).tcl_data_ring)) as *mut dp_srng)).wrapping_offset((index) as isize))).base_vaddr_unaligned, ((((*((((&raw mut (*(soc)).tcl_data_ring)) as *mut dp_srng)).wrapping_offset((index) as isize))).alloc_size) as u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((32 as i32)) as u32), ((b"tcl_data_ring\0".as_ptr()) as *const u8));
            if ((wbm_ring_num) == ((15 as i32))) {
                break '__lbl_set_rbm;
            }
            if (dp_srng_init(soc, (((((((&raw mut (*(soc)).tx_comp_ring)) as *mut dp_srng)).wrapping_offset((index) as isize))) as *mut dp_srng), (13 as i32), wbm_ring_num, (0 as i32))) != 0 {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dp_srng_init failed for tx_comp_ring\0".as_ptr()) as *const u8), ((b"dp_init_tx_ring_pair_by_index\0".as_ptr()) as *const u8));
                break '__lbl_fail1;
            }
            dp_ssr_dump_srng_register(((b"tcl_data_ring\0".as_ptr()) as *mut u8), (((((((&raw mut (*(soc)).tcl_data_ring)) as *mut dp_srng)).wrapping_offset((index) as isize))) as *mut dp_srng), ((index) as i32));
            dp_ssr_dump_srng_register(((b"tx_comp_ring\0".as_ptr()) as *mut u8), (((((((&raw mut (*(soc)).tx_comp_ring)) as *mut dp_srng)).wrapping_offset((index) as isize))) as *mut dp_srng), ((index) as i32));
            wlan_minidump_log(((*((((&raw mut (*(soc)).tx_comp_ring)) as *mut dp_srng)).wrapping_offset((index) as isize))).base_vaddr_unaligned, ((((*((((&raw mut (*(soc)).tx_comp_ring)) as *mut dp_srng)).wrapping_offset((index) as isize))).alloc_size) as u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((35 as i32)) as u32), ((b"tcl_comp_ring\0".as_ptr()) as *const u8));
        } // label: set_rbm
        bm_id = ((wlan_cfg_get_rbm_id_for_index((*(soc)).wlan_cfg_ctx, tcl_ring_num)) as u8);
        ((((*(soc)).arch_ops).tx_implicit_rbm_set).unwrap_unchecked())(soc, ((tcl_ring_num) as u8), bm_id);
        return (0 as u32);
    } // label: fail1
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 2194
unsafe extern "C" fn dp_free_tx_ring_pair_by_index(mut soc: *mut dp_soc, mut index: u8) {
    __qdf_trace_noop((((69 as i32)) as u32), ((b"index %u\0".as_ptr()) as *const u8), ((index) as i32));
    dp_srng_free(soc, (((((((&raw mut (*(soc)).tcl_data_ring)) as *mut dp_srng)).wrapping_offset((index) as isize))) as *mut dp_srng));
    dp_srng_free(soc, (((((((&raw mut (*(soc)).tx_comp_ring)) as *mut dp_srng)).wrapping_offset((index) as isize))) as *mut dp_srng));
}

// source line 2209
unsafe extern "C" fn dp_alloc_tx_ring_pair_by_index(mut soc: *mut dp_soc, mut index: u8) -> u32 {
    let mut tx_ring_size: i32 = 0 as i32;
    let mut tx_comp_ring_size: i32 = 0 as i32;
    let mut soc_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cfg_dp_soc_ctxt);
    let mut cached: i32 = 0 as i32;
    '__lbl_fail1: {
        soc_cfg_ctx = (*(soc)).wlan_cfg_ctx;
        cached = (0 as i32);
        if ((((index) as i32)) >= ((5 as i32))) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unexpected index!\0".as_ptr()) as *const u8), ((b"dp_alloc_tx_ring_pair_by_index\0".as_ptr()) as *const u8));
            {
                {
                }
            }
            break '__lbl_fail1;
        }
        __qdf_trace_noop((((69 as i32)) as u32), ((b"index %u\0".as_ptr()) as *const u8), ((index) as i32));
        tx_ring_size = wlan_cfg_tx_ring_size(soc_cfg_ctx, ((index) as i32));
        dp_ipa_get_tx_ring_size(((index) as i32), (((&raw mut (tx_ring_size))) as *mut i32), soc_cfg_ctx);
        if (dp_srng_alloc(soc, (((((((&raw mut (*(soc)).tcl_data_ring)) as *mut dp_srng)).wrapping_offset((index) as isize))) as *mut dp_srng), (5 as i32), ((tx_ring_size) as u32), (cached) != 0)) != 0 {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dp_srng_alloc failed for tcl_data_ring\0".as_ptr()) as *const u8), ((b"dp_alloc_tx_ring_pair_by_index\0".as_ptr()) as *const u8));
            break '__lbl_fail1;
        }
        tx_comp_ring_size = wlan_cfg_tx_comp_ring_size(soc_cfg_ctx, ((index) as i32));
        dp_ipa_get_tx_comp_ring_size(((index) as i32), (((&raw mut (tx_comp_ring_size))) as *mut i32), soc_cfg_ctx);
        if (!((wlan_cfg_get_dp_soc_nss_cfg(soc_cfg_ctx)) != 0)) {
            cached = (0 as i32);
        }
        if ((wlan_cfg_get_wbm_ring_num_for_index((*(soc)).wlan_cfg_ctx, ((index) as i32))) == ((15 as i32))) {
            return (0 as u32);
        }
        if (dp_srng_alloc(soc, (((((((&raw mut (*(soc)).tx_comp_ring)) as *mut dp_srng)).wrapping_offset((index) as isize))) as *mut dp_srng), (13 as i32), ((tx_comp_ring_size) as u32), (cached) != 0)) != 0 {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dp_srng_alloc failed for tx_comp_ring\0".as_ptr()) as *const u8), ((b"dp_alloc_tx_ring_pair_by_index\0".as_ptr()) as *const u8));
            break '__lbl_fail1;
        }
        if (((*(soc)).arch_ops).tx_comp_ring_desc_mark_invalid).is_some() {
            ((((*(soc)).arch_ops).tx_comp_ring_desc_mark_invalid).unwrap_unchecked())(soc, (((((((&raw mut (*(soc)).tx_comp_ring)) as *mut dp_srng)).wrapping_offset((index) as isize))) as *mut dp_srng));
        }
        return (0 as u32);
    } // label: fail1
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 2266
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_dscp_tid_map_setup(mut pdev: *mut dp_pdev) {
    let mut map_id: u8 = 0 as u8;
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    if (!(!(soc).is_null())) {
        return;
    }
    {
        map_id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = map_id; let __nv = (__old).wrapping_add(1); map_id = __nv; __old }; }
            if !(((((map_id) as i32)) < ((16 as i32)))) { break '__kf_loop_1; }
            qdf_mem_copy((((((((((&raw mut (*(pdev)).dscp_tid_map)) as *mut [u8; 70])).wrapping_offset((map_id) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (default_dscp_tid_map))) as *mut u8)) as *const core::ffi::c_void), (((70u64)) as u32));
        }
    }
    {
        map_id = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = map_id; let __nv = (__old).wrapping_add(1); map_id = __nv; __old }; }
            if !(((((map_id) as i32)) < ((((*(soc)).num_hw_dscp_tid_map) as i32)))) { break '__kf_loop_2; }
            hal_tx_set_dscp_tid_map((*(soc)).hal_soc, (((&raw mut (default_dscp_tid_map))) as *mut u8), map_id);
        }
    }
}

// source line 2294
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_pcp_tid_map_setup(mut pdev: *mut dp_pdev) {
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    if (!(!(soc).is_null())) {
        return;
    }
    qdf_mem_copy((((((&raw mut (*(soc)).pcp_tid_map)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (default_pcp_tid_map))) as *mut u8)) as *const core::ffi::c_void), (((8u64)) as u32));
    hal_tx_set_pcp_tid_map_default((*(soc)).hal_soc, (((&raw mut (default_pcp_tid_map))) as *mut u8));
}

// source line 2309
#[inline(always)]
unsafe extern "C" fn dp_reo_desc_freelist_destroy(mut soc: *mut dp_soc) {
    let mut desc: *mut reo_desc_list_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reo_desc_list_node);
    let mut rx_tid: *mut dp_rx_tid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid);
    qdf_spin_lock_bh((((&raw mut (*(soc)).reo_desc_freelist_lock)) as *mut qdf_spinlock), ((b"dp_reo_desc_freelist_destroy\0".as_ptr()) as *const u8));
    '__kf_loop_1: while ((qdf_list_remove_front((((&raw mut (*(soc)).reo_desc_freelist)) as *mut qdf_list_s), (((((&raw mut (desc))) as *mut *mut reo_desc_list_node)) as *mut *mut list_head))) == ((0 as u32))) {
        rx_tid = (((&raw mut (*(desc)).rx_tid)) as *mut dp_rx_tid);
        qdf_mem_unmap_nbytes_single((*(soc)).osdev, (*(rx_tid)).hw_qdesc_paddr, (0 as u32), (((*(rx_tid)).hw_qdesc_alloc_size) as i32));
        __qdf_mem_free((*(rx_tid)).hw_qdesc_vaddr_unaligned);
        __qdf_mem_free(((desc) as *mut core::ffi::c_void));
    }
    qdf_spin_unlock_bh((((&raw mut (*(soc)).reo_desc_freelist_lock)) as *mut qdf_spinlock));
    qdf_list_destroy((((&raw mut (*(soc)).reo_desc_freelist)) as *mut qdf_list_s));
    qdf_spinlock_destroy((((&raw mut (*(soc)).reo_desc_freelist_lock)) as *mut qdf_spinlock));
}

// source line 2338
unsafe extern "C" fn dp_reo_desc_deferred_freelist_create(mut soc: *mut dp_soc) {
    qdf_spinlock_create((((&raw mut (*(soc)).reo_desc_deferred_freelist_lock)) as *mut qdf_spinlock), ((b"dp_reo_desc_deferred_freelist_create\0".as_ptr()) as *const u8), (2340 as i32));
    qdf_list_create((((&raw mut (*(soc)).reo_desc_deferred_freelist)) as *mut qdf_list_s), (((256 as i32)) as u32));
    (*(soc)).reo_desc_deferred_freelist_init = ((1 as i32)) != 0;
}

// source line 2353
unsafe extern "C" fn dp_reo_desc_deferred_freelist_destroy(mut soc: *mut dp_soc) {
    let mut desc: *mut reo_desc_deferred_freelist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reo_desc_deferred_freelist_node);
    qdf_spin_lock_bh((((&raw mut (*(soc)).reo_desc_deferred_freelist_lock)) as *mut qdf_spinlock), ((b"dp_reo_desc_deferred_freelist_destroy\0".as_ptr()) as *const u8));
    (*(soc)).reo_desc_deferred_freelist_init = ((0 as i32)) != 0;
    '__kf_loop_1: while ((qdf_list_remove_front((((&raw mut (*(soc)).reo_desc_deferred_freelist)) as *mut qdf_list_s), (((((&raw mut (desc))) as *mut *mut reo_desc_deferred_freelist_node)) as *mut *mut list_head))) == ((0 as u32))) {
        qdf_mem_unmap_nbytes_single((*(soc)).osdev, (*(desc)).hw_qdesc_paddr, (0 as u32), (((*(desc)).hw_qdesc_alloc_size) as i32));
        __qdf_mem_free((*(desc)).hw_qdesc_vaddr_unaligned);
        __qdf_mem_free(((desc) as *mut core::ffi::c_void));
    }
    qdf_spin_unlock_bh((((&raw mut (*(soc)).reo_desc_deferred_freelist_lock)) as *mut qdf_spinlock));
    qdf_list_destroy((((&raw mut (*(soc)).reo_desc_deferred_freelist)) as *mut qdf_list_s));
    qdf_spinlock_destroy((((&raw mut (*(soc)).reo_desc_deferred_freelist_lock)) as *mut qdf_spinlock));
}

// source line 2388
unsafe extern "C" fn dp_soc_reset_txrx_ring_map(mut soc: *mut dp_soc) {
    let mut i: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((18 as i32)) as u32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(soc)).tx_ring_map)) as *mut u8)).wrapping_offset((i) as isize)) = (0 as u8);
        }
    }
}

// source line 2403
unsafe extern "C" fn dp_soc_rx_buf_map_lock_init(mut soc: *mut dp_soc) {
    qdf_spinlock_create((((&raw mut (*(soc)).rx_buf_map_lock)) as *mut qdf_spinlock), ((b"dp_soc_rx_buf_map_lock_init\0".as_ptr()) as *const u8), (2405 as i32));
}

// source line 2414
unsafe extern "C" fn dp_soc_rx_buf_map_lock_deinit(mut soc: *mut dp_soc) {
    qdf_spinlock_destroy((((&raw mut (*(soc)).rx_buf_map_lock)) as *mut qdf_spinlock));
}

// source line 2437
#[inline(always)]
unsafe extern "C" fn dp_ipa_rx_desc_freelist_destroy(mut soc: *mut dp_soc) {
}

// source line 2447
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_soc_deinit(mut txrx_soc: *mut core::ffi::c_void) {
    let mut soc: *mut dp_soc = ((txrx_soc) as *mut dp_soc);
    let mut htt_soc: *mut htt_soc = (*(soc)).htt_handle;
    dp_monitor_soc_deinit(soc);
    dp_peer_unmap_track_deinit(soc);
    if (*(soc)).peer_map_attach_success {
        dp_peer_find_detach(soc);
        ((((*(soc)).arch_ops).txrx_peer_map_detach).unwrap_unchecked())(soc);
        (*(soc)).peer_map_attach_success = ((0 as i32)) != 0;
    }
    dp_soc_rx_buf_map_lock_deinit(soc);
    qdf_flush_work((((&raw mut ((*(soc)).htt_stats).work)) as *mut __qdf_work_t));
    qdf_disable_work((((&raw mut ((*(soc)).htt_stats).work)) as *mut __qdf_work_t));
    qdf_spinlock_destroy((((&raw mut ((*(soc)).htt_stats).lock)) as *mut qdf_spinlock));
    dp_soc_reset_txrx_ring_map(soc);
    dp_reo_desc_freelist_destroy(soc);
    dp_reo_desc_deferred_freelist_destroy(soc);
    qdf_spinlock_destroy((((&raw mut (*(soc)).rx_hw_stats_lock)) as *mut qdf_spinlock));
    qdf_spinlock_destroy((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock));
    dp_peer_mec_spinlock_destroy(soc);
    dp_soc_sawf_deinit(soc);
    qdf_nbuf_queue_free((((&raw mut ((*(soc)).htt_stats).msg)) as *mut __qdf_nbuf_qhead));
    qdf_nbuf_queue_free((((&raw mut (*(soc)).invalid_buf_queue)) as *mut __qdf_nbuf_qhead));
    qdf_spinlock_destroy((((&raw mut (((*(soc)).rx).defrag).defrag_lock)) as *mut qdf_spinlock));
    qdf_spinlock_destroy((((&raw mut (*(soc)).vdev_map_lock)) as *mut qdf_spinlock));
    dp_reo_cmdlist_destroy(soc);
    qdf_spinlock_destroy((((&raw mut ((*(soc)).rx).reo_cmd_lock)) as *mut qdf_spinlock));
    dp_soc_tx_desc_sw_pools_deinit(soc);
    dp_soc_srng_deinit(soc);
    dp_ipa_uc_detach(soc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev));
    dp_deinit_ipa_rx_alt_refill_buf_ring(soc);
    dp_deinit_ipa_rx_refill_buf_ring(soc);
    dp_hw_link_desc_ring_deinit(soc);
    dp_soc_print_inactive_objects(soc);
    qdf_spinlock_destroy((((&raw mut (*(soc)).inactive_peer_list_lock)) as *mut qdf_spinlock));
    qdf_spinlock_destroy((((&raw mut (*(soc)).inactive_vdev_list_lock)) as *mut qdf_spinlock));
    dp_ipa_rx_desc_freelist_destroy(soc);
    htt_soc_htc_dealloc((*(soc)).htt_handle);
    htt_soc_detach(htt_soc);
    dp_rx_wbm_sg_list_deinit(soc);
    wlan_minidump_remove(((soc) as *mut core::ffi::c_void), (19656u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((20 as i32)) as u32), ((b"dp_soc\0".as_ptr()) as *const u8));
}

// source line 2549
#[inline(always)]
unsafe extern "C" fn dp_pdev_srng_skip_rxdma_dst_ring_setup(mut soc: *mut dp_soc, mut lmac_id: u8) -> u32 {
    return (((16 as i32)) as u32);
}

// source line 2556
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_htt_setup_rxdma_err_dst_ring(mut soc: *mut dp_soc, mut mac_id: i32, mut lmac_id: i32) {
    let mut status: u32 = 0 as u32;
    if !(((*((((&raw mut (*(soc)).rxdma_err_dst_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))).hal_srng).is_null() {
        status = dp_pdev_srng_skip_rxdma_dst_ring_setup(soc, ((lmac_id) as u8));
        if (((0 as u32)) == (status)) {
            return;
        }
        htt_srng_setup((*(soc)).htt_handle, mac_id, ((*((((&raw mut (*(soc)).rxdma_err_dst_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))).hal_srng, (15 as i32));
    }
}

// source line 2573
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_vdev_get_default_reo_hash(mut vdev: *mut dp_vdev, mut reo_dest: *mut u32, mut hash_based: *mut bool) {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut pdev: *mut dp_pdev = (*(vdev)).pdev;
    soc = (*(pdev)).soc;
    if (((((*(vdev)).opmode) == ((((7 as i32)) as u32)))) && ((((dp_get_passthru_ampdu_support(soc)) as i32)) != 0)) {
        (*(hash_based)) = ((0 as i32)) != 0;
        (*(reo_dest)) = (((1 as i32)) as u32);
        return;
    }
    if (!((wlan_cfg_get_dp_pdev_nss_enabled((*(pdev)).wlan_cfg_ctx)) != 0)) {
        (*(hash_based)) = wlan_cfg_is_rx_hash_enabled((*(soc)).wlan_cfg_ctx);
    }
    (*(reo_dest)) = (*(pdev)).reo_dest;
}

// source line 2697
unsafe extern "C" fn dp_peer_setup_get_reo_hash(mut vdev: *mut dp_vdev, mut setup_info: *mut cdp_peer_setup_info, mut reo_dest: *mut u32, mut hash_based: *mut bool, mut lmac_peer_id_msb: *mut u8) {
    let mut soc: *mut dp_soc = (*((*(vdev)).pdev)).soc;
    ((((*(soc)).arch_ops).peer_get_reo_hash).unwrap_unchecked())(vdev, setup_info, reo_dest, hash_based, lmac_peer_id_msb);
}

// source line 2712
#[inline(always)]
unsafe extern "C" fn dp_peer_get_local_link_id(mut peer: *mut dp_peer, mut txrx_peer: *mut dp_txrx_peer) -> u8 {
    let mut ll_id_peer_map: *mut dp_local_link_id_peer_map = (((((((&raw mut (*(txrx_peer)).ll_id_peer_map)) as *mut dp_local_link_id_peer_map)).wrapping_offset(((0 as i32)) as isize))) as *mut dp_local_link_id_peer_map);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            if (((((((*(ll_id_peer_map).wrapping_offset((i) as isize))).in_use) as i32)) != 0) && ((!((qdf_mem_cmp((((((((((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((((((((&raw mut (((*(ll_id_peer_map).wrapping_offset((i) as isize))).mac_addr).raw)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)))) {
                return ((((((((*(ll_id_peer_map).wrapping_offset((i) as isize))).local_link_id) as i32)).wrapping_add((1 as i32)))) as u8);
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_2; }
            if (((*(ll_id_peer_map).wrapping_offset((i) as isize))).in_use) != 0 {
                continue '__kf_loop_2;
            }
            ((*(ll_id_peer_map).wrapping_offset((i) as isize))).in_use = (((1 as i32)) as u8);
            ((*(ll_id_peer_map).wrapping_offset((i) as isize))).local_link_id = ((i) as u8);
            qdf_mem_copy((((((((((&raw mut (((*(ll_id_peer_map).wrapping_offset((i) as isize))).mac_addr).raw)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            return ((((((((*(ll_id_peer_map).wrapping_offset((i) as isize))).local_link_id) as i32)).wrapping_add((1 as i32)))) as u8);
        }
    }
    return (0 as u8);
}

// source line 2756
#[inline(always)]
unsafe extern "C" fn dp_peer_set_local_link_id(mut peer: *mut dp_peer) {
    let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    if (!((((((*(peer)).peer_type) == ((((1 as i32)) as u32)))) && (!((*(peer)).mld_peer).is_null())))) {
        return;
    }
    txrx_peer = dp_get_txrx_peer(peer);
    if !(txrx_peer).is_null() {
        (*(peer)).local_link_id = dp_peer_get_local_link_id(peer, txrx_peer);
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Peer %pM txrx_peer %pK local_link_id %d\0".as_ptr()) as *const u8), ((b"dp_peer_set_local_link_id\0".as_ptr()) as *const u8), (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8), txrx_peer, (((*(peer)).local_link_id) as i32));
}

// source line 2789
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_setup_wifi3(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut peer_mac: *mut u8, mut setup_info: *mut cdp_peer_setup_info) -> u32 {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut hash_based: bool = false;
    let mut reo_dest: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut mld_peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut vdev_opmode: u32 = 0 as u32;
    let mut lmac_peer_id_msb: u8 = 0 as u8;
    '__lbl_fail: {
        soc = ((soc_hdl) as *mut dp_soc);
        hash_based = ((0 as i32)) != 0;
        status = (0 as u32);
        vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
        peer = dp_peer_find_hash_find(soc, peer_mac, (0 as i32), vdev_id, (((7 as i32)) as u32));
        mld_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
        lmac_peer_id_msb = (0 as u8);
        if (!(!(peer).is_null())) {
            return (((16 as i32)) as u32);
        }
        if !(setup_info).is_null() {
            qdf_mem_copy((((((((((&raw mut (((*(peer)).setup_info).mld_mac_addr).raw)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((*(setup_info)).mld_peer_mac) as *const core::ffi::c_void), (((6 as i32)) as u32));
            dp_peer_setup_info::__bf_set_is_first_link((((&raw mut (*(peer)).setup_info)) as *mut dp_peer_setup_info), cdp_peer_setup_info::__bf_get_is_first_link(((setup_info) as *const cdp_peer_setup_info)));
            dp_peer_setup_info::__bf_set_is_primary_link((((&raw mut (*(peer)).setup_info)) as *mut dp_peer_setup_info), cdp_peer_setup_info::__bf_get_is_primary_link(((setup_info) as *const cdp_peer_setup_info)));
            ((*(peer)).setup_info).primary_umac_id = (*(setup_info)).primary_umac_id;
            ((*(peer)).setup_info).num_links = (*(setup_info)).num_links;
            ((*(peer)).setup_info).is_bridge_peer = (*(setup_info)).is_bridge_peer;
        }
        vdev = (*(peer)).vdev;
        if (!(!(vdev).is_null())) {
            status = (((16 as i32)) as u32);
            break '__lbl_fail;
        }
        vdev_opmode = (*(vdev)).opmode;
        pdev = (*(vdev)).pdev;
        dp_peer_setup_get_reo_hash(vdev, setup_info, (((&raw mut (reo_dest))) as *mut u32), (((&raw mut (hash_based))) as *mut bool), (((&raw mut (lmac_peer_id_msb))) as *mut u8));
        dp_cfg_event_record_peer_setup_evt(soc, (((6 as i32)) as u32), peer, vdev, (*(vdev)).vdev_id, setup_info);
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: pdev: %d vdev :%d opmode:%u peer %pK (%pM) hash-based-steering:%d default-reo_dest:%u\0".as_ptr()) as *const u8), ((b"dp_peer_setup_wifi3\0".as_ptr()) as *const u8), (((*(pdev)).pdev_id) as i32), (((*(vdev)).vdev_id) as i32), (*(vdev)).opmode, peer, (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8), ((hash_based) as i32), reo_dest);
        if (!((((*(peer)).peer_type) == ((((2 as i32)) as u32))))) {
            dp_monitor_peer_tx_init(pdev, peer);
        }
        if (!(!(setup_info).is_null())) {
            if ((dp_peer_legacy_setup(soc, peer)) != ((0 as u32))) {
                status = (((1 as i32)) as u32);
                break '__lbl_fail;
            }
        }
        if (((((dp_peer::__bf_get_bss_peer(((peer) as *const dp_peer))) as i32)) != 0) && ((((*(vdev)).opmode) == ((((1 as i32)) as u32))))) {
            status = (((16 as i32)) as u32);
            break '__lbl_fail;
        }
        if ((*(((*(soc)).cdp_soc).ol_ops)).peer_set_default_routing).is_some() {
            (((*(((*(soc)).cdp_soc).ol_ops)).peer_set_default_routing).unwrap_unchecked())((*(soc)).ctrl_psoc, (*((*((*(peer)).vdev)).pdev)).pdev_id, (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8), (*((*(peer)).vdev)).vdev_id, hash_based, ((reo_dest) as u8), lmac_peer_id_msb);
        }
        qdf_atomic_set((((&raw mut (*(peer)).is_default_route_set)) as *mut atomic_t), (1 as i32));
        status = dp_peer_mlo_setup(soc, peer, (*(vdev)).vdev_id, setup_info);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((129 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: peer mlo setup failed for link mac : %pMMLD Mac : %pM\0".as_ptr()) as *const u8), ((b"dp_peer_setup_wifi3\0".as_ptr()) as *const u8), (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8), (*(setup_info)).mld_peer_mac);
            status = (((16 as i32)) as u32);
            dp_peer_mlo_setup_err_assert();
            break '__lbl_fail;
        }
        if ((vdev_opmode) != ((((4 as i32)) as u32))) {
            if (((((hal_reo_shared_qaddr_is_enable((*(soc)).hal_soc)) as i32)) != 0) && ((((((*(peer)).peer_type) == ((((1 as i32)) as u32)))) && (!((*(peer)).mld_peer).is_null())))) {
                if ((!(setup_info).is_null()) && ((((cdp_peer_setup_info::__bf_get_is_first_link(((setup_info) as *const cdp_peer_setup_info))) as i32)) != 0)) {
                    mld_peer = (*(peer)).mld_peer;
                    if !(mld_peer).is_null() {
                        dp_peer_rx_init(pdev, mld_peer);
                    } else {
                        qdf_trace_msg((((129 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLD peer null. Primary link peer:%pK\0".as_ptr()) as *const u8), ((b"dp_peer_setup_wifi3\0".as_ptr()) as *const u8), peer);
                    }
                }
            } else {
                dp_peer_rx_init_wrapper(pdev, peer, setup_info);
            }
        }
        dp_peer_set_local_link_id(peer);
        if (!((((*(peer)).peer_type) == ((((2 as i32)) as u32))))) {
            dp_peer_ppdu_delayed_ba_init(peer);
        }
    } // label: fail
    dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    return status;
    0 as u32
}

// source line 2923
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_set_ba_aging_timeout(mut txrx_soc: *mut cdp_soc_t, mut ac: u8, mut value: u32) {
    let mut soc: *mut dp_soc = ((txrx_soc) as *mut dp_soc);
    hal_set_ba_aging_timeout((*(soc)).hal_soc, ac, value);
}

// source line 2939
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_get_ba_aging_timeout(mut txrx_soc: *mut cdp_soc_t, mut ac: u8, mut value: *mut u32) {
    let mut soc: *mut dp_soc = ((txrx_soc) as *mut dp_soc);
    hal_get_ba_aging_timeout((*(soc)).hal_soc, ac, value);
}

// source line 2956
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_set_pdev_reo_dest(mut txrx_soc: *mut cdp_soc_t, mut pdev_id: u8, mut val: u32) -> u32 {
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(((txrx_soc) as *mut dp_soc), pdev_id);
    if !(pdev).is_null() {
        (*(pdev)).reo_dest = val;
        return (0 as u32);
    }
    return (((16 as i32)) as u32);
}

// source line 2979
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_get_pdev_reo_dest(mut txrx_soc: *mut cdp_soc_t, mut pdev_id: u8) -> u32 {
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(((txrx_soc) as *mut dp_soc), pdev_id);
    if !(pdev).is_null() {
        return (*(pdev)).reo_dest;
    } else {
        return (0 as u32);
    }
    0 as u32
}

// source line 2991
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_bar_stats_cb(mut soc: *mut dp_soc, mut cb_ctxt: *mut core::ffi::c_void, mut reo_status: *mut hal_reo_status) {
    let mut pdev: *mut dp_pdev = ((cb_ctxt) as *mut dp_pdev);
    let mut queue_status: *mut hal_reo_queue_status = (((&raw mut (*(reo_status)).queue_status)) as *mut hal_reo_queue_status);
    if (!(dp_check_pdev_exists(soc, pdev))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev doesn't exist\0".as_ptr()) as *const u8), ((b"dp_rx_bar_stats_cb\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    if (!((qdf_atomic_read((((&raw mut (*(soc)).cmn_init_done)) as *mut atomic_t))) != 0)) {
        return;
    }
    if ((((*(queue_status)).header).status) != ((0 as u32))) {
        DP_PRINT_STATS(((b"REO stats failure %d\0".as_ptr()) as *const u8), ((*(queue_status)).header).status);
        qdf_atomic_set((((&raw mut (*(pdev)).stats_cmd_complete)) as *mut atomic_t), (1 as i32));
        return;
    }
    { let __lp = ((&raw mut (((*(pdev)).stats).rx).bar_recv_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(queue_status)).bar_rcvd_cnt) as u32)); *__lp = __nv; __nv };
    qdf_atomic_set((((&raw mut (*(pdev)).stats_cmd_complete)) as *mut atomic_t), (1 as i32));
}

// source line 3024
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_dump_wbm_idle_hptp(mut soc: *mut dp_soc, mut pdev: *mut dp_pdev) {
    let mut hw_head: u32 = 0 as u32;
    let mut hw_tail: u32 = 0 as u32;
    let mut srng: *mut dp_srng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_srng);
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: soc is NULL\0".as_ptr()) as *const u8), ((b"dp_dump_wbm_idle_hptp\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"dp_dump_wbm_idle_hptp\0".as_ptr()) as *const u8));
        return;
    }
    srng = (((&raw mut (*((*(pdev)).soc)).wbm_idle_link_ring)) as *mut dp_srng);
    if (!(!(srng).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wbm_idle_link_ring srng is NULL\0".as_ptr()) as *const u8), ((b"dp_dump_wbm_idle_hptp\0".as_ptr()) as *const u8));
        return;
    }
    hal_get_hw_hptp((*(soc)).hal_soc, (*(srng)).hal_srng, (((&raw mut (hw_head))) as *mut u32), (((&raw mut (hw_tail))) as *mut u32), (((11 as i32)) as u8));
    __qdf_trace_noop((((69 as i32)) as u32), ((b"WBM_IDLE_LINK: HW hp: %d, HW tp: %d\0".as_ptr()) as *const u8), hw_head, hw_tail);
}

// source line 3054
unsafe extern "C" fn dp_update_soft_irq_limits(mut soc: *mut dp_soc, mut tx_limit: u32, mut rx_limit: u32) {
    (*((*(soc)).wlan_cfg_ctx)).tx_comp_loop_pkt_limit = tx_limit;
    (*((*(soc)).wlan_cfg_ctx)).rx_reap_loop_pkt_limit = rx_limit;
}

// source line 3081
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_display_srng_info(mut soc_hdl: *mut cdp_soc_t) -> bool {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut hal_soc: *mut hal_soc_handle = (*(soc)).hal_soc;
    let mut hp: u32 = 0 as u32;
    let mut tp: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut ret: bool = ((1 as i32)) != 0;
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: SRNG HP-TP data:\0".as_ptr()) as *const u8), ((b"dp_display_srng_info\0".as_ptr()) as *const u8));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(soc)).num_tcl_data_rings) as u32)))) { break '__kf_loop_1; }
            hal_get_sw_hptp(((hal_soc) as *mut core::ffi::c_void), ((*((((&raw mut (*(soc)).tcl_data_ring)) as *mut dp_srng)).wrapping_offset((i) as isize))).hal_srng, (((&raw mut (tp))) as *mut u32), (((&raw mut (hp))) as *mut u32));
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: TCL DATA ring[%d]: hp=0x%x, tp=0x%x\0".as_ptr()) as *const u8), ((b"dp_display_srng_info\0".as_ptr()) as *const u8), i, hp, tp);
            if ((wlan_cfg_get_wbm_ring_num_for_index((*(soc)).wlan_cfg_ctx, ((i) as i32))) == ((15 as i32))) {
                continue '__kf_loop_1;
            }
            hal_get_sw_hptp(((hal_soc) as *mut core::ffi::c_void), ((*((((&raw mut (*(soc)).tx_comp_ring)) as *mut dp_srng)).wrapping_offset((i) as isize))).hal_srng, (((&raw mut (tp))) as *mut u32), (((&raw mut (hp))) as *mut u32));
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: TX comp ring[%d]: hp=0x%x, tp=0x%x\0".as_ptr()) as *const u8), ((b"dp_display_srng_info\0".as_ptr()) as *const u8), i, hp, tp);
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(soc)).num_reo_dest_rings) as u32)))) { break '__kf_loop_2; }
            hal_get_sw_hptp(((hal_soc) as *mut core::ffi::c_void), ((*((((&raw mut (*(soc)).reo_dest_ring)) as *mut dp_srng)).wrapping_offset((i) as isize))).hal_srng, (((&raw mut (tp))) as *mut u32), (((&raw mut (hp))) as *mut u32));
            if ((hp) != (tp)) {
                ret = ((0 as i32)) != 0;
            }
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: REO DST ring[%d]: hp=0x%x, tp=0x%x\0".as_ptr()) as *const u8), ((b"dp_display_srng_info\0".as_ptr()) as *const u8), i, hp, tp);
        }
    }
    hal_get_sw_hptp(((hal_soc) as *mut core::ffi::c_void), ((*(soc)).reo_exception_ring).hal_srng, (((&raw mut (tp))) as *mut u32), (((&raw mut (hp))) as *mut u32));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: REO exception ring: hp=0x%x, tp=0x%x\0".as_ptr()) as *const u8), ((b"dp_display_srng_info\0".as_ptr()) as *const u8), hp, tp);
    hal_get_sw_hptp(((hal_soc) as *mut core::ffi::c_void), ((*(soc)).rx_rel_ring).hal_srng, (((&raw mut (tp))) as *mut u32), (((&raw mut (hp))) as *mut u32));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: WBM RX release ring: hp=0x%x, tp=0x%x\0".as_ptr()) as *const u8), ((b"dp_display_srng_info\0".as_ptr()) as *const u8), hp, tp);
    hal_get_sw_hptp(((hal_soc) as *mut core::ffi::c_void), ((*(soc)).wbm_desc_rel_ring).hal_srng, (((&raw mut (tp))) as *mut u32), (((&raw mut (hp))) as *mut u32));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: WBM desc release ring: hp=0x%x, tp=0x%x\0".as_ptr()) as *const u8), ((b"dp_display_srng_info\0".as_ptr()) as *const u8), hp, tp);
    return ret;
}

// source line 3133
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_set_pdev_pcp_tid_map_wifi3(mut psoc: *mut cdp_soc_t, mut pdev_id: u8, mut pcp: u8, mut tid: u8) -> u32 {
    let mut soc: *mut dp_soc = ((psoc) as *mut dp_soc);
    (*((((&raw mut (*(soc)).pcp_tid_map)) as *mut u8)).wrapping_offset((pcp) as isize)) = tid;
    hal_tx_update_pcp_tid_map((*(soc)).hal_soc, pcp, tid);
    return (0 as u32);
}

// source line 3154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_set_vdev_pcp_tid_map_wifi3(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut pcp: u8, mut tid: u8) -> u32 {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut vdev: *mut dp_vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((7 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(vdev)).pcp_tid_map)) as *mut u8)).wrapping_offset((pcp) as isize)) = tid;
    dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
    return (0 as u32);
}

// source line 3172
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_drain_txrx(mut soc_handle: *mut cdp_soc_t, mut rx_only: u8) -> u32 {
    let mut soc: *mut dp_soc = ((soc_handle) as *mut dp_soc);
    let mut cur_tx_limit: u32 = 0 as u32;
    let mut cur_rx_limit: u32 = 0 as u32;
    let mut budget: u32 = (((65535 as i32)) as u32);
    let mut val: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut cpu: i32 = dp_srng_get_cpu();
    let mut status: u32 = (0 as u32);
    cur_tx_limit = (*((*(soc)).wlan_cfg_ctx)).tx_comp_loop_pkt_limit;
    cur_rx_limit = (*((*(soc)).wlan_cfg_ctx)).rx_reap_loop_pkt_limit;
    dp_update_soft_irq_limits(soc, budget, budget);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (wlan_cfg_get_num_contexts((*(soc)).wlan_cfg_ctx)))) { break '__kf_loop_1; }
            if (((((rx_only) as i32)) != 0) && ((((!((((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).rx_ring_mask) != 0))) && ((!((((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).rx_err_ring_mask) != 0)))))) {
                continue '__kf_loop_1;
            }
            ((((*(soc)).arch_ops).dp_service_srngs).unwrap_unchecked())((((((((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))) as *mut dp_intr)) as *mut core::ffi::c_void), budget, cpu);
        }
    }
    dp_update_soft_irq_limits(soc, cur_tx_limit, cur_rx_limit);
    status = hif_try_complete_dp_tasks((*(soc)).hif_handle);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to complete DP tasks\0".as_ptr()) as *const u8), ((b"dp_drain_txrx\0".as_ptr()) as *const u8));
        return status;
    }
    val = hal_read32_mb((((*(soc)).hal_soc) as *mut hal_soc), (0 as u32));
    __qdf_trace_noop((((69 as i32)) as u32), ((b"Register value at offset 0: %u\0".as_ptr()) as *const u8), val);
    return status;
}

// source line 3228
unsafe extern "C" fn dp_flush_ring_hptp(mut soc: *mut dp_soc, mut hal_srng: *mut hal_ring_handle) {
    if ((!(hal_srng).is_null()) && ((hal_srng_get_clear_event(hal_srng, (((1 as u64)) as i32))) != 0)) {
        hal_srng_access_start((*(soc)).hal_soc, hal_srng);
        hal_srng_access_end((((*(soc)).hal_soc) as *mut core::ffi::c_void), hal_srng);
        hal_srng_set_flush_last_ts(hal_srng);
        __qdf_trace_noop((((69 as i32)) as u32), ((b"flushed\0".as_ptr()) as *const u8));
    }
}

// source line 3243
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_update_ring_hptp(mut soc: *mut dp_soc, mut force_flush_tx: bool) {
    let mut i: u8 = 0 as u8;
    if force_flush_tx {
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((((*(soc)).num_tcl_data_rings) as i32)))) { break '__kf_loop_1; }
                hal_srng_set_event(((*((((&raw mut (*(soc)).tcl_data_ring)) as *mut dp_srng)).wrapping_offset((i) as isize))).hal_srng, (((1 as u64)) as i32));
                dp_flush_ring_hptp(soc, ((*((((&raw mut (*(soc)).tcl_data_ring)) as *mut dp_srng)).wrapping_offset((i) as isize))).hal_srng);
            }
        }
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(soc)).num_tcl_data_rings) as i32)))) { break '__kf_loop_2; }
            dp_flush_ring_hptp(soc, ((*((((&raw mut (*(soc)).tcl_data_ring)) as *mut dp_srng)).wrapping_offset((i) as isize))).hal_srng);
        }
    }
    dp_flush_ring_hptp(soc, ((*(soc)).reo_cmd_ring).hal_srng);
}

// source line 3272
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_flush_tcl_ring(mut pdev: *mut dp_pdev, mut ring_id: i32) -> i32 {
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut hal_ring_hdl: *mut hal_ring_handle = ((*((((&raw mut (*(soc)).tcl_data_ring)) as *mut dp_srng)).wrapping_offset((ring_id) as isize))).hal_srng;
    let mut ret: i32 = hal_srng_try_access_start((*(soc)).hal_soc, hal_ring_hdl);
    if (ret) != 0 {
        return ret;
    }
    ret = ((hif_rtpm_get((0 as u8), (((4 as i32)) as u32))) as i32);
    if (ret) != 0 {
        hal_srng_access_end_reap((((*(soc)).hal_soc) as *mut core::ffi::c_void), hal_ring_hdl);
        hal_srng_set_event(hal_ring_hdl, (((1 as u64)) as i32));
        hal_srng_inc_flush_cnt(hal_ring_hdl);
        return ret;
    }
    hal_srng_access_end((((*(soc)).hal_soc) as *mut core::ffi::c_void), hal_ring_hdl);
    hif_rtpm_put((((4 as i32)) as u8), (((4 as i32)) as u32));
    return ret;
}

// source line 3315
unsafe extern "C" fn dp_rx_hw_stats_cb(mut soc: *mut dp_soc, mut cb_ctxt: *mut core::ffi::c_void, mut reo_status: *mut hal_reo_status) {
    let mut queue_status: *mut hal_reo_queue_status = (((&raw mut (*(reo_status)).queue_status)) as *mut hal_reo_queue_status);
    let mut is_query_timeout: bool = false;
    qdf_spin_lock_bh((((&raw mut (*(soc)).rx_hw_stats_lock)) as *mut qdf_spinlock), ((b"dp_rx_hw_stats_cb\0".as_ptr()) as *const u8));
    is_query_timeout = (*((*(soc)).rx_hw_stats)).is_query_timeout;
    if (qdf_atomic_dec_and_test((((&raw mut (*((*(soc)).rx_hw_stats)).pending_tid_stats_cnt)) as *mut atomic_t))) != 0 {
        if (!(is_query_timeout)) {
            qdf_event_set((((&raw mut (*(soc)).rx_hw_stats_event)) as *mut qdf_evt));
            (*(soc)).is_last_stats_ctx_init = ((0 as i32)) != 0;
        }
        __qdf_mem_free((((*(soc)).rx_hw_stats) as *mut core::ffi::c_void));
        (*(soc)).rx_hw_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_req_rx_hw_stats_t);
    }
    if ((((*(queue_status)).header).status) != ((0 as u32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: REO stats failure %d\0".as_ptr()) as *const u8), ((b"dp_rx_hw_stats_cb\0".as_ptr()) as *const u8), ((*(queue_status)).header).status);
        qdf_spin_unlock_bh((((&raw mut (*(soc)).rx_hw_stats_lock)) as *mut qdf_spinlock));
        return;
    }
    if (!(is_query_timeout)) {
        { let __lp = ((&raw mut ((*(soc)).ext_stats).rx_mpdu_received)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(queue_status)).mpdu_frms_cnt); *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*(soc)).ext_stats).rx_mpdu_missed)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(queue_status)).hole_cnt) as u32)); *__lp = __nv; __nv };
    }
    qdf_spin_unlock_bh((((&raw mut (*(soc)).rx_hw_stats_lock)) as *mut qdf_spinlock));
}

// source line 3358
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_request_rx_hw_stats(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8) -> u32 {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut status: u32 = 0 as u32;
    let mut rx_stats_sent_cnt: i32 = 0 as i32;
    let mut last_rx_mpdu_received: u32 = 0 as u32;
    let mut last_rx_mpdu_missed: u32 = 0 as u32;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    '__lbl_out: {
        soc = ((soc_hdl) as *mut dp_soc);
        vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((7 as i32)) as u32));
        peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
        rx_stats_sent_cnt = (0 as i32);
        if !((*(soc)).rx_hw_stats).is_null() {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Stats already requested\0".as_ptr()) as *const u8), ((b"dp_request_rx_hw_stats\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            status = (((6 as i32)) as u32);
            break '__lbl_out;
        }
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null for vdev_id: %u\0".as_ptr()) as *const u8), ((b"dp_request_rx_hw_stats\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            status = (((4 as i32)) as u32);
            break '__lbl_out;
        }
        peer = dp_vdev_bss_peer_ref_n_get(soc, vdev, (((7 as i32)) as u32));
        if (!(!(peer).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer is NULL\0".as_ptr()) as *const u8), ((b"dp_request_rx_hw_stats\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_out;
        }
        (*(soc)).rx_hw_stats = ((__qdf_mem_malloc((8u64), ((b"dp_request_rx_hw_stats\0".as_ptr()) as *const u8), (((3389 as i32)) as u32))) as *mut dp_req_rx_hw_stats_t);
        if (!(!((*(soc)).rx_hw_stats).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: malloc failed for hw stats structure\0".as_ptr()) as *const u8), ((b"dp_request_rx_hw_stats\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_out;
        }
        qdf_event_reset((((&raw mut (*(soc)).rx_hw_stats_event)) as *mut qdf_evt));
        qdf_spin_lock_bh((((&raw mut (*(soc)).rx_hw_stats_lock)) as *mut qdf_spinlock), ((b"dp_request_rx_hw_stats\0".as_ptr()) as *const u8));
        last_rx_mpdu_received = ((*(soc)).ext_stats).rx_mpdu_received;
        last_rx_mpdu_missed = ((*(soc)).ext_stats).rx_mpdu_missed;
        ((*(soc)).ext_stats).rx_mpdu_received = (0 as u32);
        ((*(soc)).ext_stats).rx_mpdu_missed = (0 as u32);
        __qdf_trace_noop((((69 as i32)) as u32), ((b"HW stats query start\0".as_ptr()) as *const u8));
        rx_stats_sent_cnt = dp_peer_rxtid_stats(peer, Some(dp_rx_hw_stats_cb), (((*(soc)).rx_hw_stats) as *mut core::ffi::c_void));
        if (!((rx_stats_sent_cnt) != 0)) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no tid stats sent successfully\0".as_ptr()) as *const u8), ((b"dp_request_rx_hw_stats\0".as_ptr()) as *const u8));
            __qdf_mem_free((((*(soc)).rx_hw_stats) as *mut core::ffi::c_void));
            (*(soc)).rx_hw_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_req_rx_hw_stats_t);
            qdf_spin_unlock_bh((((&raw mut (*(soc)).rx_hw_stats_lock)) as *mut qdf_spinlock));
            status = (((4 as i32)) as u32);
            break '__lbl_out;
        }
        qdf_atomic_set((((&raw mut (*((*(soc)).rx_hw_stats)).pending_tid_stats_cnt)) as *mut atomic_t), rx_stats_sent_cnt);
        (*((*(soc)).rx_hw_stats)).is_query_timeout = ((0 as i32)) != 0;
        (*(soc)).is_last_stats_ctx_init = ((1 as i32)) != 0;
        qdf_spin_unlock_bh((((&raw mut (*(soc)).rx_hw_stats_lock)) as *mut qdf_spinlock));
        status = qdf_wait_single_event((((&raw mut (*(soc)).rx_hw_stats_event)) as *mut qdf_evt), (((100 as i32)) as u32));
        __qdf_trace_noop((((69 as i32)) as u32), ((b"HW stats query end with %d\0".as_ptr()) as *const u8), rx_stats_sent_cnt);
        qdf_spin_lock_bh((((&raw mut (*(soc)).rx_hw_stats_lock)) as *mut qdf_spinlock), ((b"dp_request_rx_hw_stats\0".as_ptr()) as *const u8));
        if ((status) != ((0 as u32))) {
            if !((*(soc)).rx_hw_stats).is_null() {
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: partial rx hw stats event collected with %d\0".as_ptr()) as *const u8), ((b"dp_request_rx_hw_stats\0".as_ptr()) as *const u8), qdf_atomic_read((((&raw mut (*((*(soc)).rx_hw_stats)).pending_tid_stats_cnt)) as *mut atomic_t)));
                if (*(soc)).is_last_stats_ctx_init {
                    (*((*(soc)).rx_hw_stats)).is_query_timeout = ((1 as i32)) != 0;
                }
            }
            ((*(soc)).ext_stats).rx_mpdu_received = last_rx_mpdu_received;
            ((*(soc)).ext_stats).rx_mpdu_missed = last_rx_mpdu_missed;
            {
                if core::hint::likely(!(soc).is_null()) {
                    { let __lp = ((&raw mut (((*(soc)).stats).rx).rx_hw_stats_timeout)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
        }
        qdf_spin_unlock_bh((((&raw mut (*(soc)).rx_hw_stats_lock)) as *mut qdf_spinlock));
    } // label: out
    if !(peer).is_null() {
        dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    }
    if !(vdev).is_null() {
        dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
    }
    {
        if core::hint::likely(!(soc).is_null()) {
            { let __lp = ((&raw mut (((*(soc)).stats).rx).rx_hw_stats_requested)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
        }
    }
    return status;
    0 as u32
}

// source line 3463
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_reset_rx_hw_ext_stats(mut soc_hdl: *mut cdp_soc_t) {
    let mut soc: *mut dp_soc = ((soc_hdl) as *mut dp_soc);
    ((*(soc)).ext_stats).rx_mpdu_received = (0 as u32);
    ((*(soc)).ext_stats).rx_mpdu_missed = (0 as u32);
}

// source line 3472
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_get_tx_rings_grp_bitmap(mut soc_hdl: *mut cdp_soc_t) -> u32 {
    let mut soc: *mut dp_soc = ((soc_hdl) as *mut dp_soc);
    return (*((*(soc)).wlan_cfg_ctx)).tx_rings_grp_bitmap;
}

// source line 3479
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_soc_set_txrx_ring_map(mut soc: *mut dp_soc) {
    let mut i: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((18 as i32)) as u32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(soc)).tx_ring_map)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((((((&raw mut (dp_cpu_ring_map))) as *mut [u8; 18])).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset((i) as isize));
        }
    }
}

// source line 3490
unsafe extern "C" fn dp_soc_cfg_dump(mut soc: *mut dp_soc, mut target_type: u32) {
    qdf_trace_msg((((124 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: DP soc Dump for Target = %d\0".as_ptr()) as *const u8), ((b"dp_soc_cfg_dump\0".as_ptr()) as *const u8), target_type);
    qdf_trace_msg((((124 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: ast_override_support = %d da_war_enabled = %d\0".as_ptr()) as *const u8), ((b"dp_soc_cfg_dump\0".as_ptr()) as *const u8), (((*(soc)).ast_override_support) as i32), (((*(soc)).da_war_enabled) as i32));
    wlan_cfg_dp_soc_ctx_dump((*(soc)).wlan_cfg_ctx);
}

// source line 3508
#[inline(always)]
unsafe extern "C" fn dp_set_num_rxdma_dst_ring(mut soc: *mut dp_soc) {
    (*((*(soc)).wlan_cfg_ctx)).num_rxdma_dst_rings_per_pdev = (((1 as i32)) as u8);
}

// source line 3519
unsafe extern "C" fn dp_soc_cfg_init(mut soc: *mut dp_soc) {
    let mut target_type: u32 = hal_get_target_type((*(soc)).hal_soc);
    match ((target_type) as i128) {
        21 => '__kf_sw_1: {
            wlan_cfg_set_reo_dst_ring_size((*(soc)).wlan_cfg_ctx, (1024 as i32));
            (*(soc)).ast_override_support = ((1 as i32)) != 0;
            (*(soc)).da_war_enabled = (0 as u8);
            break '__kf_sw_1;
        },
        23 | 27 | 28 => '__kf_sw_1: {
            wlan_cfg_set_reo_dst_ring_size((*(soc)).wlan_cfg_ctx, (1024 as i32));
            wlan_cfg_set_raw_mode_war((*(soc)).wlan_cfg_ctx, ((1 as i32)) != 0);
            (*(soc)).ast_override_support = ((1 as i32)) != 0;
            if ((((*(((*(soc)).cdp_soc).ol_ops)).get_con_mode).is_some()) && ((((((*(((*(soc)).cdp_soc).ol_ops)).get_con_mode).unwrap_unchecked())()) == ((((4 as i32)) as u32))))) {
                let mut int_ctx: i32 = 0 as i32;
                {
                    int_ctx = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = int_ctx; let __nv = (__old).wrapping_add(1); int_ctx = __nv; __old }; }
                        if !(((int_ctx) < ((18 as i32)))) { break '__kf_loop_2; }
                        (*((((&raw mut (*((*(soc)).wlan_cfg_ctx)).int_rx_ring_mask)) as *mut u8)).wrapping_offset((int_ctx) as isize)) = (0 as u8);
                        (*((((&raw mut (*((*(soc)).wlan_cfg_ctx)).int_rxdma2host_ring_mask)) as *mut u8)).wrapping_offset((int_ctx) as isize)) = (0 as u8);
                    }
                }
            }
            (*((*(soc)).wlan_cfg_ctx)).rxdma1_enable = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
        31 | 34 | 37 | 40 | 42 => '__kf_sw_1: {
            (*(soc)).ast_override_support = ((1 as i32)) != 0;
            (*(soc)).per_tid_basize_max_tid = (((8 as i32)) as u8);
            if ((((*(((*(soc)).cdp_soc).ol_ops)).get_con_mode).is_some()) && ((((((*(((*(soc)).cdp_soc).ol_ops)).get_con_mode).unwrap_unchecked())()) == ((((4 as i32)) as u32))))) {
                let mut int_ctx: i32 = 0 as i32;
                {
                    int_ctx = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = int_ctx; let __nv = (__old).wrapping_add(1); int_ctx = __nv; __old }; }
                        if !(((int_ctx) < ((18 as i32)))) { break '__kf_loop_3; }
                        (*((((&raw mut (*((*(soc)).wlan_cfg_ctx)).int_rx_ring_mask)) as *mut u8)).wrapping_offset((int_ctx) as isize)) = (0 as u8);
                        if dp_is_monitor_mode_using_poll(soc) {
                            (*((((&raw mut (*((*(soc)).wlan_cfg_ctx)).int_rxdma2host_ring_mask)) as *mut u8)).wrapping_offset((int_ctx) as isize)) = (0 as u8);
                        }
                    }
                }
            }
            (*((*(soc)).wlan_cfg_ctx)).rxdma1_enable = ((0 as i32)) != 0;
            dp_set_num_rxdma_dst_ring(soc);
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            wlan_cfg_set_raw_mode_war((*(soc)).wlan_cfg_ctx, ((1 as i32)) != 0);
            (*(soc)).da_war_enabled = (((1 as i32)) as u8);
            (*(soc)).is_rx_fse_full_cache_invalidate_war_enabled = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        24 | 25 | 33 => '__kf_sw_1: {
            wlan_cfg_set_raw_mode_war((*(soc)).wlan_cfg_ctx, ((0 as i32)) != 0);
            (*(soc)).ast_override_support = ((1 as i32)) != 0;
            (*(soc)).per_tid_basize_max_tid = (((8 as i32)) as u8);
            (*(soc)).num_hw_dscp_tid_map = (((48 as i32)) as u8);
            (*(soc)).da_war_enabled = (0 as u8);
            (*(soc)).is_rx_fse_full_cache_invalidate_war_enabled = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        26 => '__kf_sw_1: {
            (*(soc)).ast_override_support = ((1 as i32)) != 0;
            (*(soc)).da_war_enabled = (0 as u8);
            wlan_cfg_set_raw_mode_war((*(soc)).wlan_cfg_ctx, ((0 as i32)) != 0);
            (*(soc)).per_tid_basize_max_tid = (((8 as i32)) as u8);
            (*(soc)).num_hw_dscp_tid_map = (((48 as i32)) as u8);
            (*(soc)).lmac_polled_mode = (0 as u8);
            (*(soc)).wbm_release_desc_rx_sg_support = ((1 as i32)) != 0;
            (*(soc)).is_rx_fse_full_cache_invalidate_war_enabled = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        29 | 30 | 36 => '__kf_sw_1: {
            (*(soc)).ast_override_support = ((1 as i32)) != 0;
            (*(soc)).da_war_enabled = (0 as u8);
            wlan_cfg_set_raw_mode_war((*(soc)).wlan_cfg_ctx, ((0 as i32)) != 0);
            (*(soc)).per_tid_basize_max_tid = (((8 as i32)) as u8);
            (*(soc)).num_hw_dscp_tid_map = (((32 as i32)) as u8);
            (*(soc)).disable_mac1_intr = ((1 as i32)) != 0;
            (*(soc)).disable_mac2_intr = ((1 as i32)) != 0;
            (*(soc)).wbm_release_desc_rx_sg_support = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        32 => '__kf_sw_1: {
            dp_soc::__bf_set_umac_reset_supported(((soc) as *mut dp_soc), (((1 as i32)) as u8));
            (*(soc)).ast_override_support = ((1 as i32)) != 0;
            (*(soc)).da_war_enabled = (0 as u8);
            wlan_cfg_set_raw_mode_war((*(soc)).wlan_cfg_ctx, ((0 as i32)) != 0);
            (*(soc)).per_tid_basize_max_tid = (((8 as i32)) as u8);
            (*(soc)).wbm_release_desc_rx_sg_support = ((1 as i32)) != 0;
            dp_soc::__bf_set_rxdma2sw_rings_not_supported(((soc) as *mut dp_soc), (((1 as i32)) as u8));
            dp_soc::__bf_set_wbm_sg_last_msdu_war(((soc) as *mut dp_soc), (((1 as i32)) as u8));
            (*(soc)).ast_offload_support = ((0 as i32)) != 0;
            dp_soc::__bf_set_mec_fw_offload(((soc) as *mut dp_soc), (0 as u8));
            (*(soc)).num_hw_dscp_tid_map = (((48 as i32)) as u8);
            wlan_cfg_set_txmon_hw_support((*(soc)).wlan_cfg_ctx, ((1 as i32)) != 0);
            (*(soc)).host_ast_db_enable = (*(cfg_psoc_get_values((((*(soc)).ctrl_psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_HOST_AST_DB_ENABLE_internal;
            ((*(soc)).features).wds_ext_ast_override_enable = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        35 | 41 | 39 => '__kf_sw_1: {
            dp_soc::__bf_set_umac_reset_supported(((soc) as *mut dp_soc), (((1 as i32)) as u8));
            (*(soc)).ast_override_support = ((1 as i32)) != 0;
            (*(soc)).da_war_enabled = (0 as u8);
            wlan_cfg_set_raw_mode_war((*(soc)).wlan_cfg_ctx, ((0 as i32)) != 0);
            (*(soc)).per_tid_basize_max_tid = (((8 as i32)) as u8);
            (*(soc)).wbm_release_desc_rx_sg_support = ((1 as i32)) != 0;
            dp_soc::__bf_set_rxdma2sw_rings_not_supported(((soc) as *mut dp_soc), (((1 as i32)) as u8));
            dp_soc::__bf_set_wbm_sg_last_msdu_war(((soc) as *mut dp_soc), (((1 as i32)) as u8));
            (*(soc)).ast_offload_support = ((0 as i32)) != 0;
            dp_soc::__bf_set_mec_fw_offload(((soc) as *mut dp_soc), (0 as u8));
            (*(soc)).num_hw_dscp_tid_map = (((24 as i32)) as u8);
            wlan_cfg_set_txmon_hw_support((*(soc)).wlan_cfg_ctx, ((1 as i32)) != 0);
            (*(soc)).host_ast_db_enable = (*(cfg_psoc_get_values((((*(soc)).ctrl_psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_HOST_AST_DB_ENABLE_internal;
            ((*(soc)).features).wds_ext_ast_override_enable = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s: Unknown tgt type %d\n\0".as_ptr()) as *const u8), ((b"dp_soc_cfg_init\0".as_ptr()) as *const u8), ((b"dp_soc_cfg_init\0".as_ptr()) as *const u8), target_type);
            {
                {
                    { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"0\0".as_ptr()) as *mut u8), ((b"dp_soc_cfg_init\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_rings_main.c\0".as_ptr()) as *mut u8), (3649 as i32)) };
                    dump_stack();
                    {
                        {
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
    }
    dp_soc_cfg_dump(soc, target_type);
}

// source line 3672
#[inline(always)]
unsafe extern "C" fn dp_soc_get_ap_mld_mode(mut soc: *mut dp_soc) {
    soc;
}

// source line 3693
#[inline(always)]
unsafe extern "C" fn dp_soc_hw_txrx_stats_init(mut soc: *mut dp_soc) {
    dp_soc::__bf_set_hw_txrx_stats_en(((soc) as *mut dp_soc), (0 as u8));
}

// source line 3710
#[inline(always)]
unsafe extern "C" fn dp_ipa_rx_desc_freelist_create(mut soc: *mut dp_soc) {
}

// source line 3723
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_soc_init(mut soc: *mut dp_soc, mut htc_handle: *mut opaque_htc_handle, mut hif_handle: *mut hif_opaque_softc) -> *mut core::ffi::c_void {
    let mut htt_soc: *mut htt_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut htt_soc);
    let mut is_monitor_mode: bool = false;
    let mut i: u8 = 0 as u8;
    let mut num_dp_msi: i32 = 0 as i32;
    let mut ppeds_attached: bool = false;
    let mut ret: i32 = 0 as i32;
    '__lbl_fail1: {
        '__lbl_fail2: {
            '__lbl_fail3: {
                '__lbl_fail4: {
                    '__lbl_fail5: {
                        '__lbl_fail6: {
                            '__lbl_fail7: {
                                '__lbl_fail8: {
                                    '__lbl_fail9: {
                                        htt_soc = (*(soc)).htt_handle;
                                        is_monitor_mode = ((0 as i32)) != 0;
                                        ppeds_attached = ((0 as i32)) != 0;
                                        htt_soc = htt_soc_attach(soc, htc_handle);
                                        if (!(!(htt_soc).is_null())) {
                                            break '__lbl_fail1;
                                        }
                                        (*(soc)).htt_handle = htt_soc;
                                        if ((htt_soc_htc_prealloc(htt_soc)) != ((0 as u32))) {
                                            break '__lbl_fail2;
                                        }
                                        htt_set_htc_handle(htt_soc, htc_handle);
                                        dp_soc_cfg_init(soc);
                                        dp_monitor_soc_cfg_init(soc);
                                        dp_rx_wbm_sg_list_reset(soc);
                                        dp_soc_peer_unmap_track_cookie_init(soc);
                                        dp_soc_set_interrupt_mode(soc);
                                        if ((((*(((*(soc)).cdp_soc).ol_ops)).get_con_mode).is_some()) && ((((((*(((*(soc)).cdp_soc).ol_ops)).get_con_mode).unwrap_unchecked())()) == ((((4 as i32)) as u32))))) {
                                            is_monitor_mode = ((1 as i32)) != 0;
                                            (*(soc)).curr_rx_pkt_tlv_size = (*(soc)).rx_mon_pkt_tlv_size;
                                        } else {
                                            (*(soc)).curr_rx_pkt_tlv_size = (*(soc)).rx_pkt_tlv_size;
                                        }
                                        num_dp_msi = dp_get_num_msi_available(soc, (((*(soc)).intr_mode) as i32));
                                        if ((num_dp_msi) < ((0 as i32))) {
                                            qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_interrupt assignment failed\0".as_ptr()) as *const u8), ((b"dp_soc_init\0".as_ptr()) as *const u8), soc);
                                            break '__lbl_fail3;
                                        }
                                        if (((*(soc)).arch_ops).ppeds_handle_attached).is_some() {
                                            ppeds_attached = ((((*(soc)).arch_ops).ppeds_handle_attached).unwrap_unchecked())(soc);
                                        }
                                        wlan_cfg_fill_interrupt_mask((*(soc)).wlan_cfg_ctx, num_dp_msi, (((*(soc)).intr_mode) as i32), is_monitor_mode, ppeds_attached, (dp_soc::__bf_get_umac_reset_supported(((soc) as *const dp_soc))) != 0);
                                        dp_soc_reset_ipa_vlan_intr_mask(soc);
                                        if (dp_hw_link_desc_ring_init(soc)) != 0 {
                                            qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_hw_link_desc_ring_init failed\0".as_ptr()) as *const u8), ((b"dp_soc_init\0".as_ptr()) as *const u8), soc);
                                            break '__lbl_fail3;
                                        }
                                        dp_link_desc_ring_replenish(soc, (4294967295 as u32), ((1 as i32)) != 0);
                                        if (dp_soc_srng_init(soc)) != 0 {
                                            qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_soc_srng_init failed\0".as_ptr()) as *const u8), ((b"dp_soc_init\0".as_ptr()) as *const u8), soc);
                                            break '__lbl_fail4;
                                        }
                                        if ((htt_soc_initialize((*(soc)).htt_handle, (*(soc)).ctrl_psoc, htt_get_htc_handle(htt_soc), (*(soc)).hal_soc, (*(soc)).osdev)) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
                                            break '__lbl_fail5;
                                        }
                                        {
                                            i = (0 as u8);
                                            let mut __kf_first_1: bool = true;
                                            '__kf_loop_1: loop {
                                                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                                if !(((((i) as i32)) < ((((*(soc)).num_tcl_data_rings) as i32)))) { break '__kf_loop_1; }
                                                hal_tx_init_data_ring((*(soc)).hal_soc, ((*((((&raw mut (*(soc)).tcl_data_ring)) as *mut dp_srng)).wrapping_offset((i) as isize))).hal_srng);
                                            }
                                        }
                                        if (dp_soc_tx_desc_sw_pools_init(soc)) != 0 {
                                            qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_tx_soc_attach failed\0".as_ptr()) as *const u8), ((b"dp_soc_init\0".as_ptr()) as *const u8), soc);
                                            break '__lbl_fail6;
                                        }
                                        if (((*(soc)).arch_ops).txrx_soc_ppeds_start).is_some() {
                                            if (((((*(soc)).arch_ops).txrx_soc_ppeds_start).unwrap_unchecked())(soc)) != 0 {
                                                qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: ppeds start failed\0".as_ptr()) as *const u8), ((b"dp_soc_init\0".as_ptr()) as *const u8), soc);
                                                break '__lbl_fail7;
                                            }
                                        }
                                        if (dp_init_ipa_rx_refill_buf_ring(soc)) != 0 {
                                            break '__lbl_fail8;
                                        }
                                        if (dp_ipa_ring_resource_setup(soc)) != 0 {
                                            break '__lbl_fail9;
                                        }
                                        if ((dp_ipa_uc_attach(soc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev))) != ((0 as i32))) {
                                            qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_ipa_uc_attach failed\0".as_ptr()) as *const u8), ((b"dp_soc_init\0".as_ptr()) as *const u8), soc);
                                        }
                                        wlan_cfg_set_rx_hash((*(soc)).wlan_cfg_ctx, (*(cfg_psoc_get_values((((*(soc)).ctrl_psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RX_HASH_internal);
                                        (*(soc)).cce_disable = ((0 as i32)) != 0;
                                        (*(soc)).max_ast_ageout_count = (((128 as i32)) as u32);
                                        (*(soc)).sta_mode_search_policy = (((1 as i32)) as u8);
                                        qdf_mem_zero((((((&raw mut (*(soc)).vdev_id_map)) as *mut [*mut dp_vdev; 6])) as *mut core::ffi::c_void), (((48u64)) as u32));
                                        qdf_spinlock_create((((&raw mut (*(soc)).vdev_map_lock)) as *mut qdf_spinlock), ((b"dp_soc_init\0".as_ptr()) as *const u8), (3837 as i32));
                                        qdf_atomic_init((((&raw mut (*(soc)).num_tx_outstanding)) as *mut atomic_t));
                                        qdf_atomic_init((((&raw mut (*(soc)).num_tx_exception)) as *mut atomic_t));
                                        (*(soc)).num_tx_allowed = ((wlan_cfg_get_dp_soc_tx_device_limit((*(soc)).wlan_cfg_ctx)) as u32);
                                        (*(soc)).num_tx_spl_allowed = ((wlan_cfg_get_dp_soc_tx_spl_device_limit((*(soc)).wlan_cfg_ctx)) as u32);
                                        (*(soc)).num_reg_tx_allowed = (((*(soc)).num_tx_allowed).wrapping_sub((*(soc)).num_tx_spl_allowed));
                                        if ((*(((*(soc)).cdp_soc).ol_ops)).get_dp_cfg_param).is_some() {
                                            ret = (((*(((*(soc)).cdp_soc).ol_ops)).get_dp_cfg_param).unwrap_unchecked())((*(soc)).ctrl_psoc, (0 as u32));
                                            if ((ret) != (((22 as i32)).wrapping_neg())) {
                                                wlan_cfg_set_max_peer_id((*(soc)).wlan_cfg_ctx, ((ret) as u32));
                                            }
                                            ret = (((*(((*(soc)).cdp_soc).ol_ops)).get_dp_cfg_param).unwrap_unchecked())((*(soc)).ctrl_psoc, (((1 as i32)) as u32));
                                            if ((ret) == ((1 as i32))) {
                                                (*(soc)).cce_disable = ((1 as i32)) != 0;
                                            }
                                        }
                                        if ((((hal_get_target_type((*(soc)).hal_soc)) == ((((25 as i32)) as u32)))) || (((((*(soc)).disable_mac2_intr) as i32)) != 0)) {
                                            dp_soc_disable_unused_mac_intr_mask(soc, (2 as i32));
                                        }
                                        if (*(soc)).disable_mac1_intr {
                                            dp_soc_disable_unused_mac_intr_mask(soc, (1 as i32));
                                        }
                                        {
                                            (*((((&raw mut (((*(soc)).rx).defrag).waitlist)) as *mut __anon_rec_dedf9b230133))).tqh_first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid_defrag);
                                            (*((((&raw mut (((*(soc)).rx).defrag).waitlist)) as *mut __anon_rec_dedf9b230133))).tqh_last = (((&raw mut (*((((&raw mut (((*(soc)).rx).defrag).waitlist)) as *mut __anon_rec_dedf9b230133))).tqh_first)) as *mut *mut dp_rx_tid_defrag);
                                        }
                                        (((*(soc)).rx).defrag).timeout_ms = ((wlan_cfg_get_rx_defrag_min_timeout((*(soc)).wlan_cfg_ctx)) as u32);
                                        (((*(soc)).rx).defrag).next_flush_ms = (0 as u32);
                                        (((*(soc)).rx).flags).defrag_timeout_check = wlan_cfg_get_defrag_timeout_check((*(soc)).wlan_cfg_ctx);
                                        qdf_spinlock_create((((&raw mut (((*(soc)).rx).defrag).defrag_lock)) as *mut qdf_spinlock), ((b"dp_soc_init\0".as_ptr()) as *const u8), (3880 as i32));
                                        dp_monitor_soc_init(soc);
                                        qdf_atomic_set((((&raw mut (*(soc)).cmn_init_done)) as *mut atomic_t), (1 as i32));
                                        qdf_nbuf_queue_init((((&raw mut ((*(soc)).htt_stats).msg)) as *mut __qdf_nbuf_qhead));
                                        qdf_spinlock_create((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock), ((b"dp_soc_init\0".as_ptr()) as *const u8), (3888 as i32));
                                        dp_peer_mec_spinlock_create(soc);
                                        dp_soc_sawf_init(soc);
                                        dp_peer_unmap_track_init(soc);
                                        qdf_spinlock_create((((&raw mut (*(soc)).reo_desc_freelist_lock)) as *mut qdf_spinlock), ((b"dp_soc_init\0".as_ptr()) as *const u8), (3893 as i32));
                                        qdf_list_create((((&raw mut (*(soc)).reo_desc_freelist)) as *mut qdf_list_s), (((64 as i32)) as u32));
                                        qdf_spinlock_create((((&raw mut (*(soc)).rx_hw_stats_lock)) as *mut qdf_spinlock), ((b"dp_soc_init\0".as_ptr()) as *const u8), (3895 as i32));
                                        qdf_nbuf_queue_init((((&raw mut (*(soc)).invalid_buf_queue)) as *mut __qdf_nbuf_qhead));
                                        dp_soc_set_txrx_ring_map(soc);
                                        {
                                            (*((((&raw mut (*(soc)).inactive_peer_list)) as *mut __anon_rec_d3b5851154e6))).tqh_first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
                                            (*((((&raw mut (*(soc)).inactive_peer_list)) as *mut __anon_rec_d3b5851154e6))).tqh_last = (((&raw mut (*((((&raw mut (*(soc)).inactive_peer_list)) as *mut __anon_rec_d3b5851154e6))).tqh_first)) as *mut *mut dp_peer);
                                        }
                                        qdf_spinlock_create((((&raw mut (*(soc)).inactive_peer_list_lock)) as *mut qdf_spinlock), ((b"dp_soc_init\0".as_ptr()) as *const u8), (3902 as i32));
                                        {
                                            (*((((&raw mut (*(soc)).inactive_vdev_list)) as *mut __anon_rec_d3b58500abdc))).tqh_first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
                                            (*((((&raw mut (*(soc)).inactive_vdev_list)) as *mut __anon_rec_d3b58500abdc))).tqh_last = (((&raw mut (*((((&raw mut (*(soc)).inactive_vdev_list)) as *mut __anon_rec_d3b58500abdc))).tqh_first)) as *mut *mut dp_vdev);
                                        }
                                        qdf_spinlock_create((((&raw mut (*(soc)).inactive_vdev_list_lock)) as *mut qdf_spinlock), ((b"dp_soc_init\0".as_ptr()) as *const u8), (3904 as i32));
                                        qdf_spinlock_create((((&raw mut ((*(soc)).htt_stats).lock)) as *mut qdf_spinlock), ((b"dp_soc_init\0".as_ptr()) as *const u8), (3905 as i32));
                                        qdf_create_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut ((*(soc)).htt_stats).work)) as *mut __qdf_work_t), Some(htt_t2h_stats_handler), ((soc) as *mut core::ffi::c_void));
                                        dp_reo_desc_deferred_freelist_create(soc);
                                        dp_ipa_rx_desc_freelist_create(soc);
                                        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Mem stats: DMA = %u HEAP = %u SKB = %u\0".as_ptr()) as *const u8), ((b"dp_soc_init\0".as_ptr()) as *const u8), qdf_dma_mem_stats_read(), qdf_heap_mem_stats_read(), qdf_skb_total_mem_stats_read());
                                        (*(soc)).vdev_stats_id_map = (0 as u64);
                                        dp_soc_hw_txrx_stats_init(soc);
                                        dp_soc_get_ap_mld_mode(soc);
                                        dp_soc_rx_buf_map_lock_init(soc);
                                        return ((soc) as *mut core::ffi::c_void);
                                    } // label: fail9
                                    dp_deinit_ipa_rx_refill_buf_ring(soc);
                                } // label: fail8
                                if (((*(soc)).arch_ops).txrx_soc_ppeds_stop).is_some() {
                                    ((((*(soc)).arch_ops).txrx_soc_ppeds_stop).unwrap_unchecked())(soc);
                                }
                            } // label: fail7
                            dp_soc_tx_desc_sw_pools_deinit(soc);
                        } // label: fail6
                        htt_soc_htc_dealloc((*(soc)).htt_handle);
                    } // label: fail5
                    dp_soc_srng_deinit(soc);
                } // label: fail4
                dp_hw_link_desc_ring_deinit(soc);
            } // label: fail3
            htt_htc_pkt_pool_free(htt_soc);
        } // label: fail2
        htt_soc_detach(htt_soc);
    } // label: fail1
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 4010
#[inline(always)]
unsafe extern "C" fn dp_soc_tcl_cmd_cred_srng_init(mut soc: *mut dp_soc) -> u32 {
    return (0 as u32);
}

// source line 4015
#[inline(always)]
unsafe extern "C" fn dp_soc_tcl_cmd_cred_srng_deinit(mut soc: *mut dp_soc) {
}

// source line 4019
#[inline(always)]
unsafe extern "C" fn dp_soc_tcl_cmd_cred_srng_alloc(mut soc: *mut dp_soc) -> u32 {
    return (0 as u32);
}

// source line 4024
#[inline(always)]
unsafe extern "C" fn dp_soc_tcl_cmd_cred_srng_free(mut soc: *mut dp_soc) {
}

// source line 4028
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_init_cmd_credit_ring(mut soc: *mut dp_soc) {
}

// source line 4078
#[inline(always)]
unsafe extern "C" fn dp_soc_tcl_status_srng_init(mut soc: *mut dp_soc) -> u32 {
    return (0 as u32);
}

// source line 4083
#[inline(always)]
unsafe extern "C" fn dp_soc_tcl_status_srng_deinit(mut soc: *mut dp_soc) {
}

// source line 4087
#[inline(always)]
unsafe extern "C" fn dp_soc_tcl_status_srng_alloc(mut soc: *mut dp_soc) -> u32 {
    return (0 as u32);
}

// source line 4092
#[inline(always)]
unsafe extern "C" fn dp_soc_tcl_status_srng_free(mut soc: *mut dp_soc) {
}

// source line 4102
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_soc_srng_deinit(mut soc: *mut dp_soc) {
    let mut i: u32 = 0 as u32;
    if (((*(soc)).arch_ops).txrx_soc_srng_deinit).is_some() {
        ((((*(soc)).arch_ops).txrx_soc_srng_deinit).unwrap_unchecked())(soc);
    }
    wlan_minidump_remove(((*(soc)).wbm_desc_rel_ring).base_vaddr_unaligned, ((((*(soc)).wbm_desc_rel_ring).alloc_size) as u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((36 as i32)) as u32), ((b"wbm_desc_rel_ring\0".as_ptr()) as *const u8));
    dp_srng_deinit(soc, (((&raw mut (*(soc)).wbm_desc_rel_ring)) as *mut dp_srng), (12 as i32), (0 as i32));
    dp_ssr_dump_srng_unregister(((b"wbm_desc_rel_ring\0".as_ptr()) as *mut u8), ((1 as i32)).wrapping_neg());
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(soc)).num_tcl_data_rings) as u32)))) { break '__kf_loop_1; }
            dp_deinit_tx_pair_by_index(soc, ((i) as i32));
        }
    }
    if wlan_cfg_is_ipa_enabled((*(soc)).wlan_cfg_ctx) {
        dp_deinit_tx_pair_by_index(soc, (4 as i32));
        dp_ipa_deinit_alt_tx_ring(soc);
    }
    dp_soc_tcl_cmd_cred_srng_deinit(soc);
    dp_soc_tcl_status_srng_deinit(soc);
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(soc)).num_reo_dest_rings) as u32)))) { break '__kf_loop_2; }
            dp_ssr_dump_srng_unregister(((b"reo_dest_ring\0".as_ptr()) as *mut u8), ((i) as i32));
            wlan_minidump_remove(((*((((&raw mut (*(soc)).reo_dest_ring)) as *mut dp_srng)).wrapping_offset((i) as isize))).base_vaddr_unaligned, ((((*((((&raw mut (*(soc)).reo_dest_ring)) as *mut dp_srng)).wrapping_offset((i) as isize))).alloc_size) as u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((26 as i32)) as u32), ((b"reo_dest_ring\0".as_ptr()) as *const u8));
            dp_srng_deinit(soc, (((((((&raw mut (*(soc)).reo_dest_ring)) as *mut dp_srng)).wrapping_offset((i) as isize))) as *mut dp_srng), (0 as i32), ((i) as i32));
        }
    }
    dp_ssr_dump_srng_unregister(((b"reo_reinject_ring\0".as_ptr()) as *mut u8), ((1 as i32)).wrapping_neg());
    wlan_minidump_remove(((*(soc)).reo_reinject_ring).base_vaddr_unaligned, ((((*(soc)).reo_reinject_ring).alloc_size) as u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((30 as i32)) as u32), ((b"reo_reinject_ring\0".as_ptr()) as *const u8));
    dp_srng_deinit(soc, (((&raw mut (*(soc)).reo_reinject_ring)) as *mut dp_srng), (2 as i32), (0 as i32));
    dp_ssr_dump_srng_unregister(((b"rx_rel_ring\0".as_ptr()) as *mut u8), ((1 as i32)).wrapping_neg());
    wlan_minidump_remove(((*(soc)).rx_rel_ring).base_vaddr_unaligned, ((((*(soc)).rx_rel_ring).alloc_size) as u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((29 as i32)) as u32), ((b"reo_release_ring\0".as_ptr()) as *const u8));
    dp_srng_deinit(soc, (((&raw mut (*(soc)).rx_rel_ring)) as *mut dp_srng), (13 as i32), (0 as i32));
    dp_ssr_dump_srng_unregister(((b"reo_exception_ring\0".as_ptr()) as *mut u8), ((1 as i32)).wrapping_neg());
    wlan_minidump_remove(((*(soc)).reo_exception_ring).base_vaddr_unaligned, ((((*(soc)).reo_exception_ring).alloc_size) as u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((27 as i32)) as u32), ((b"reo_exception_ring\0".as_ptr()) as *const u8));
    dp_srng_deinit(soc, (((&raw mut (*(soc)).reo_exception_ring)) as *mut dp_srng), (1 as i32), (0 as i32));
    dp_ssr_dump_srng_unregister(((b"reo_cmd_ring\0".as_ptr()) as *mut u8), ((1 as i32)).wrapping_neg());
    wlan_minidump_remove(((*(soc)).reo_cmd_ring).base_vaddr_unaligned, ((((*(soc)).reo_cmd_ring).alloc_size) as u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((28 as i32)) as u32), ((b"reo_cmd_ring\0".as_ptr()) as *const u8));
    dp_srng_deinit(soc, (((&raw mut (*(soc)).reo_cmd_ring)) as *mut dp_srng), (3 as i32), (0 as i32));
    dp_ssr_dump_srng_unregister(((b"reo_status_ring\0".as_ptr()) as *mut u8), ((1 as i32)).wrapping_neg());
    wlan_minidump_remove(((*(soc)).reo_status_ring).base_vaddr_unaligned, ((((*(soc)).reo_status_ring).alloc_size) as u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((31 as i32)) as u32), ((b"reo_status_ring\0".as_ptr()) as *const u8));
    dp_srng_deinit(soc, (((&raw mut (*(soc)).reo_status_ring)) as *mut dp_srng), (4 as i32), (0 as i32));
}

// source line 4192
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_soc_srng_init(mut soc: *mut dp_soc) -> u32 {
    let mut soc_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cfg_dp_soc_ctxt);
    let mut i: u8 = 0 as u8;
    let mut wbm2_sw_rx_rel_ring_id: u8 = 0 as u8;
    '__lbl_fail1: {
        soc_cfg_ctx = (*(soc)).wlan_cfg_ctx;
        dp_enable_verbose_debug(soc);
        if (dp_srng_init(soc, (((&raw mut (*(soc)).wbm_desc_rel_ring)) as *mut dp_srng), (12 as i32), (0 as i32), (0 as i32))) != 0 {
            qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_srng_init failed for wbm_desc_rel_ring\0".as_ptr()) as *const u8), ((b"dp_soc_srng_init\0".as_ptr()) as *const u8), soc);
            break '__lbl_fail1;
        }
        dp_ssr_dump_srng_register(((b"wbm_desc_rel_ring\0".as_ptr()) as *mut u8), (((&raw mut (*(soc)).wbm_desc_rel_ring)) as *mut dp_srng), ((1 as i32)).wrapping_neg());
        wlan_minidump_log(((*(soc)).wbm_desc_rel_ring).base_vaddr_unaligned, ((((*(soc)).wbm_desc_rel_ring).alloc_size) as u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((36 as i32)) as u32), ((b"wbm_desc_rel_ring\0".as_ptr()) as *const u8));
        if (dp_soc_tcl_cmd_cred_srng_init(soc)) != 0 {
            qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_srng_init failed for tcl_cmd_ring\0".as_ptr()) as *const u8), ((b"dp_soc_srng_init\0".as_ptr()) as *const u8), soc);
            break '__lbl_fail1;
        }
        if (dp_soc_tcl_status_srng_init(soc)) != 0 {
            qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_srng_init failed for tcl_status_ring\0".as_ptr()) as *const u8), ((b"dp_soc_srng_init\0".as_ptr()) as *const u8), soc);
            break '__lbl_fail1;
        }
        if (dp_srng_init(soc, (((&raw mut (*(soc)).reo_reinject_ring)) as *mut dp_srng), (2 as i32), (0 as i32), (0 as i32))) != 0 {
            qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_srng_init failed for reo_reinject_ring\0".as_ptr()) as *const u8), ((b"dp_soc_srng_init\0".as_ptr()) as *const u8), soc);
            break '__lbl_fail1;
        }
        dp_ssr_dump_srng_register(((b"reo_reinject_ring\0".as_ptr()) as *mut u8), (((&raw mut (*(soc)).reo_reinject_ring)) as *mut dp_srng), ((1 as i32)).wrapping_neg());
        wlan_minidump_log(((*(soc)).reo_reinject_ring).base_vaddr_unaligned, ((((*(soc)).reo_reinject_ring).alloc_size) as u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((30 as i32)) as u32), ((b"reo_reinject_ring\0".as_ptr()) as *const u8));
        wbm2_sw_rx_rel_ring_id = wlan_cfg_get_rx_rel_ring_id(soc_cfg_ctx);
        if (dp_srng_init(soc, (((&raw mut (*(soc)).rx_rel_ring)) as *mut dp_srng), (13 as i32), ((wbm2_sw_rx_rel_ring_id) as i32), (0 as i32))) != 0 {
            qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_srng_init failed for rx_rel_ring\0".as_ptr()) as *const u8), ((b"dp_soc_srng_init\0".as_ptr()) as *const u8), soc);
            break '__lbl_fail1;
        }
        dp_ssr_dump_srng_register(((b"rx_rel_ring\0".as_ptr()) as *mut u8), (((&raw mut (*(soc)).rx_rel_ring)) as *mut dp_srng), ((1 as i32)).wrapping_neg());
        wlan_minidump_log(((*(soc)).rx_rel_ring).base_vaddr_unaligned, ((((*(soc)).rx_rel_ring).alloc_size) as u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((29 as i32)) as u32), ((b"reo_release_ring\0".as_ptr()) as *const u8));
        if (dp_srng_init(soc, (((&raw mut (*(soc)).reo_exception_ring)) as *mut dp_srng), (1 as i32), (0 as i32), (8 as i32))) != 0 {
            qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_srng_init failed - reo_exception\0".as_ptr()) as *const u8), ((b"dp_soc_srng_init\0".as_ptr()) as *const u8), soc);
            break '__lbl_fail1;
        }
        dp_ssr_dump_srng_register(((b"reo_exception_ring\0".as_ptr()) as *mut u8), (((&raw mut (*(soc)).reo_exception_ring)) as *mut dp_srng), ((1 as i32)).wrapping_neg());
        wlan_minidump_log(((*(soc)).reo_exception_ring).base_vaddr_unaligned, ((((*(soc)).reo_exception_ring).alloc_size) as u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((27 as i32)) as u32), ((b"reo_exception_ring\0".as_ptr()) as *const u8));
        if (dp_srng_init(soc, (((&raw mut (*(soc)).reo_cmd_ring)) as *mut dp_srng), (3 as i32), (0 as i32), (0 as i32))) != 0 {
            qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_srng_init failed for reo_cmd_ring\0".as_ptr()) as *const u8), ((b"dp_soc_srng_init\0".as_ptr()) as *const u8), soc);
            break '__lbl_fail1;
        }
        dp_ssr_dump_srng_register(((b"reo_cmd_ring\0".as_ptr()) as *mut u8), (((&raw mut (*(soc)).reo_cmd_ring)) as *mut dp_srng), ((1 as i32)).wrapping_neg());
        wlan_minidump_log(((*(soc)).reo_cmd_ring).base_vaddr_unaligned, ((((*(soc)).reo_cmd_ring).alloc_size) as u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((28 as i32)) as u32), ((b"reo_cmd_ring\0".as_ptr()) as *const u8));
        hal_reo_init_cmd_ring((*(soc)).hal_soc, ((*(soc)).reo_cmd_ring).hal_srng);
        {
            (*((((&raw mut ((*(soc)).rx).reo_cmd_list)) as *mut __anon_rec_b5df9747fbf9))).tqh_first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_reo_cmd_info);
            (*((((&raw mut ((*(soc)).rx).reo_cmd_list)) as *mut __anon_rec_b5df9747fbf9))).tqh_last = (((&raw mut (*((((&raw mut ((*(soc)).rx).reo_cmd_list)) as *mut __anon_rec_b5df9747fbf9))).tqh_first)) as *mut *mut dp_reo_cmd_info);
        }
        qdf_spinlock_create((((&raw mut ((*(soc)).rx).reo_cmd_lock)) as *mut qdf_spinlock), ((b"dp_soc_srng_init\0".as_ptr()) as *const u8), (4286 as i32));
        if (dp_srng_init(soc, (((&raw mut (*(soc)).reo_status_ring)) as *mut dp_srng), (4 as i32), (0 as i32), (0 as i32))) != 0 {
            qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_srng_init failed for reo_status_ring\0".as_ptr()) as *const u8), ((b"dp_soc_srng_init\0".as_ptr()) as *const u8), soc);
            break '__lbl_fail1;
        }
        dp_ssr_dump_srng_register(((b"reo_status_ring\0".as_ptr()) as *mut u8), (((&raw mut (*(soc)).reo_status_ring)) as *mut dp_srng), ((1 as i32)).wrapping_neg());
        wlan_minidump_log(((*(soc)).reo_status_ring).base_vaddr_unaligned, ((((*(soc)).reo_status_ring).alloc_size) as u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((31 as i32)) as u32), ((b"reo_status_ring\0".as_ptr()) as *const u8));
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((((*(soc)).num_tcl_data_rings) as i32)))) { break '__kf_loop_1; }
                if (dp_init_tx_ring_pair_by_index(soc, i)) != 0 {
                    break '__lbl_fail1;
                }
            }
        }
        if wlan_cfg_is_ipa_enabled((*(soc)).wlan_cfg_ctx) {
            if (dp_init_tx_ring_pair_by_index(soc, (((4 as i32)) as u8))) != 0 {
                break '__lbl_fail1;
            }
            if (dp_ipa_init_alt_tx_ring(soc)) != 0 {
                break '__lbl_fail1;
            }
        }
        dp_create_ext_stats_event(soc);
        {
            i = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((((*(soc)).num_reo_dest_rings) as i32)))) { break '__kf_loop_2; }
                if (dp_srng_init(soc, (((((((&raw mut (*(soc)).reo_dest_ring)) as *mut dp_srng)).wrapping_offset((i) as isize))) as *mut dp_srng), (0 as i32), ((i) as i32), (0 as i32))) != 0 {
                    qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_srng_init failed for reo_dest_ringn\0".as_ptr()) as *const u8), ((b"dp_soc_srng_init\0".as_ptr()) as *const u8), soc);
                    break '__lbl_fail1;
                }
                dp_ssr_dump_srng_register(((b"reo_dest_ring\0".as_ptr()) as *mut u8), (((((((&raw mut (*(soc)).reo_dest_ring)) as *mut dp_srng)).wrapping_offset((i) as isize))) as *mut dp_srng), ((i) as i32));
                wlan_minidump_log(((*((((&raw mut (*(soc)).reo_dest_ring)) as *mut dp_srng)).wrapping_offset((i) as isize))).base_vaddr_unaligned, ((((*((((&raw mut (*(soc)).reo_dest_ring)) as *mut dp_srng)).wrapping_offset((i) as isize))).alloc_size) as u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((26 as i32)) as u32), ((b"reo_dest_ring\0".as_ptr()) as *const u8));
            }
        }
        if (((*(soc)).arch_ops).txrx_soc_srng_init).is_some() {
            if (((((*(soc)).arch_ops).txrx_soc_srng_init).unwrap_unchecked())(soc)) != 0 {
                qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_srng_init failed for arch rings\0".as_ptr()) as *const u8), ((b"dp_soc_srng_init\0".as_ptr()) as *const u8), soc);
                break '__lbl_fail1;
            }
        }
        return (0 as u32);
    } // label: fail1
    dp_soc_srng_deinit(soc);
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 4354
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_soc_srng_free(mut soc: *mut dp_soc) {
    let mut i: u32 = 0 as u32;
    if (((*(soc)).arch_ops).txrx_soc_srng_free).is_some() {
        ((((*(soc)).arch_ops).txrx_soc_srng_free).unwrap_unchecked())(soc);
    }
    dp_srng_free(soc, (((&raw mut (*(soc)).wbm_desc_rel_ring)) as *mut dp_srng));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(soc)).num_tcl_data_rings) as u32)))) { break '__kf_loop_1; }
            dp_free_tx_ring_pair_by_index(soc, ((i) as u8));
        }
    }
    if wlan_cfg_is_ipa_enabled((*(soc)).wlan_cfg_ctx) {
        dp_free_tx_ring_pair_by_index(soc, (((4 as i32)) as u8));
        dp_ipa_free_alt_tx_ring(soc);
    }
    dp_soc_tcl_cmd_cred_srng_free(soc);
    dp_soc_tcl_status_srng_free(soc);
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(soc)).num_reo_dest_rings) as u32)))) { break '__kf_loop_2; }
            dp_srng_free(soc, (((((((&raw mut (*(soc)).reo_dest_ring)) as *mut dp_srng)).wrapping_offset((i) as isize))) as *mut dp_srng));
        }
    }
    dp_srng_free(soc, (((&raw mut (*(soc)).reo_reinject_ring)) as *mut dp_srng));
    dp_srng_free(soc, (((&raw mut (*(soc)).rx_rel_ring)) as *mut dp_srng));
    dp_srng_free(soc, (((&raw mut (*(soc)).reo_exception_ring)) as *mut dp_srng));
    dp_srng_free(soc, (((&raw mut (*(soc)).reo_cmd_ring)) as *mut dp_srng));
    dp_srng_free(soc, (((&raw mut (*(soc)).reo_status_ring)) as *mut dp_srng));
}

// source line 4394
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_soc_srng_alloc(mut soc: *mut dp_soc) -> u32 {
    let mut entries: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut soc_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cfg_dp_soc_ctxt);
    let mut cached: u32 = 0 as u32;
    let mut reo_dst_ring_size: u32 = 0 as u32;
    '__lbl_fail1: {
        cached = (0 as u32);
        soc_cfg_ctx = (*(soc)).wlan_cfg_ctx;
        entries = ((wlan_cfg_get_dp_soc_wbm_release_ring_size(soc_cfg_ctx)) as u32);
        if (dp_srng_alloc(soc, (((&raw mut (*(soc)).wbm_desc_rel_ring)) as *mut dp_srng), (12 as i32), entries, ((0 as i32)) != 0)) != 0 {
            qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_srng_alloc failed for wbm_desc_rel_ring\0".as_ptr()) as *const u8), ((b"dp_soc_srng_alloc\0".as_ptr()) as *const u8), soc);
            break '__lbl_fail1;
        }
        if (dp_soc_tcl_cmd_cred_srng_alloc(soc)) != 0 {
            qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_srng_alloc failed for tcl_cmd_ring\0".as_ptr()) as *const u8), ((b"dp_soc_srng_alloc\0".as_ptr()) as *const u8), soc);
            break '__lbl_fail1;
        }
        if (dp_soc_tcl_status_srng_alloc(soc)) != 0 {
            qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_srng_alloc failed for tcl_status_ring\0".as_ptr()) as *const u8), ((b"dp_soc_srng_alloc\0".as_ptr()) as *const u8), soc);
            break '__lbl_fail1;
        }
        entries = ((wlan_cfg_get_dp_soc_reo_reinject_ring_size(soc_cfg_ctx)) as u32);
        if (dp_srng_alloc(soc, (((&raw mut (*(soc)).reo_reinject_ring)) as *mut dp_srng), (2 as i32), entries, ((0 as i32)) != 0)) != 0 {
            qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_srng_alloc failed for reo_reinject_ring\0".as_ptr()) as *const u8), ((b"dp_soc_srng_alloc\0".as_ptr()) as *const u8), soc);
            break '__lbl_fail1;
        }
        entries = ((wlan_cfg_get_dp_soc_rx_release_ring_size(soc_cfg_ctx)) as u32);
        if (dp_srng_alloc(soc, (((&raw mut (*(soc)).rx_rel_ring)) as *mut dp_srng), (13 as i32), entries, ((0 as i32)) != 0)) != 0 {
            qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_srng_alloc failed for rx_rel_ring\0".as_ptr()) as *const u8), ((b"dp_soc_srng_alloc\0".as_ptr()) as *const u8), soc);
            break '__lbl_fail1;
        }
        entries = ((wlan_cfg_get_dp_soc_reo_exception_ring_size(soc_cfg_ctx)) as u32);
        if (dp_srng_alloc(soc, (((&raw mut (*(soc)).reo_exception_ring)) as *mut dp_srng), (1 as i32), entries, ((0 as i32)) != 0)) != 0 {
            qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_srng_alloc failed - reo_exception\0".as_ptr()) as *const u8), ((b"dp_soc_srng_alloc\0".as_ptr()) as *const u8), soc);
            break '__lbl_fail1;
        }
        entries = ((wlan_cfg_get_dp_soc_reo_cmd_ring_size(soc_cfg_ctx)) as u32);
        if (dp_srng_alloc(soc, (((&raw mut (*(soc)).reo_cmd_ring)) as *mut dp_srng), (3 as i32), entries, ((0 as i32)) != 0)) != 0 {
            qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_srng_alloc failed for reo_cmd_ring\0".as_ptr()) as *const u8), ((b"dp_soc_srng_alloc\0".as_ptr()) as *const u8), soc);
            break '__lbl_fail1;
        }
        entries = ((wlan_cfg_get_dp_soc_reo_status_ring_size(soc_cfg_ctx)) as u32);
        if (dp_srng_alloc(soc, (((&raw mut (*(soc)).reo_status_ring)) as *mut dp_srng), (4 as i32), entries, ((0 as i32)) != 0)) != 0 {
            qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_srng_alloc failed for reo_status_ring\0".as_ptr()) as *const u8), ((b"dp_soc_srng_alloc\0".as_ptr()) as *const u8), soc);
            break '__lbl_fail1;
        }
        if (wlan_cfg_get_dp_soc_nss_cfg(soc_cfg_ctx)) != 0 {
            cached = (0 as u32);
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(soc)).num_tcl_data_rings) as u32)))) { break '__kf_loop_1; }
                if (dp_alloc_tx_ring_pair_by_index(soc, ((i) as u8))) != 0 {
                    break '__lbl_fail1;
                }
            }
        }
        if wlan_cfg_is_ipa_enabled((*(soc)).wlan_cfg_ctx) {
            if (dp_alloc_tx_ring_pair_by_index(soc, (((4 as i32)) as u8))) != 0 {
                break '__lbl_fail1;
            }
            if (dp_ipa_alloc_alt_tx_ring(soc)) != 0 {
                break '__lbl_fail1;
            }
        }
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(soc)).num_reo_dest_rings) as u32)))) { break '__kf_loop_2; }
                reo_dst_ring_size = ((wlan_cfg_get_reo_dst_ring_size(soc_cfg_ctx, ((i) as i32))) as u32);
                if (dp_srng_alloc(soc, (((((((&raw mut (*(soc)).reo_dest_ring)) as *mut dp_srng)).wrapping_offset((i) as isize))) as *mut dp_srng), (0 as i32), reo_dst_ring_size, (cached) != 0)) != 0 {
                    qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_srng_alloc failed for reo_dest_ring\0".as_ptr()) as *const u8), ((b"dp_soc_srng_alloc\0".as_ptr()) as *const u8), soc);
                    break '__lbl_fail1;
                }
            }
        }
        if (((*(soc)).arch_ops).txrx_soc_srng_alloc).is_some() {
            if (((((*(soc)).arch_ops).txrx_soc_srng_alloc).unwrap_unchecked())(soc)) != 0 {
                qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_srng_alloc failed for arch rings\0".as_ptr()) as *const u8), ((b"dp_soc_srng_alloc\0".as_ptr()) as *const u8), soc);
                break '__lbl_fail1;
            }
        }
        return (0 as u32);
    } // label: fail1
    dp_soc_srng_free(soc);
    return (((2 as i32)) as u32);
    0 as u32
}

// source line 4510
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_soc_cfg_attach(mut soc: *mut dp_soc) {
    let mut target_type: i32 = 0 as i32;
    let mut nss_cfg: i32 = (0 as i32);
    target_type = ((hal_get_target_type((*(soc)).hal_soc)) as i32);
    match ((target_type) as i128) {
        21 => '__kf_sw_1: {
            wlan_cfg_set_reo_dst_ring_size((*(soc)).wlan_cfg_ctx, (1024 as i32));
            break '__kf_sw_1;
        },
        23 | 27 | 28 => '__kf_sw_1: {
            wlan_cfg_set_reo_dst_ring_size((*(soc)).wlan_cfg_ctx, (1024 as i32));
            (*((*(soc)).wlan_cfg_ctx)).rxdma1_enable = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
        31 | 34 | 37 | 40 | 42 => '__kf_sw_1: {
            (*((*(soc)).wlan_cfg_ctx)).rxdma1_enable = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            wlan_cfg_set_tso_desc_attach_defer((*(soc)).wlan_cfg_ctx, ((1 as i32)) != 0);
            break '__kf_sw_1;
        },
        24 | 25 | 33 | 30 | 29 => '__kf_sw_1: {
            wlan_cfg_set_tso_desc_attach_defer((*(soc)).wlan_cfg_ctx, ((1 as i32)) != 0);
            wlan_cfg_set_rxdma1_enable((*(soc)).wlan_cfg_ctx);
            break '__kf_sw_1;
        },
        36 => '__kf_sw_1: {
            wlan_cfg_set_tso_desc_attach_defer((*(soc)).wlan_cfg_ctx, ((1 as i32)) != 0);
            (*((*(soc)).wlan_cfg_ctx)).rxdma1_enable = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
        26 => '__kf_sw_1: {
            wlan_cfg_set_tso_desc_attach_defer((*(soc)).wlan_cfg_ctx, ((1 as i32)) != 0);
            wlan_cfg_set_rxdma1_enable((*(soc)).wlan_cfg_ctx);
            break '__kf_sw_1;
        },
        32 | 35 | 39 | 41 => '__kf_sw_1: {
            wlan_cfg_set_tso_desc_attach_defer((*(soc)).wlan_cfg_ctx, ((1 as i32)) != 0);
            wlan_cfg_set_rxdma1_enable((*(soc)).wlan_cfg_ctx);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s: Unknown tgt type %d\n\0".as_ptr()) as *const u8), ((b"dp_soc_cfg_attach\0".as_ptr()) as *const u8), ((b"dp_soc_cfg_attach\0".as_ptr()) as *const u8), target_type);
            {
                {
                    { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"0\0".as_ptr()) as *mut u8), ((b"dp_soc_cfg_attach\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_rings_main.c\0".as_ptr()) as *mut u8), (4563 as i32)) };
                    dump_stack();
                    {
                        {
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
    }
    if ((*(((*(soc)).cdp_soc).ol_ops)).get_soc_nss_cfg).is_some() {
        nss_cfg = (((*(((*(soc)).cdp_soc).ol_ops)).get_soc_nss_cfg).unwrap_unchecked())((*(soc)).ctrl_psoc);
    }
    wlan_cfg_set_dp_soc_nss_cfg((*(soc)).wlan_cfg_ctx, nss_cfg);
    if (wlan_cfg_get_dp_soc_nss_cfg((*(soc)).wlan_cfg_ctx)) != 0 {
        wlan_cfg_set_num_tx_desc_pool((*(soc)).wlan_cfg_ctx, (0 as i32));
        wlan_cfg_set_num_tx_ext_desc_pool((*(soc)).wlan_cfg_ctx, (0 as i32));
        wlan_cfg_set_num_tx_desc((*(soc)).wlan_cfg_ctx, (0 as i32));
        wlan_cfg_set_num_tx_spl_desc((*(soc)).wlan_cfg_ctx, (0 as i32));
        wlan_cfg_set_num_tx_ext_desc((*(soc)).wlan_cfg_ctx, (0 as i32));
        (*(soc)).init_tcl_cmd_cred_ring = ((0 as i32)) != 0;
        (*(soc)).num_tcl_data_rings = ((wlan_cfg_num_nss_tcl_data_rings((*(soc)).wlan_cfg_ctx)) as u8);
        (*(soc)).num_reo_dest_rings = ((wlan_cfg_num_nss_reo_dest_rings((*(soc)).wlan_cfg_ctx)) as u8);
    } else {
        (*(soc)).init_tcl_cmd_cred_ring = ((1 as i32)) != 0;
        (*(soc)).num_tx_comp_rings = ((wlan_cfg_num_tx_comp_rings((*(soc)).wlan_cfg_ctx)) as u8);
        (*(soc)).num_tcl_data_rings = ((wlan_cfg_num_tcl_data_rings((*(soc)).wlan_cfg_ctx)) as u8);
        (*(soc)).num_reo_dest_rings = ((wlan_cfg_num_reo_dest_rings((*(soc)).wlan_cfg_ctx)) as u8);
    }
}

// source line 4596
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_pdev_set_default_reo(mut pdev: *mut dp_pdev) {
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    match (((((*(pdev)).pdev_id) as i32)) as i128) {
        0 => '__kf_sw_1: {
            (*(pdev)).reo_dest = ((wlan_cfg_radio0_default_reo_get((*(soc)).wlan_cfg_ctx)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(pdev)).reo_dest = ((wlan_cfg_radio1_default_reo_get((*(soc)).wlan_cfg_ctx)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(pdev)).reo_dest = ((wlan_cfg_radio2_default_reo_get((*(soc)).wlan_cfg_ctx)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Invalid pdev_id %d for reo selection\0".as_ptr()) as *const u8), ((b"dp_pdev_set_default_reo\0".as_ptr()) as *const u8), soc, (((*(pdev)).pdev_id) as i32));
            break '__kf_sw_1;
        },
    }
}

// source line 4744
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_soc_get_ext_grp_id_from_reo_num(mut cdp_soc: *mut cdp_soc_t, mut reo_num: u8) -> i32 {
    let mut soc: *mut dp_soc = ((cdp_soc) as *mut dp_soc);
    let mut intr_ctx: *mut dp_intr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_intr);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((18 as i32)))) { break '__kf_loop_1; }
            intr_ctx = (((((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))) as *mut dp_intr);
            if (!(((*(intr_ctx)).rx_ring_mask) != 0)) {
                continue '__kf_loop_1;
            }
            if ((((((*(intr_ctx)).rx_ring_mask) as i32)) & ((((1 as i32)) << ((((reo_num) as i32)) as u32))))) != 0 {
                return i;
            }
        }
    }
    return ((22 as i32)).wrapping_neg();
}

