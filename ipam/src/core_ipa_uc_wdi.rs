// ===========================================================================
// LAYER 1: Module Core Logic — ipa_uc_wdi
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_uc_wdi.c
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
    pub static mut ipa_pm_wdi_ctx: ipa_pm_wdi_context = unsafe { { let mut __init: ipa_pm_wdi_context = core::mem::zeroed();
__init.curr_pm_state = (((5 as i32)) as u32);
__init.ipa_wrapper_pm_hdl = (0 as u32);
__init } };
    pub static mut wdi_res: [ipa_wdi_res; 20] = [unsafe { core::mem::zeroed() }; 20];
}
use __globals::ipa_pm_wdi_ctx;
use __globals::wdi_res;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_get_wdi_stats: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_get_wdi_stats ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_connect_wdi_pipe: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_connect_wdi_pipe ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_disconnect_wdi_pipe: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_disconnect_wdi_pipe ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_enable_wdi_pipe: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_enable_wdi_pipe ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_disable_wdi_pipe: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_disable_wdi_pipe ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_resume_wdi_pipe: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_resume_wdi_pipe ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_suspend_wdi_pipe: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_suspend_wdi_pipe ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_broadcast_wdi_quota_reach_ind: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_broadcast_wdi_quota_reach_ind ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_uc_reg_rdyCB: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_uc_reg_rdyCB ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_uc_wdi_get_dbpa: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_uc_wdi_get_dbpa ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_create_wdi_mapping: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_create_wdi_mapping ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_release_wdi_mapping: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_release_wdi_mapping ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_pm_wrapper_wdi_set_perf_profile_internal: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_pm_wrapper_wdi_set_perf_profile_internal ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_pm_wrapper_connect_wdi_pipe: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_pm_wrapper_connect_wdi_pipe ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_pm_wrapper_disconnect_wdi_pipe: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_pm_wrapper_disconnect_wdi_pipe ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_pm_wrapper_enable_wdi_pipe: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_pm_wrapper_enable_wdi_pipe ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_pm_wrapper_disable_pipe: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_pm_wrapper_disable_pipe ; .previous");

// source line 363
unsafe extern "C" fn ipa3_uc_wdi_event_log_info_handler(mut uc_event_top_mmio: *mut IpaHwEventLogInfoData_t) {
    let mut stats_ptr: *mut Ipa3HwEventInfoData_t = (((&raw mut (*(uc_event_top_mmio)).statsInfo)) as *mut Ipa3HwEventInfoData_t);
    if ((((core::ptr::read_unaligned(((&raw mut (*(uc_event_top_mmio)).protocolMask)) as *const u32)) & ((((8 as i32)) as u32)))) == ((0 as u32))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d WDI protocol missing 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_wdi_event_log_info_handler\0".as_ptr()) as *const u8), (372 as i32), core::ptr::read_unaligned(((&raw mut (*(uc_event_top_mmio)).protocolMask)) as *const u32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d WDI protocol missing 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_wdi_event_log_info_handler\0".as_ptr()) as *const u8), (372 as i32), core::ptr::read_unaligned(((&raw mut (*(uc_event_top_mmio)).protocolMask)) as *const u32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d WDI protocol missing 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_wdi_event_log_info_handler\0".as_ptr()) as *const u8), (372 as i32), core::ptr::read_unaligned(((&raw mut (*(uc_event_top_mmio)).protocolMask)) as *const u32));
                    }
                }
            }
        }
        return;
    }
    if ((((IpaHwFeatureInfoParams_t::__bf_get_size((((&raw mut ((*((((&raw mut (*(stats_ptr)).featureInfo)) as *mut Ipa3HwFeatureInfoData_t)).wrapping_offset(((3 as i32)) as isize))).params)) as *const IpaHwFeatureInfoParams_t))) as u64)) != ((164u64))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d wdi stats sz invalid exp=%zu is=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_wdi_event_log_info_handler\0".as_ptr()) as *const u8), (381 as i32), (164u64), ((IpaHwFeatureInfoParams_t::__bf_get_size((((&raw mut ((*((((&raw mut (*(stats_ptr)).featureInfo)) as *mut Ipa3HwFeatureInfoData_t)).wrapping_offset(((3 as i32)) as isize))).params)) as *const IpaHwFeatureInfoParams_t))) as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d wdi stats sz invalid exp=%zu is=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_wdi_event_log_info_handler\0".as_ptr()) as *const u8), (381 as i32), (164u64), ((IpaHwFeatureInfoParams_t::__bf_get_size((((&raw mut ((*((((&raw mut (*(stats_ptr)).featureInfo)) as *mut Ipa3HwFeatureInfoData_t)).wrapping_offset(((3 as i32)) as isize))).params)) as *const IpaHwFeatureInfoParams_t))) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d wdi stats sz invalid exp=%zu is=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_wdi_event_log_info_handler\0".as_ptr()) as *const u8), (381 as i32), (164u64), ((IpaHwFeatureInfoParams_t::__bf_get_size((((&raw mut ((*((((&raw mut (*(stats_ptr)).featureInfo)) as *mut Ipa3HwFeatureInfoData_t)).wrapping_offset(((3 as i32)) as isize))).params)) as *const IpaHwFeatureInfoParams_t))) as i32));
                    }
                }
            }
        }
        return;
    }
    ((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_ofst = ((core::ptr::read_unaligned(((&raw mut (*(stats_ptr)).baseAddrOffset)) as *const u32)).wrapping_add(IpaHwFeatureInfoParams_t::__bf_get_offset((((&raw mut ((*((((&raw mut (*(stats_ptr)).featureInfo)) as *mut Ipa3HwFeatureInfoData_t)).wrapping_offset(((3 as i32)) as isize))).params)) as *const IpaHwFeatureInfoParams_t))));
    {
        { {
}
_printk(((b"\x013ipa %s:%d WDI stats ofst=0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_wdi_event_log_info_handler\0".as_ptr()) as *const u8), (388 as i32), ((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_ofst) };
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d WDI stats ofst=0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_wdi_event_log_info_handler\0".as_ptr()) as *const u8), (388 as i32), ((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_ofst);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d WDI stats ofst=0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_wdi_event_log_info_handler\0".as_ptr()) as *const u8), (388 as i32), ((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_ofst);
                }
            }
        }
    }
    if ((((((((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_ofst) as u64)).wrapping_add((164u64)))) >= ((((((((*((*(ipa3_ctx)).ctrl)).ipa_reg_base_ofst).wrapping_add(ipahal_get_reg_n_ofst((((64 as i32)) as u32), (0 as u32))))).wrapping_add((((*(ipa3_ctx)).smem_sz) as u32)))) as u64))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d uc_wdi_stats 0x%x outside SRAM\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_wdi_event_log_info_handler\0".as_ptr()) as *const u8), (395 as i32), ((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_ofst) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d uc_wdi_stats 0x%x outside SRAM\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_wdi_event_log_info_handler\0".as_ptr()) as *const u8), (395 as i32), ((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_ofst);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d uc_wdi_stats 0x%x outside SRAM\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_wdi_event_log_info_handler\0".as_ptr()) as *const u8), (395 as i32), ((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_ofst);
                    }
                }
            }
        }
        return;
    }
    ((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio = ((__ioremap_prot((((((*(ipa3_ctx)).ipa_wrapper_base).wrapping_add(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_ofst))) as u64), (164u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init })) as *mut IpaHwStatsWDIInfoData_t);
    if (!(!(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d fail to ioremap uc wdi stats\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_wdi_event_log_info_handler\0".as_ptr()) as *const u8), (404 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to ioremap uc wdi stats\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_wdi_event_log_info_handler\0".as_ptr()) as *const u8), (404 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to ioremap uc wdi stats\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_wdi_event_log_info_handler\0".as_ptr()) as *const u8), (404 as i32));
                    }
                }
            }
        }
        return;
    }
}

// source line 409
unsafe extern "C" fn ipa3_uc_wdi_event_handler(mut uc_sram_mmio: *mut IpaHwSharedMemCommonMapping_t) {
    let mut wdi_evt: IpaHwWdiErrorEventData_t = core::mem::zeroed::<IpaHwWdiErrorEventData_t>();
    let mut wdi_sram_mmio_ext: *mut IpaHwSharedMemWdiMapping_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut IpaHwSharedMemWdiMapping_t);
    if ((((core::ptr::read_unaligned(((&raw mut (*(uc_sram_mmio)).eventOp)) as *const u8)) as i32)) == ((96 as i32))) {
        IpaHwWdiErrorEventData_t::__fld_set_raw32b((((&raw mut (wdi_evt))) as *mut IpaHwWdiErrorEventData_t), core::ptr::read_unaligned(((&raw mut (*(uc_sram_mmio)).eventParams)) as *const u32));
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d uC WDI evt errType=%u pipe=%d cherrType=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_wdi_event_handler\0".as_ptr()) as *const u8), (422 as i32), ((IpaHwWdiErrorEventParams_t::__bf_get_wdi_error_type((((&raw mut (wdi_evt).params)) as *const IpaHwWdiErrorEventParams_t))) as i32), ((IpaHwWdiErrorEventParams_t::__bf_get_ipa_pipe_number((((&raw mut (wdi_evt).params)) as *const IpaHwWdiErrorEventParams_t))) as i32), ((IpaHwWdiErrorEventParams_t::__bf_get_wdi_ch_err_type((((&raw mut (wdi_evt).params)) as *const IpaHwWdiErrorEventParams_t))) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d uC WDI evt errType=%u pipe=%d cherrType=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_wdi_event_handler\0".as_ptr()) as *const u8), (422 as i32), ((IpaHwWdiErrorEventParams_t::__bf_get_wdi_error_type((((&raw mut (wdi_evt).params)) as *const IpaHwWdiErrorEventParams_t))) as i32), ((IpaHwWdiErrorEventParams_t::__bf_get_ipa_pipe_number((((&raw mut (wdi_evt).params)) as *const IpaHwWdiErrorEventParams_t))) as i32), ((IpaHwWdiErrorEventParams_t::__bf_get_wdi_ch_err_type((((&raw mut (wdi_evt).params)) as *const IpaHwWdiErrorEventParams_t))) as i32));
                    }
                }
            }
        }
        wdi_sram_mmio_ext = ((uc_sram_mmio) as *mut IpaHwSharedMemWdiMapping_t);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d tx_ch_state=%u rx_ch_state=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_wdi_event_handler\0".as_ptr()) as *const u8), (428 as i32), ((core::ptr::read_unaligned(((&raw mut (*(wdi_sram_mmio_ext)).wdi_tx_ch_0_state)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (*(wdi_sram_mmio_ext)).wdi_rx_ch_0_state)) as *const u8)) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d tx_ch_state=%u rx_ch_state=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_wdi_event_handler\0".as_ptr()) as *const u8), (428 as i32), ((core::ptr::read_unaligned(((&raw mut (*(wdi_sram_mmio_ext)).wdi_tx_ch_0_state)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (*(wdi_sram_mmio_ext)).wdi_rx_ch_0_state)) as *const u8)) as i32));
                    }
                }
            }
        }
    }
}

// source line 441
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_get_wdi_gsi_stats(mut stats: *mut ipa_uc_dbg_ring_stats) -> i32 {
    let mut i: i32 = 0 as i32;
    if (!(!((((*(ipa3_ctx)).wdi2_ctx).dbg_stats).uc_dbg_stats_mmio).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d bad NULL parms for wdi_gsi_stats\n\0".as_ptr()) as *const u8), ((b"ipa3_get_wdi_gsi_stats\0".as_ptr()) as *const u8), (446 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad NULL parms for wdi_gsi_stats\n\0".as_ptr()) as *const u8), ((b"ipa3_get_wdi_gsi_stats\0".as_ptr()) as *const u8), (446 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad NULL parms for wdi_gsi_stats\n\0".as_ptr()) as *const u8), ((b"ipa3_get_wdi_gsi_stats\0".as_ptr()) as *const u8), (446 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (450 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_get_wdi_gsi_stats\0".as_ptr()) as *const u8);
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*(stats)).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset((i) as isize))).ringFull)) as *mut u32, ioread32((((((((((((*(ipa3_ctx)).wdi2_ctx).dbg_stats).uc_dbg_stats_mmio) as *mut u8).wrapping_offset((((i).wrapping_mul((20 as i32)))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*(stats)).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset((i) as isize))).ringEmpty)) as *mut u32, ioread32((((((((((((*(ipa3_ctx)).wdi2_ctx).dbg_stats).uc_dbg_stats_mmio) as *mut u8).wrapping_offset((((i).wrapping_mul((20 as i32)))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*(stats)).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset((i) as isize))).ringUsageHigh)) as *mut u32, ioread32((((((((((((*(ipa3_ctx)).wdi2_ctx).dbg_stats).uc_dbg_stats_mmio) as *mut u8).wrapping_offset((((i).wrapping_mul((20 as i32)))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*(stats)).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset((i) as isize))).ringUsageLow)) as *mut u32, ioread32((((((((((((*(ipa3_ctx)).wdi2_ctx).dbg_stats).uc_dbg_stats_mmio) as *mut u8).wrapping_offset((((i).wrapping_mul((20 as i32)))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((12 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*(stats)).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset((i) as isize))).RingUtilCount)) as *mut u32, ioread32((((((((((((*(ipa3_ctx)).wdi2_ctx).dbg_stats).uc_dbg_stats_mmio) as *mut u8).wrapping_offset((((i).wrapping_mul((20 as i32)))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)));
        }
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (473 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_get_wdi_gsi_stats\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    return (0 as i32);
}

// source line 487
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_get_wdi_stats(mut stats: *mut IpaHwStatsWDIInfoData_t) -> i32 {
    if (((!(!(stats).is_null()))) || ((!(!(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio).is_null())))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d bad parms stats=%pK wdi_stats=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_get_wdi_stats\0".as_ptr()) as *const u8), (497 as i32), stats, ((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parms stats=%pK wdi_stats=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_get_wdi_stats\0".as_ptr()) as *const u8), (497 as i32), stats, ((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parms stats=%pK wdi_stats=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_get_wdi_stats\0".as_ptr()) as *const u8), (497 as i32), stats, ((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (500 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa_get_wdi_stats\0".as_ptr()) as *const u8);
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(stats)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).num_pkts_processed)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).num_pkts_processed)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(stats)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).copy_engine_doorbell_value)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).copy_engine_doorbell_value)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(stats)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).num_db_fired)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).num_db_fired)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(stats)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).tx_comp_ring_stats)) as *mut IpaHwRingStats_t)).ringFull)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).tx_comp_ring_stats)) as *mut IpaHwRingStats_t)).ringFull)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(stats)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).tx_comp_ring_stats)) as *mut IpaHwRingStats_t)).ringEmpty)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).tx_comp_ring_stats)) as *mut IpaHwRingStats_t)).ringEmpty)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(stats)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).tx_comp_ring_stats)) as *mut IpaHwRingStats_t)).ringUsageHigh)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).tx_comp_ring_stats)) as *mut IpaHwRingStats_t)).ringUsageHigh)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(stats)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).tx_comp_ring_stats)) as *mut IpaHwRingStats_t)).ringUsageLow)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).tx_comp_ring_stats)) as *mut IpaHwRingStats_t)).ringUsageLow)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(stats)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).tx_comp_ring_stats)) as *mut IpaHwRingStats_t)).RingUtilCount)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).tx_comp_ring_stats)) as *mut IpaHwRingStats_t)).RingUtilCount)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(stats)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).bam_stats)) as *mut IpaHwBamStats_t)).bamFifoFull)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).bam_stats)) as *mut IpaHwBamStats_t)).bamFifoFull)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(stats)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).bam_stats)) as *mut IpaHwBamStats_t)).bamFifoEmpty)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).bam_stats)) as *mut IpaHwBamStats_t)).bamFifoEmpty)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(stats)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).bam_stats)) as *mut IpaHwBamStats_t)).bamFifoUsageHigh)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).bam_stats)) as *mut IpaHwBamStats_t)).bamFifoUsageHigh)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(stats)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).bam_stats)) as *mut IpaHwBamStats_t)).bamFifoUsageLow)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).bam_stats)) as *mut IpaHwBamStats_t)).bamFifoUsageLow)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(stats)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).bam_stats)) as *mut IpaHwBamStats_t)).bamUtilCount)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).bam_stats)) as *mut IpaHwBamStats_t)).bamUtilCount)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(stats)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).num_db)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).num_db)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(stats)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).num_unexpected_db)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).num_unexpected_db)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(stats)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).num_bam_int_handled)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).num_bam_int_handled)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(stats)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).num_bam_int_in_non_running_state)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).num_bam_int_in_non_running_state)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(stats)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).num_qmb_int_handled)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).num_qmb_int_handled)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(stats)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).num_bam_int_handled_while_wait_for_bam)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t)).num_bam_int_handled_while_wait_for_bam)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(stats)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).max_outstanding_pkts)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).max_outstanding_pkts)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(stats)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).num_pkts_processed)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).num_pkts_processed)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(stats)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).rx_ring_rp_value)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).rx_ring_rp_value)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(stats)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).rx_ind_ring_stats)) as *mut IpaHwRingStats_t)).ringFull)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).rx_ind_ring_stats)) as *mut IpaHwRingStats_t)).ringFull)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(stats)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).rx_ind_ring_stats)) as *mut IpaHwRingStats_t)).ringEmpty)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).rx_ind_ring_stats)) as *mut IpaHwRingStats_t)).ringEmpty)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(stats)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).rx_ind_ring_stats)) as *mut IpaHwRingStats_t)).ringUsageHigh)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).rx_ind_ring_stats)) as *mut IpaHwRingStats_t)).ringUsageHigh)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(stats)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).rx_ind_ring_stats)) as *mut IpaHwRingStats_t)).ringUsageLow)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).rx_ind_ring_stats)) as *mut IpaHwRingStats_t)).ringUsageLow)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(stats)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).rx_ind_ring_stats)) as *mut IpaHwRingStats_t)).RingUtilCount)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).rx_ind_ring_stats)) as *mut IpaHwRingStats_t)).RingUtilCount)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(stats)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).bam_stats)) as *mut IpaHwBamStats_t)).bamFifoFull)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).bam_stats)) as *mut IpaHwBamStats_t)).bamFifoFull)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(stats)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).bam_stats)) as *mut IpaHwBamStats_t)).bamFifoEmpty)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).bam_stats)) as *mut IpaHwBamStats_t)).bamFifoEmpty)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(stats)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).bam_stats)) as *mut IpaHwBamStats_t)).bamFifoUsageHigh)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).bam_stats)) as *mut IpaHwBamStats_t)).bamFifoUsageHigh)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(stats)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).bam_stats)) as *mut IpaHwBamStats_t)).bamFifoUsageLow)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).bam_stats)) as *mut IpaHwBamStats_t)).bamFifoUsageLow)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(stats)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).bam_stats)) as *mut IpaHwBamStats_t)).bamUtilCount)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).bam_stats)) as *mut IpaHwBamStats_t)).bamUtilCount)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(stats)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).num_bam_int_handled)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).num_bam_int_handled)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(stats)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).num_db)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).num_db)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(stats)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).num_unexpected_db)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).num_unexpected_db)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(stats)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).num_pkts_in_dis_uninit_state)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).num_pkts_in_dis_uninit_state)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(stats)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).num_ic_inj_vdev_change)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).num_ic_inj_vdev_change)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(stats)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).num_ic_inj_fw_desc_change)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).num_ic_inj_fw_desc_change)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(stats)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).num_qmb_int_handled)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).num_qmb_int_handled)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(stats)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).reserved1)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).reserved1)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(stats)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).reserved2)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((*(ipa3_ctx)).uc_wdi_ctx).wdi_uc_stats_mmio)).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).reserved2)) as *const u32));
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (545 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa_get_wdi_stats\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    return (0 as i32);
}

// source line 551
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_wdi_init() -> i32 {
    let mut uc_wdi_cbs: ipa3_uc_hdlrs = { let mut __init: ipa3_uc_hdlrs = core::mem::zeroed();
__init.ipa_uc_loaded_hdlr = (Option::<unsafe extern "C" fn()>::None);
__init };
    (uc_wdi_cbs).ipa_uc_event_hdlr = Some(ipa3_uc_wdi_event_handler);
    (uc_wdi_cbs).ipa_uc_event_log_info_hdlr = Some(ipa3_uc_wdi_event_log_info_handler);
    (uc_wdi_cbs).ipa_uc_loaded_hdlr = Some(ipa3_uc_wdi_loaded_handler);
    ipa3_uc_register_handlers((((3 as i32)) as u32), (((&raw mut (uc_wdi_cbs))) as *mut ipa3_uc_hdlrs));
    return (0 as i32);
}

// source line 566
unsafe extern "C" fn ipa_create_ap_smmu_mapping_pa(mut pa: u64, mut len: u64, mut device: bool, mut iova: *mut u64) -> i32 {
    let mut cb: *mut ipa_smmu_cb_ctx = ipa3_get_smmu_ctx((0 as u32));
    let mut va: u64 = { let mut __y: u64 = (4096 as u64);
(({ let __a: u64 = (((*(cb)).next_addr).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) };
    let mut prot: i32 = (3 as i32);
    let mut true_len: u64 = { let mut __y: u64 = (4096 as u64);
(({ let __a: u64 = ((((((len).wrapping_add(pa))).wrapping_sub({ let mut __x: u64 = pa;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }))).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) };
    let mut ret: i32 = 0 as i32;
    if (!((*(cb)).valid)) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d No SMMU CB setup\n\0".as_ptr()) as *const u8), ((b"ipa_create_ap_smmu_mapping_pa\0".as_ptr()) as *const u8), (577 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d No SMMU CB setup\n\0".as_ptr()) as *const u8), ((b"ipa_create_ap_smmu_mapping_pa\0".as_ptr()) as *const u8), (577 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d No SMMU CB setup\n\0".as_ptr()) as *const u8), ((b"ipa_create_ap_smmu_mapping_pa\0".as_ptr()) as *const u8), (577 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((len) > ((4096 as u64))) {
        va = { let mut __y: u64 = len;
(({ let __a: u64 = (((*(cb)).next_addr).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) };
    }
    ret = ipa3_iommu_map((*(cb)).iommu_domain, va, { let mut __x: u64 = pa;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }, true_len, (if (((device) as i32)) != 0 { ((prot) | ((16 as i32))) } else { prot }));
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d iommu map failed for pa=%pa len=%zu\n\0".as_ptr()) as *const u8), ((b"ipa_create_ap_smmu_mapping_pa\0".as_ptr()) as *const u8), (588 as i32), (((&raw mut (pa))) as *mut u64), true_len) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d iommu map failed for pa=%pa len=%zu\n\0".as_ptr()) as *const u8), ((b"ipa_create_ap_smmu_mapping_pa\0".as_ptr()) as *const u8), (588 as i32), (((&raw mut (pa))) as *mut u64), true_len);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d iommu map failed for pa=%pa len=%zu\n\0".as_ptr()) as *const u8), ((b"ipa_create_ap_smmu_mapping_pa\0".as_ptr()) as *const u8), (588 as i32), (((&raw mut (pa))) as *mut u64), true_len);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut (*(ipa3_ctx)).wdi_map_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    (*(cb)).next_addr = ((va).wrapping_add(true_len));
    if (((*(cb)).next_addr) >= ((((*(cb)).geometry_end) as u64))) {
        (*(cb)).next_addr = (((*(cb)).va_end) as u64);
    }
    (*(iova)) = ((((va).wrapping_add(pa))).wrapping_sub({ let mut __x: u64 = pa;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }));
    return (0 as i32);
}

// source line 600
unsafe extern "C" fn ipa_create_uc_smmu_mapping_pa(mut pa: u64, mut len: u64, mut device: bool, mut iova: *mut u64) -> i32 {
    let mut cb: *mut ipa_smmu_cb_ctx = ipa3_get_smmu_ctx((((3 as i32)) as u32));
    let mut va: u64 = { let mut __y: u64 = (4096 as u64);
(({ let __a: u64 = (((*(cb)).next_addr).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) };
    let mut prot: i32 = (3 as i32);
    let mut true_len: u64 = { let mut __y: u64 = (4096 as u64);
(({ let __a: u64 = ((((((len).wrapping_add(pa))).wrapping_sub({ let mut __x: u64 = pa;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }))).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) };
    let mut ret: i32 = 0 as i32;
    if (!((*(cb)).valid)) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d No SMMU CB setup\n\0".as_ptr()) as *const u8), ((b"ipa_create_uc_smmu_mapping_pa\0".as_ptr()) as *const u8), (611 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d No SMMU CB setup\n\0".as_ptr()) as *const u8), ((b"ipa_create_uc_smmu_mapping_pa\0".as_ptr()) as *const u8), (611 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d No SMMU CB setup\n\0".as_ptr()) as *const u8), ((b"ipa_create_uc_smmu_mapping_pa\0".as_ptr()) as *const u8), (611 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ret = ipa3_iommu_map((*(cb)).iommu_domain, va, { let mut __x: u64 = pa;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }, true_len, (if (((device) as i32)) != 0 { ((prot) | ((16 as i32))) } else { prot }));
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d iommu map failed for pa=%pa len=%zu\n\0".as_ptr()) as *const u8), ((b"ipa_create_uc_smmu_mapping_pa\0".as_ptr()) as *const u8), (619 as i32), (((&raw mut (pa))) as *mut u64), true_len) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d iommu map failed for pa=%pa len=%zu\n\0".as_ptr()) as *const u8), ((b"ipa_create_uc_smmu_mapping_pa\0".as_ptr()) as *const u8), (619 as i32), (((&raw mut (pa))) as *mut u64), true_len);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d iommu map failed for pa=%pa len=%zu\n\0".as_ptr()) as *const u8), ((b"ipa_create_uc_smmu_mapping_pa\0".as_ptr()) as *const u8), (619 as i32), (((&raw mut (pa))) as *mut u64), true_len);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut (*(ipa3_ctx)).wdi_map_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    (*(cb)).next_addr = ((va).wrapping_add(true_len));
    (*(iova)) = ((((va).wrapping_add(pa))).wrapping_sub({ let mut __x: u64 = pa;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }));
    return (0 as i32);
}

// source line 629
unsafe extern "C" fn ipa_create_ap_smmu_mapping_sgt(mut sgt: *mut sg_table, mut iova: *mut u64) -> i32 {
    let mut cb: *mut ipa_smmu_cb_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_smmu_cb_ctx);
    let mut va: u64 = 0 as u64;
    let mut __y: u64 = 0 as u64;
    let mut prot: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut sg: *mut scatterlist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scatterlist);
    let mut start_iova: u64 = 0 as u64;
    let mut phys: u64 = 0 as u64;
    let mut len: u64 = 0 as u64;
    let mut count: i32 = 0 as i32;
    let mut __y__1: u64 = 0 as u64;
    '__lbl_bad_mapping: {
        cb = ipa3_get_smmu_ctx((0 as u32));
        va = { let mut __y: u64 = (4096 as u64);
(({ let __a: u64 = (((*(cb)).next_addr).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) };
        prot = (3 as i32);
        start_iova = va;
        len = (0 as u64);
        count = (0 as i32);
        if (!((*(cb)).valid)) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d No SMMU CB setup\n\0".as_ptr()) as *const u8), ((b"ipa_create_ap_smmu_mapping_sgt\0".as_ptr()) as *const u8), (643 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d No SMMU CB setup\n\0".as_ptr()) as *const u8), ((b"ipa_create_ap_smmu_mapping_sgt\0".as_ptr()) as *const u8), (643 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d No SMMU CB setup\n\0".as_ptr()) as *const u8), ((b"ipa_create_ap_smmu_mapping_sgt\0".as_ptr()) as *const u8), (643 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if (!(!(sgt).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Bad parameters, scatter / gather list is NULL\n\0".as_ptr()) as *const u8), ((b"ipa_create_ap_smmu_mapping_sgt\0".as_ptr()) as *const u8), (647 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Bad parameters, scatter / gather list is NULL\n\0".as_ptr()) as *const u8), ((b"ipa_create_ap_smmu_mapping_sgt\0".as_ptr()) as *const u8), (647 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Bad parameters, scatter / gather list is NULL\n\0".as_ptr()) as *const u8), ((b"ipa_create_ap_smmu_mapping_sgt\0".as_ptr()) as *const u8), (647 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        {
            { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: *mut scatterlist = (*(sgt)).sgl; sg = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __v: *mut scatterlist = sg_next(sg); sg = __v; __v } }; }
                if !(((((i) as u32)) < ((*(sgt)).nents))) { break '__kf_loop_1; }
                { let __old = len; let __nv = __old.wrapping_add((((((((((*(sg)).offset).wrapping_add((*(sg)).length))).wrapping_add((4095 as u32)))) & ((!((4095 as u32)))))) as u64)); len = __nv; __nv };
            }
        }
        if ((len) > ((4096 as u64))) {
            va = { let mut __y__1: u64 = __roundup_pow_of_two(len);
(({ let __a: u64 = (((*(cb)).next_addr).wrapping_add(((__y__1).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y__1; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y__1)) };
            start_iova = va;
        }
        {
            { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: *mut scatterlist = (*(sgt)).sgl; sg = __v; __v } };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __v: *mut scatterlist = sg_next(sg); sg = __v; __v } }; }
                if !(((((i) as u32)) < ((*(sgt)).nents))) { break '__kf_loop_2; }
                phys = (*(sg)).dma_address;
                len = (((((((((*(sg)).offset).wrapping_add((*(sg)).length))).wrapping_add((4095 as u32)))) & ((!((4095 as u32)))))) as u64);
                ret = ipa3_iommu_map((*(cb)).iommu_domain, va, phys, len, prot);
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d iommu map failed for pa=%pa len=%zu\n\0".as_ptr()) as *const u8), ((b"ipa_create_ap_smmu_mapping_sgt\0".as_ptr()) as *const u8), (670 as i32), (((&raw mut (phys))) as *mut u64), len) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d iommu map failed for pa=%pa len=%zu\n\0".as_ptr()) as *const u8), ((b"ipa_create_ap_smmu_mapping_sgt\0".as_ptr()) as *const u8), (670 as i32), (((&raw mut (phys))) as *mut u64), len);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d iommu map failed for pa=%pa len=%zu\n\0".as_ptr()) as *const u8), ((b"ipa_create_ap_smmu_mapping_sgt\0".as_ptr()) as *const u8), (670 as i32), (((&raw mut (phys))) as *mut u64), len);
                                }
                            }
                        }
                    }
                    break '__lbl_bad_mapping;
                }
                { let __old = va; let __nv = __old.wrapping_add(len); va = __nv; __nv };
                { let __lp = ((&raw mut (*(ipa3_ctx)).wdi_map_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            }
        }
        (*(cb)).next_addr = va;
        if (((*(cb)).next_addr) >= ((((*(cb)).geometry_end) as u64))) {
            (*(cb)).next_addr = (((*(cb)).va_end) as u64);
        }
        (*(iova)) = start_iova;
        return (0 as i32);
    } // label: bad_mapping
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: *mut scatterlist = (*(sgt)).sgl; sg = __v; __v } };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __v: *mut scatterlist = sg_next(sg); sg = __v; __v } }; }
            if !(((i) < (count))) { break '__kf_loop_3; }
            iommu_unmap((*(cb)).iommu_domain, (*(sg)).dma_address, (((*(sg)).dma_length) as u64));
        }
    }
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 694
unsafe extern "C" fn ipa_create_uc_smmu_mapping_sgt(mut sgt: *mut sg_table, mut iova: *mut u64) -> i32 {
    let mut cb: *mut ipa_smmu_cb_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_smmu_cb_ctx);
    let mut va: u64 = 0 as u64;
    let mut __y: u64 = 0 as u64;
    let mut prot: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut sg: *mut scatterlist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scatterlist);
    let mut start_iova: u64 = 0 as u64;
    let mut phys: u64 = 0 as u64;
    let mut len: u64 = 0 as u64;
    let mut count: i32 = 0 as i32;
    '__lbl_bad_mapping: {
        cb = ipa3_get_smmu_ctx((((3 as i32)) as u32));
        va = { let mut __y: u64 = (4096 as u64);
(({ let __a: u64 = (((*(cb)).next_addr).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) };
        prot = (3 as i32);
        start_iova = va;
        count = (0 as i32);
        if (!((*(cb)).valid)) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d No SMMU CB setup\n\0".as_ptr()) as *const u8), ((b"ipa_create_uc_smmu_mapping_sgt\0".as_ptr()) as *const u8), (709 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d No SMMU CB setup\n\0".as_ptr()) as *const u8), ((b"ipa_create_uc_smmu_mapping_sgt\0".as_ptr()) as *const u8), (709 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d No SMMU CB setup\n\0".as_ptr()) as *const u8), ((b"ipa_create_uc_smmu_mapping_sgt\0".as_ptr()) as *const u8), (709 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if (!(!(sgt).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Bad parameters, scatter / gather list is NULL\n\0".as_ptr()) as *const u8), ((b"ipa_create_uc_smmu_mapping_sgt\0".as_ptr()) as *const u8), (713 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Bad parameters, scatter / gather list is NULL\n\0".as_ptr()) as *const u8), ((b"ipa_create_uc_smmu_mapping_sgt\0".as_ptr()) as *const u8), (713 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Bad parameters, scatter / gather list is NULL\n\0".as_ptr()) as *const u8), ((b"ipa_create_uc_smmu_mapping_sgt\0".as_ptr()) as *const u8), (713 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        {
            { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: *mut scatterlist = (*(sgt)).sgl; sg = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __v: *mut scatterlist = sg_next(sg); sg = __v; __v } }; }
                if !(((((i) as u32)) < ((*(sgt)).nents))) { break '__kf_loop_1; }
                phys = (*(sg)).dma_address;
                len = (((((((((*(sg)).offset).wrapping_add((*(sg)).length))).wrapping_add((4095 as u32)))) & ((!((4095 as u32)))))) as u64);
                ret = ipa3_iommu_map((*(cb)).iommu_domain, va, phys, len, prot);
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d iommu map failed for pa=%pa len=%zu\n\0".as_ptr()) as *const u8), ((b"ipa_create_uc_smmu_mapping_sgt\0".as_ptr()) as *const u8), (725 as i32), (((&raw mut (phys))) as *mut u64), len) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d iommu map failed for pa=%pa len=%zu\n\0".as_ptr()) as *const u8), ((b"ipa_create_uc_smmu_mapping_sgt\0".as_ptr()) as *const u8), (725 as i32), (((&raw mut (phys))) as *mut u64), len);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d iommu map failed for pa=%pa len=%zu\n\0".as_ptr()) as *const u8), ((b"ipa_create_uc_smmu_mapping_sgt\0".as_ptr()) as *const u8), (725 as i32), (((&raw mut (phys))) as *mut u64), len);
                                }
                            }
                        }
                    }
                    break '__lbl_bad_mapping;
                }
                { let __old = va; let __nv = __old.wrapping_add(len); va = __nv; __nv };
                { let __lp = ((&raw mut (*(ipa3_ctx)).wdi_map_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            }
        }
        (*(cb)).next_addr = va;
        (*(iova)) = start_iova;
        return (0 as i32);
    } // label: bad_mapping
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: *mut scatterlist = (*(sgt)).sgl; sg = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __v: *mut scatterlist = sg_next(sg); sg = __v; __v } }; }
            if !(((i) < (count))) { break '__kf_loop_2; }
            iommu_unmap((*(cb)).iommu_domain, (*(sg)).dma_address, (((*(sg)).dma_length) as u64));
        }
    }
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 744
unsafe extern "C" fn ipa_release_ap_smmu_mappings(mut client: u32) {
    let mut cb: *mut ipa_smmu_cb_ctx = ipa3_get_smmu_ctx((0 as u32));
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut start: i32 = 0 as i32;
    let mut end: i32 = 0 as i32;
    if ((((client) < ((((134 as i32)) as u32)))) && (((((client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))) {
        start = (8 as i32);
        if ((ipa_get_wdi_version()) >= ((2 as i32))) {
            end = (11 as i32);
        } else {
            end = (10 as i32);
        }
    } else {
        start = (0 as i32);
        if ((((((*(ipa3_ctx)).ipa_wdi2) as i32)) != 0) || (((ipa_get_wdi_version()) >= ((2 as i32))))) {
            end = (3 as i32);
        } else {
            end = (1 as i32);
        }
    }
    {
        i = start;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) <= (end))) { break '__kf_loop_1; }
            if ((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((i) as isize))).valid {
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < (((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((i) as isize))).nents))) { break '__kf_loop_2; }
                        iommu_unmap((*(cb)).iommu_domain, ((*(((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((i) as isize))).res).wrapping_offset((j) as isize))).iova, ((*(((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((i) as isize))).res).wrapping_offset((j) as isize))).size);
                        { let __lp = ((&raw mut (*(ipa3_ctx)).wdi_map_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    }
                }
                kfree(((((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((i) as isize))).res) as *const core::ffi::c_void));
                ((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((i) as isize))).res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wdi_buffer_info);
                ((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((i) as isize))).valid = ((0 as i32)) != 0;
            }
        }
    }
    if (((*(ipa3_ctx)).wdi_map_cnt) == ((0 as u32))) {
        (*(cb)).next_addr = (((*(cb)).va_end) as u64);
    }
}

// source line 782
unsafe extern "C" fn ipa_release_uc_smmu_mappings(mut client: u32) {
    let mut cb: *mut ipa_smmu_cb_ctx = ipa3_get_smmu_ctx((((3 as i32)) as u32));
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut start: i32 = 0 as i32;
    let mut end: i32 = 0 as i32;
    if ((((client) < ((((134 as i32)) as u32)))) && (((((client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))) {
        start = (8 as i32);
        end = (10 as i32);
    } else {
        start = (0 as i32);
        if (*(ipa3_ctx)).ipa_wdi2 {
            end = (3 as i32);
        } else {
            end = (1 as i32);
        }
    }
    {
        i = start;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) <= (end))) { break '__kf_loop_1; }
            if ((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((i) as isize))).valid {
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < (((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((i) as isize))).nents))) { break '__kf_loop_2; }
                        iommu_unmap((*(cb)).iommu_domain, ((*(((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((i) as isize))).res).wrapping_offset((j) as isize))).iova, ((*(((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((i) as isize))).res).wrapping_offset((j) as isize))).size);
                        { let __lp = ((&raw mut (*(ipa3_ctx)).wdi_map_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    }
                }
                kfree(((((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((i) as isize))).res) as *const core::ffi::c_void));
                ((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((i) as isize))).res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wdi_buffer_info);
                ((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((i) as isize))).valid = ((0 as i32)) != 0;
            }
        }
    }
    if (((*(ipa3_ctx)).wdi_map_cnt) == ((0 as u32))) {
        (*(cb)).next_addr = (((*(cb)).va_end) as u64);
    }
}

// source line 820
unsafe extern "C" fn ipa_save_uc_smmu_mapping_pa(mut res_idx: i32, mut pa: u64, mut iova: u64, mut len: u64) {
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d --res_idx=%d pa=0x%pa iova=0x%lx sz=0x%zx\n\0".as_ptr()) as *const u8), ((b"ipa_save_uc_smmu_mapping_pa\0".as_ptr()) as *const u8), (824 as i32), res_idx, (((&raw mut (pa))) as *mut u64), iova, len);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d --res_idx=%d pa=0x%pa iova=0x%lx sz=0x%zx\n\0".as_ptr()) as *const u8), ((b"ipa_save_uc_smmu_mapping_pa\0".as_ptr()) as *const u8), (824 as i32), res_idx, (((&raw mut (pa))) as *mut u64), iova, len);
                }
            }
        }
    }
    ((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((res_idx) as isize))).res = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_wdi_buffer_info);
    if (!(!(((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((res_idx) as isize))).res).is_null())) {
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_uc_wdi_82();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return;
    }
    ((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((res_idx) as isize))).nents = (((1 as i32)) as u32);
    ((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((res_idx) as isize))).valid = ((1 as i32)) != 0;
    (*(((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((res_idx) as isize))).res)).pa = { let mut __x: u64 = pa;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) };
    (*(((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((res_idx) as isize))).res)).iova = { let mut __x: u64 = iova;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) };
    (*(((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((res_idx) as isize))).res)).size = { let mut __y: u64 = (4096 as u64);
(({ let __a: u64 = ((((((len).wrapping_add(pa))).wrapping_sub({ let mut __x: u64 = pa;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }))).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) };
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d res_idx=%d pa=0x%pa iova=0x%lx sz=0x%zx\n\0".as_ptr()) as *const u8), ((b"ipa_save_uc_smmu_mapping_pa\0".as_ptr()) as *const u8), (839 as i32), res_idx, (((&raw mut (*(((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((res_idx) as isize))).res)).pa)) as *mut u64), (*(((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((res_idx) as isize))).res)).iova, (*(((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((res_idx) as isize))).res)).size);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d res_idx=%d pa=0x%pa iova=0x%lx sz=0x%zx\n\0".as_ptr()) as *const u8), ((b"ipa_save_uc_smmu_mapping_pa\0".as_ptr()) as *const u8), (839 as i32), res_idx, (((&raw mut (*(((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((res_idx) as isize))).res)).pa)) as *mut u64), (*(((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((res_idx) as isize))).res)).iova, (*(((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((res_idx) as isize))).res)).size);
                }
            }
        }
    }
}

// source line 842
unsafe extern "C" fn ipa_save_uc_smmu_mapping_sgt(mut res_idx: i32, mut sgt: *mut sg_table, mut iova: u64) {
    let mut i: i32 = 0 as i32;
    let mut sg: *mut scatterlist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scatterlist);
    let mut curr_iova: u64 = iova;
    if (!(!(sgt).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Bad parameters, scatter / gather list is NULL\n\0".as_ptr()) as *const u8), ((b"ipa_save_uc_smmu_mapping_sgt\0".as_ptr()) as *const u8), (850 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Bad parameters, scatter / gather list is NULL\n\0".as_ptr()) as *const u8), ((b"ipa_save_uc_smmu_mapping_sgt\0".as_ptr()) as *const u8), (850 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Bad parameters, scatter / gather list is NULL\n\0".as_ptr()) as *const u8), ((b"ipa_save_uc_smmu_mapping_sgt\0".as_ptr()) as *const u8), (850 as i32));
                    }
                }
            }
        }
        return;
    }
    ((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((res_idx) as isize))).res = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((*(sgt)).nents) as u64), (32u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((*(sgt)).nents) as u64), (32u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_wdi_buffer_info);
    if (!(!(((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((res_idx) as isize))).res).is_null())) {
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_uc_wdi_83();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return;
    }
    ((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((res_idx) as isize))).nents = (*(sgt)).nents;
    ((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((res_idx) as isize))).valid = ((1 as i32)) != 0;
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: *mut scatterlist = (*(sgt)).sgl; sg = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __v: *mut scatterlist = sg_next(sg); sg = __v; __v } }; }
            if !(((((i) as u32)) < ((*(sgt)).nents))) { break '__kf_loop_1; }
            ((*(((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((res_idx) as isize))).res).wrapping_offset((i) as isize))).pa = (*(sg)).dma_address;
            ((*(((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((res_idx) as isize))).res).wrapping_offset((i) as isize))).iova = curr_iova;
            ((*(((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((res_idx) as isize))).res).wrapping_offset((i) as isize))).size = (((((((((*(sg)).offset).wrapping_add((*(sg)).length))).wrapping_add((4095 as u32)))) & ((!((4095 as u32)))))) as u64);
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d res_idx=%d pa=0x%pa iova=0x%lx sz=0x%zx\n\0".as_ptr()) as *const u8), ((b"ipa_save_uc_smmu_mapping_sgt\0".as_ptr()) as *const u8), (872 as i32), res_idx, (((&raw mut ((*(((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((res_idx) as isize))).res).wrapping_offset((i) as isize))).pa)) as *mut u64), ((*(((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((res_idx) as isize))).res).wrapping_offset((i) as isize))).iova, ((*(((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((res_idx) as isize))).res).wrapping_offset((i) as isize))).size);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d res_idx=%d pa=0x%pa iova=0x%lx sz=0x%zx\n\0".as_ptr()) as *const u8), ((b"ipa_save_uc_smmu_mapping_sgt\0".as_ptr()) as *const u8), (872 as i32), res_idx, (((&raw mut ((*(((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((res_idx) as isize))).res).wrapping_offset((i) as isize))).pa)) as *mut u64), ((*(((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((res_idx) as isize))).res).wrapping_offset((i) as isize))).iova, ((*(((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((res_idx) as isize))).res).wrapping_offset((i) as isize))).size);
                        }
                    }
                }
            }
            { let __old = curr_iova; let __nv = __old.wrapping_add(((*(((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((res_idx) as isize))).res).wrapping_offset((i) as isize))).size); curr_iova = __nv; __nv };
        }
    }
}

// source line 877
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_create_uc_smmu_mapping(mut res_idx: i32, mut wlan_smmu_en: bool, mut pa: u64, mut sgt: *mut sg_table, mut len: u64, mut device: bool, mut iova: *mut u64) -> i32 {
    if (((((wlan_smmu_en) as i32)) != 0) && (((((*((((&raw mut (*(ipa3_ctx)).s1_bypass_arr)) as *mut bool)).wrapping_offset(((3 as i32)) as isize))) as i32)) != 0)) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Unsupported SMMU pairing\n\0".as_ptr()) as *const u8), ((b"ipa_create_uc_smmu_mapping\0".as_ptr()) as *const u8), (883 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Unsupported SMMU pairing\n\0".as_ptr()) as *const u8), ((b"ipa_create_uc_smmu_mapping\0".as_ptr()) as *const u8), (883 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Unsupported SMMU pairing\n\0".as_ptr()) as *const u8), ((b"ipa_create_uc_smmu_mapping\0".as_ptr()) as *const u8), (883 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(wlan_smmu_en))) && (((((*((((&raw mut (*(ipa3_ctx)).s1_bypass_arr)) as *mut bool)).wrapping_offset(((3 as i32)) as isize))) as i32)) != 0)) {
        (*(iova)) = pa;
        return (0 as i32);
    }
    if (((!(wlan_smmu_en))) && ((!((*((((&raw mut (*(ipa3_ctx)).s1_bypass_arr)) as *mut bool)).wrapping_offset(((3 as i32)) as isize)))))) {
        if (ipa_create_uc_smmu_mapping_pa(pa, len, ((if ((res_idx) == ((10 as i32))) { (1 as i32) } else { (0 as i32) })) != 0, iova)) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Fail to create mapping res %d\n\0".as_ptr()) as *const u8), ((b"ipa_create_uc_smmu_mapping\0".as_ptr()) as *const u8), (897 as i32), res_idx) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Fail to create mapping res %d\n\0".as_ptr()) as *const u8), ((b"ipa_create_uc_smmu_mapping\0".as_ptr()) as *const u8), (897 as i32), res_idx);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Fail to create mapping res %d\n\0".as_ptr()) as *const u8), ((b"ipa_create_uc_smmu_mapping\0".as_ptr()) as *const u8), (897 as i32), res_idx);
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        ipa_save_uc_smmu_mapping_pa(res_idx, pa, (*(iova)), len);
        return (0 as i32);
    }
    if (((((wlan_smmu_en) as i32)) != 0) && ((!((*((((&raw mut (*(ipa3_ctx)).s1_bypass_arr)) as *mut bool)).wrapping_offset(((3 as i32)) as isize)))))) {
        match ((res_idx) as i128) {
            1 | 3 | 10 | 11 => '__kf_sw_1: {
                if (ipa_create_uc_smmu_mapping_pa(pa, len, ((if ((res_idx) == ((10 as i32))) { (1 as i32) } else { (0 as i32) })) != 0, iova)) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d Fail to create mapping res %d\n\0".as_ptr()) as *const u8), ((b"ipa_create_uc_smmu_mapping\0".as_ptr()) as *const u8), (915 as i32), res_idx) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Fail to create mapping res %d\n\0".as_ptr()) as *const u8), ((b"ipa_create_uc_smmu_mapping\0".as_ptr()) as *const u8), (915 as i32), res_idx);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Fail to create mapping res %d\n\0".as_ptr()) as *const u8), ((b"ipa_create_uc_smmu_mapping\0".as_ptr()) as *const u8), (915 as i32), res_idx);
                                }
                            }
                        }
                    }
                    return ((14 as i32)).wrapping_neg();
                }
                ipa_save_uc_smmu_mapping_pa(res_idx, pa, (*(iova)), len);
                break '__kf_sw_1;
            },
            0 | 2 | 8 | 9 => '__kf_sw_1: {
                if (ipa_create_uc_smmu_mapping_sgt(sgt, iova)) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d Fail to create mapping res %d\n\0".as_ptr()) as *const u8), ((b"ipa_create_uc_smmu_mapping\0".as_ptr()) as *const u8), (926 as i32), res_idx) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Fail to create mapping res %d\n\0".as_ptr()) as *const u8), ((b"ipa_create_uc_smmu_mapping\0".as_ptr()) as *const u8), (926 as i32), res_idx);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Fail to create mapping res %d\n\0".as_ptr()) as *const u8), ((b"ipa_create_uc_smmu_mapping\0".as_ptr()) as *const u8), (926 as i32), res_idx);
                                }
                            }
                        }
                    }
                    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_uc_wdi_84();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                    return ((14 as i32)).wrapping_neg();
                }
                ipa_save_uc_smmu_mapping_sgt(res_idx, sgt, (*(iova)));
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_uc_wdi_85();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
            },
        }
    }
    return (0 as i32);
}

// source line 940
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_release_wdi3_gsi_smmu_mappings(mut dir: u8) {
    let mut cb: *mut ipa_smmu_cb_ctx = ipa3_get_smmu_ctx((0 as u32));
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut start: i32 = 0 as i32;
    let mut end: i32 = 0 as i32;
    if ((((((dir) as i32)) == ((1 as i32)))) || (((((dir) as i32)) == ((2 as i32))))) {
        start = (if ((((dir) as i32)) == ((1 as i32))) { (8 as i32) } else { (12 as i32) });
        end = (if ((((dir) as i32)) == ((1 as i32))) { (11 as i32) } else { (15 as i32) });
    } else {
        if ((((dir) as i32)) == ((4 as i32))) {
            start = (16 as i32);
            end = (19 as i32);
        } else {
            if ((((dir) as i32)) == ((3 as i32))) {
                start = (0 as i32);
                end = (3 as i32);
            } else {
                start = (4 as i32);
                end = (7 as i32);
            }
        }
    }
    {
        i = start;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) <= (end))) { break '__kf_loop_1; }
            if ((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((i) as isize))).valid {
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < (((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((i) as isize))).nents))) { break '__kf_loop_2; }
                        iommu_unmap((*(cb)).iommu_domain, ((*(((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((i) as isize))).res).wrapping_offset((j) as isize))).iova, ((*(((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((i) as isize))).res).wrapping_offset((j) as isize))).size);
                        { let __lp = ((&raw mut (*(ipa3_ctx)).wdi_map_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    }
                }
                kfree(((((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((i) as isize))).res) as *const core::ffi::c_void));
                ((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((i) as isize))).res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wdi_buffer_info);
                ((*((((&raw mut (wdi_res))) as *mut ipa_wdi_res)).wrapping_offset((i) as isize))).valid = ((0 as i32)) != 0;
            }
        }
    }
    if (((((*(ipa3_ctx)).wdi_map_cnt) == ((0 as u32)))) || ((((*(cb)).next_addr) >= ((((*(cb)).geometry_end) as u64))))) {
        (*(cb)).next_addr = (((*(cb)).va_end) as u64);
    }
}

// source line 980
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_create_gsi_smmu_mapping(mut res_idx: i32, mut wlan_smmu_en: bool, mut pa: u64, mut sgt: *mut sg_table, mut len: u64, mut device: bool, mut iova: *mut u64) -> i32 {
    if (((((wlan_smmu_en) as i32)) != 0) && (((((*((((&raw mut (*(ipa3_ctx)).s1_bypass_arr)) as *mut bool)).wrapping_offset(((0 as i32)) as isize))) as i32)) != 0)) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Unsupported SMMU pairing\n\0".as_ptr()) as *const u8), ((b"ipa_create_gsi_smmu_mapping\0".as_ptr()) as *const u8), (986 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Unsupported SMMU pairing\n\0".as_ptr()) as *const u8), ((b"ipa_create_gsi_smmu_mapping\0".as_ptr()) as *const u8), (986 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Unsupported SMMU pairing\n\0".as_ptr()) as *const u8), ((b"ipa_create_gsi_smmu_mapping\0".as_ptr()) as *const u8), (986 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(wlan_smmu_en))) && (((((*((((&raw mut (*(ipa3_ctx)).s1_bypass_arr)) as *mut bool)).wrapping_offset(((0 as i32)) as isize))) as i32)) != 0)) {
        (*(iova)) = pa;
        return (0 as i32);
    }
    if (((!(wlan_smmu_en))) && ((!((*((((&raw mut (*(ipa3_ctx)).s1_bypass_arr)) as *mut bool)).wrapping_offset(((0 as i32)) as isize)))))) {
        if (ipa_create_ap_smmu_mapping_pa(pa, len, ((if ((res_idx) == ((10 as i32))) { (1 as i32) } else { (0 as i32) })) != 0, iova)) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Fail to create mapping res %d\n\0".as_ptr()) as *const u8), ((b"ipa_create_gsi_smmu_mapping\0".as_ptr()) as *const u8), (1002 as i32), res_idx) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Fail to create mapping res %d\n\0".as_ptr()) as *const u8), ((b"ipa_create_gsi_smmu_mapping\0".as_ptr()) as *const u8), (1002 as i32), res_idx);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Fail to create mapping res %d\n\0".as_ptr()) as *const u8), ((b"ipa_create_gsi_smmu_mapping\0".as_ptr()) as *const u8), (1002 as i32), res_idx);
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        ipa_save_uc_smmu_mapping_pa(res_idx, pa, (*(iova)), len);
        return (0 as i32);
    }
    if (((((wlan_smmu_en) as i32)) != 0) && ((!((*((((&raw mut (*(ipa3_ctx)).s1_bypass_arr)) as *mut bool)).wrapping_offset(((0 as i32)) as isize)))))) {
        match ((res_idx) as i128) {
            1 | 3 | 10 | 11 | 14 | 15 | 5 | 7 | 18 | 19 => '__kf_sw_1: {
                if (ipa_create_ap_smmu_mapping_pa(pa, len, ((if ((((res_idx) == ((10 as i32)))) || (((res_idx) == ((18 as i32))))) { (1 as i32) } else { (0 as i32) })) != 0, iova)) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d Fail to create mapping res %d\n\0".as_ptr()) as *const u8), ((b"ipa_create_gsi_smmu_mapping\0".as_ptr()) as *const u8), (1027 as i32), res_idx) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Fail to create mapping res %d\n\0".as_ptr()) as *const u8), ((b"ipa_create_gsi_smmu_mapping\0".as_ptr()) as *const u8), (1027 as i32), res_idx);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Fail to create mapping res %d\n\0".as_ptr()) as *const u8), ((b"ipa_create_gsi_smmu_mapping\0".as_ptr()) as *const u8), (1027 as i32), res_idx);
                                }
                            }
                        }
                    }
                    return ((14 as i32)).wrapping_neg();
                }
                ipa_save_uc_smmu_mapping_pa(res_idx, pa, (*(iova)), len);
                break '__kf_sw_1;
            },
            0 | 2 | 8 | 9 | 12 | 13 | 4 | 6 | 16 | 17 => '__kf_sw_1: {
                if (ipa_create_ap_smmu_mapping_sgt(sgt, iova)) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d Fail to create mapping res %d\n\0".as_ptr()) as *const u8), ((b"ipa_create_gsi_smmu_mapping\0".as_ptr()) as *const u8), (1045 as i32), res_idx) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Fail to create mapping res %d\n\0".as_ptr()) as *const u8), ((b"ipa_create_gsi_smmu_mapping\0".as_ptr()) as *const u8), (1045 as i32), res_idx);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Fail to create mapping res %d\n\0".as_ptr()) as *const u8), ((b"ipa_create_gsi_smmu_mapping\0".as_ptr()) as *const u8), (1045 as i32), res_idx);
                                }
                            }
                        }
                    }
                    return ((14 as i32)).wrapping_neg();
                }
                ipa_save_uc_smmu_mapping_sgt(res_idx, sgt, (*(iova)));
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_uc_wdi_86();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
            },
        }
    }
    return (0 as i32);
}

// source line 1057
unsafe extern "C" fn ipa_gsi_evt_ring_err_cb(mut notify: *mut gsi_evt_err_notify) {
    match (((*(notify)).evt_id) as i128) {
        0 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Got GSI_EVT_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (1061 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_EVT_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (1061 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_EVT_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (1061 as i32));
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Got GSI_EVT_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (1064 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_EVT_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (1064 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_EVT_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (1064 as i32));
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Got GSI_EVT_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (1067 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_EVT_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (1067 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_EVT_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (1067 as i32));
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Got GSI_EVT_EVT_RING_EMPTY_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (1070 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_EVT_EVT_RING_EMPTY_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (1070 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_EVT_EVT_RING_EMPTY_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (1070 as i32));
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (1073 as i32), (*(notify)).evt_id) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (1073 as i32), (*(notify)).evt_id);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (1073 as i32), (*(notify)).evt_id);
                        }
                    }
                }
            }
        },
    }
    ipa_assert();
}

// source line 1078
unsafe extern "C" fn ipa_gsi_chan_err_cb(mut notify: *mut gsi_chan_err_notify) {
    match (((*(notify)).evt_id) as i128) {
        0 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Got GSI_CHAN_INVALID_TRE_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (1082 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_CHAN_INVALID_TRE_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (1082 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_CHAN_INVALID_TRE_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (1082 as i32));
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Got GSI_CHAN_NON_ALLOCATED_EVT_ACCESS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (1085 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_CHAN_NON_ALLOCATED_EVT_ACCESS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (1085 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_CHAN_NON_ALLOCATED_EVT_ACCESS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (1085 as i32));
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Got GSI_CHAN_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (1088 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_CHAN_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (1088 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_CHAN_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (1088 as i32));
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Got GSI_CHAN_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (1091 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_CHAN_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (1091 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_CHAN_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (1091 as i32));
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Got GSI_CHAN_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (1094 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_CHAN_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (1094 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_CHAN_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (1094 as i32));
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Got GSI_CHAN_HWO_1_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (1097 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_CHAN_HWO_1_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (1097 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_CHAN_HWO_1_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (1097 as i32));
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (1100 as i32), (*(notify)).evt_id) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (1100 as i32), (*(notify)).evt_id);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (1100 as i32), (*(notify)).evt_id);
                        }
                    }
                }
            }
        },
    }
    ipa_assert();
}

// source line 1104
unsafe extern "C" fn ipa3_wdi2_gsi_alloc_evt_ring(mut evt_ring_props: *mut gsi_evt_ring_props, mut client: u32, mut evt_ring_hdl: *mut u64) -> i32 {
    let mut evt_scratch: gsi_evt_scratch = core::mem::zeroed::<gsi_evt_scratch>();
    let mut result: i32 = 0 as i32;
    '__lbl_fail_alloc_evt_ring: {
        result = ((14 as i32)).wrapping_neg();
        (*(evt_ring_props)).intf = (((4 as i32)) as u32);
        (*(evt_ring_props)).intr = (((1 as i32)) as u32);
        if ((((client) < ((((134 as i32)) as u32)))) && (((((client) & ((((1 as i32)) as u32)))) == ((0 as u32))))) {
            (*(evt_ring_props)).re_size = (((8 as i32)) as u32);
        } else {
            (*(evt_ring_props)).re_size = (((16 as i32)) as u32);
        }
        (*(evt_ring_props)).exclusive = ((1 as i32)) != 0;
        (*(evt_ring_props)).err_cb = Some(ipa_gsi_evt_ring_err_cb);
        (*(evt_ring_props)).user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        (*(evt_ring_props)).int_modt = (((32 as i32)) as u16);
        (*(evt_ring_props)).int_modc = (((1 as i32)) as u8);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d GSI evt ring len: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi2_gsi_alloc_evt_ring\0".as_ptr()) as *const u8), (1126 as i32), (*(evt_ring_props)).ring_len);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d GSI evt ring len: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi2_gsi_alloc_evt_ring\0".as_ptr()) as *const u8), (1126 as i32), (*(evt_ring_props)).ring_len);
                    }
                }
            }
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client=%d moderation threshold cycles=%u cnt=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi2_gsi_alloc_evt_ring\0".as_ptr()) as *const u8), (1130 as i32), client, (((*(evt_ring_props)).int_modt) as i32), (((*(evt_ring_props)).int_modc) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client=%d moderation threshold cycles=%u cnt=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi2_gsi_alloc_evt_ring\0".as_ptr()) as *const u8), (1130 as i32), client, (((*(evt_ring_props)).int_modt) as i32), (((*(evt_ring_props)).int_modc) as i32));
                    }
                }
            }
        }
        result = gsi_alloc_evt_ring(evt_ring_props, (*(ipa3_ctx)).gsi_dev_hdl, evt_ring_hdl);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d gsi_alloc_evt_ring result: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi2_gsi_alloc_evt_ring\0".as_ptr()) as *const u8), (1135 as i32), result);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d gsi_alloc_evt_ring result: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi2_gsi_alloc_evt_ring\0".as_ptr()) as *const u8), (1135 as i32), result);
                    }
                }
            }
        }
        if ((result) != ((0 as i32))) {
            break '__lbl_fail_alloc_evt_ring;
        }
        gsi_wdi_evt_scratch::__bf_set_update_ri_moderation_config((((&raw mut (evt_scratch).wdi)) as *mut gsi_wdi_evt_scratch), (((8 as i32)) as u32));
        gsi_wdi_evt_scratch::__bf_set_update_ri_mod_timer_running((((&raw mut (evt_scratch).wdi)) as *mut gsi_wdi_evt_scratch), (0 as u32));
        gsi_wdi_evt_scratch::__bf_set_evt_comp_count((((&raw mut (evt_scratch).wdi)) as *mut gsi_wdi_evt_scratch), (0 as u32));
        gsi_wdi_evt_scratch::__bf_set_last_update_ri((((&raw mut (evt_scratch).wdi)) as *mut gsi_wdi_evt_scratch), (0 as u32));
        gsi_wdi_evt_scratch::__bf_set_resvd1((((&raw mut (evt_scratch).wdi)) as *mut gsi_wdi_evt_scratch), (0 as u32));
        gsi_wdi_evt_scratch::__bf_set_resvd2((((&raw mut (evt_scratch).wdi)) as *mut gsi_wdi_evt_scratch), (0 as u32));
        result = gsi_write_evt_ring_scratch((*(evt_ring_hdl)), evt_scratch);
        if ((result) != ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Error writing WDI event ring scratch: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi2_gsi_alloc_evt_ring\0".as_ptr()) as *const u8), (1148 as i32), result) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Error writing WDI event ring scratch: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi2_gsi_alloc_evt_ring\0".as_ptr()) as *const u8), (1148 as i32), result);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Error writing WDI event ring scratch: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi2_gsi_alloc_evt_ring\0".as_ptr()) as *const u8), (1148 as i32), result);
                        }
                    }
                }
            }
            gsi_dealloc_evt_ring((*(evt_ring_hdl)));
            return ((14 as i32)).wrapping_neg();
        }
    } // label: fail_alloc_evt_ring
    return result;
    0 as i32
}

// source line 1157
unsafe extern "C" fn ipa3_wdi2_gsi_alloc_channel_ring(mut channel_props: *mut gsi_chan_props, mut client: u32, mut chan_hdl: *mut u64, mut evt_ring_hdl: u64) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut ep_cfg: *const ipa_gsi_ep_config = (core::ptr::null_mut::<core::ffi::c_void>() as *const ipa_gsi_ep_config);
    '__lbl_fail_alloc_channel: {
        result = ((14 as i32)).wrapping_neg();
        ep_cfg = ipa_get_gsi_ep_info(client);
        if (!(!(ep_cfg).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Failed getting GSI EP info for client=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi2_gsi_alloc_channel_ring\0".as_ptr()) as *const u8), (1169 as i32), client) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed getting GSI EP info for client=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi2_gsi_alloc_channel_ring\0".as_ptr()) as *const u8), (1169 as i32), client);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed getting GSI EP info for client=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi2_gsi_alloc_channel_ring\0".as_ptr()) as *const u8), (1169 as i32), client);
                        }
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        if ((((client) < ((((134 as i32)) as u32)))) && (((((client) & ((((1 as i32)) as u32)))) == ((0 as u32))))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Client is PROD\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi2_gsi_alloc_channel_ring\0".as_ptr()) as *const u8), (1174 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Client is PROD\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi2_gsi_alloc_channel_ring\0".as_ptr()) as *const u8), (1174 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Client is PROD\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi2_gsi_alloc_channel_ring\0".as_ptr()) as *const u8), (1174 as i32));
                        }
                    }
                }
            }
            (*(channel_props)).dir = (((1 as i32)) as u32);
            (*(channel_props)).re_size = (((16 as i32)) as u32);
        } else {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Client is CONS\0".as_ptr()) as *const u8), ((b"ipa3_wdi2_gsi_alloc_channel_ring\0".as_ptr()) as *const u8), (1178 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Client is CONS\0".as_ptr()) as *const u8), ((b"ipa3_wdi2_gsi_alloc_channel_ring\0".as_ptr()) as *const u8), (1178 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Client is CONS\0".as_ptr()) as *const u8), ((b"ipa3_wdi2_gsi_alloc_channel_ring\0".as_ptr()) as *const u8), (1178 as i32));
                        }
                    }
                }
            }
            (*(channel_props)).dir = (0 as u32);
            (*(channel_props)).re_size = (((8 as i32)) as u32);
        }
        (*(channel_props)).prot = (((4 as i32)) as u32);
        (*(channel_props)).ch_id = (((*(ep_cfg)).ipa_gsi_chan_num) as u8);
        (*(channel_props)).evt_ring_hdl = evt_ring_hdl;
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ch_id: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi2_gsi_alloc_channel_ring\0".as_ptr()) as *const u8), (1187 as i32), (((*(channel_props)).ch_id) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ch_id: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi2_gsi_alloc_channel_ring\0".as_ptr()) as *const u8), (1187 as i32), (((*(channel_props)).ch_id) as i32));
                    }
                }
            }
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d evt_ring_hdl: %ld\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi2_gsi_alloc_channel_ring\0".as_ptr()) as *const u8), (1188 as i32), (*(channel_props)).evt_ring_hdl);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d evt_ring_hdl: %ld\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi2_gsi_alloc_channel_ring\0".as_ptr()) as *const u8), (1188 as i32), (*(channel_props)).evt_ring_hdl);
                    }
                }
            }
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d re_size: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi2_gsi_alloc_channel_ring\0".as_ptr()) as *const u8), (1189 as i32), (*(channel_props)).re_size);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d re_size: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi2_gsi_alloc_channel_ring\0".as_ptr()) as *const u8), (1189 as i32), (*(channel_props)).re_size);
                    }
                }
            }
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Config GSI xfer cb func\0".as_ptr()) as *const u8), ((b"ipa3_wdi2_gsi_alloc_channel_ring\0".as_ptr()) as *const u8), (1190 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Config GSI xfer cb func\0".as_ptr()) as *const u8), ((b"ipa3_wdi2_gsi_alloc_channel_ring\0".as_ptr()) as *const u8), (1190 as i32));
                    }
                }
            }
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d GSI channel ring len: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi2_gsi_alloc_channel_ring\0".as_ptr()) as *const u8), (1191 as i32), (*(channel_props)).ring_len);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d GSI channel ring len: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi2_gsi_alloc_channel_ring\0".as_ptr()) as *const u8), (1191 as i32), (*(channel_props)).ring_len);
                    }
                }
            }
        }
        (*(channel_props)).xfer_cb = (Option::<unsafe extern "C" fn(*mut gsi_chan_xfer_notify)>::None);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d channel ring  base vaddr = 0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi2_gsi_alloc_channel_ring\0".as_ptr()) as *const u8), (1195 as i32), (*(channel_props)).ring_base_vaddr);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d channel ring  base vaddr = 0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi2_gsi_alloc_channel_ring\0".as_ptr()) as *const u8), (1195 as i32), (*(channel_props)).ring_base_vaddr);
                    }
                }
            }
        }
        (*(channel_props)).use_db_eng = (((1 as i32)) as u32);
        (*(channel_props)).max_prefetch = (0 as u32);
        (*(channel_props)).prefetch_mode = (*(ep_cfg)).prefetch_mode;
        (*(channel_props)).low_weight = (((1 as i32)) as u8);
        (*(channel_props)).err_cb = Some(ipa_gsi_chan_err_cb);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Allocating GSI channel\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi2_gsi_alloc_channel_ring\0".as_ptr()) as *const u8), (1203 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Allocating GSI channel\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi2_gsi_alloc_channel_ring\0".as_ptr()) as *const u8), (1203 as i32));
                    }
                }
            }
        }
        result = gsi_alloc_channel(channel_props, (*(ipa3_ctx)).gsi_dev_hdl, chan_hdl);
        if ((result) != ((0 as i32))) {
            break '__lbl_fail_alloc_channel;
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d gsi_chan_hdl: %ld\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi2_gsi_alloc_channel_ring\0".as_ptr()) as *const u8), (1210 as i32), (*(chan_hdl)));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d gsi_chan_hdl: %ld\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi2_gsi_alloc_channel_ring\0".as_ptr()) as *const u8), (1210 as i32), (*(chan_hdl)));
                    }
                }
            }
        }
    } // label: fail_alloc_channel
    return result;
    0 as i32
}

// source line 1217
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_connect_gsi_wdi_pipe(mut r#in: *mut ipa_wdi_in_params, mut out: *mut ipa_wdi_out_params) -> i32 {
    let mut len: u32 = 0 as u32;
    let mut ipa_ep_idx: i32 = 0 as i32;
    let mut num_ring_ele: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    let mut gsi_res: u32 = 0 as u32;
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut ep_cfg_ctrl: ipa_ep_cfg_ctrl = core::mem::zeroed::<ipa_ep_cfg_ctrl>();
    let mut gsi_channel_props: gsi_chan_props = core::mem::zeroed::<gsi_chan_props>();
    let mut gsi_evt_ring_props: gsi_evt_ring_props = core::mem::zeroed::<gsi_evt_ring_props>();
    let mut gsi_scratch: gsi_channel_scratch = core::mem::zeroed::<gsi_channel_scratch>();
    let mut pa: u64 = 0 as u64;
    let mut va: u64 = 0 as u64;
    let mut wifi_rx_ri_addr: u64 = 0 as u64;
    let mut gsi_db_reg_phs_addr_lsb: u32 = 0 as u32;
    let mut gsi_db_reg_phs_addr_msb: u32 = 0 as u32;
    let mut addr_low: u32 = 0 as u32;
    let mut addr_high: u32 = 0 as u32;
    let mut is_evt_rn_db_pcie_addr: bool = false;
    let mut is_txr_rn_db_pcie_addr: bool = false;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut __UNIQUE_ID_x__922: i32 = 0 as i32;
    let mut __UNIQUE_ID_y__923: i32 = 0 as i32;
    let mut __UNIQUE_ID_x__925: i32 = 0 as i32;
    let mut __UNIQUE_ID_y__926: i32 = 0 as i32;
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__2: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_fail: {
        '__lbl_gsi_timeout: {
            '__lbl_ipa_cfg_ep_fail: {
                '__lbl_fail_alloc_evt_ring: {
                    '__lbl_fail_alloc_channel: {
                        '__lbl_fail_write_channel_scratch: {
                            result = ((14 as i32)).wrapping_neg();
                            wifi_rx_ri_addr = (0 as u64);
                            ipa_ep_idx = ipa_get_ep_mapping(((*(r#in)).sys).client);
                            if ((ipa_ep_idx) == (((1 as i32)).wrapping_neg())) {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d fail to alloc EP.\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1239 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to alloc EP.\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1239 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to alloc EP.\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1239 as i32));
                                            }
                                        }
                                    }
                                }
                                break '__lbl_fail;
                            }
                            ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_ep_context);
                            if ((*(ep)).valid) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d EP already allocated.\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1246 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d EP already allocated.\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1246 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d EP already allocated.\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1246 as i32));
                                            }
                                        }
                                    }
                                }
                                break '__lbl_fail;
                            }
                            {
                                (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *mut u8) });
                                (log_info).line = (1250 as i32);
                                (log_info).r#type = (0 as u32);
                                (log_info).id_string = (if ((((((*(r#in)).sys).client) < ((0 as u32)))) || (((((*(r#in)).sys).client) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((((*(r#in)).sys).client) as isize)) });
                                ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                            }
                            memset((((((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_ep_context)) as *mut core::ffi::c_void), (0 as i32), (480u64));
                            memset((((((&raw mut (gsi_evt_ring_props))) as *mut gsi_evt_ring_props)) as *mut core::ffi::c_void), (0 as i32), (128u64));
                            memset((((((&raw mut (gsi_channel_props))) as *mut gsi_chan_props)) as *mut core::ffi::c_void), (0 as i32), (120u64));
                            memset((((((&raw mut (gsi_scratch))) as *mut gsi_channel_scratch)) as *mut core::ffi::c_void), (0 as i32), (24u64));
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client=%d ep=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1257 as i32), ((*(r#in)).sys).client, ipa_ep_idx);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client=%d ep=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1257 as i32), ((*(r#in)).sys).client, ipa_ep_idx);
                                        }
                                    }
                                }
                            }
                            if ((((((*(r#in)).sys).client) < ((((134 as i32)) as u32)))) && (((((((*(r#in)).sys).client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))) {
                                if (*(r#in)).smmu_enabled {
                                    {
                                        (0 as i32);
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d comp_ring_size=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1262 as i32), (((*(r#in)).u).dl_smmu).comp_ring_size);
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d comp_ring_size=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1262 as i32), (((*(r#in)).u).dl_smmu).comp_ring_size);
                                                }
                                            }
                                        }
                                    }
                                    {
                                        (0 as i32);
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ce_ring_size=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1263 as i32), (((*(r#in)).u).dl_smmu).ce_ring_size);
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ce_ring_size=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1263 as i32), (((*(r#in)).u).dl_smmu).ce_ring_size);
                                                }
                                            }
                                        }
                                    }
                                    {
                                        (0 as i32);
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ce_ring_doorbell_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1265 as i32), (((&raw mut (((*(r#in)).u).dl_smmu).ce_door_bell_pa)) as *mut u64));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ce_ring_doorbell_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1265 as i32), (((&raw mut (((*(r#in)).u).dl_smmu).ce_door_bell_pa)) as *mut u64));
                                                }
                                            }
                                        }
                                    }
                                    {
                                        (0 as i32);
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d num_tx_buffers=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1267 as i32), (((*(r#in)).u).dl_smmu).num_tx_buffers);
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d num_tx_buffers=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1267 as i32), (((*(r#in)).u).dl_smmu).num_tx_buffers);
                                                }
                                            }
                                        }
                                    }
                                } else {
                                    {
                                        (0 as i32);
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d comp_ring_base_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1270 as i32), (((&raw mut (((*(r#in)).u).dl).comp_ring_base_pa)) as *mut u64));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d comp_ring_base_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1270 as i32), (((&raw mut (((*(r#in)).u).dl).comp_ring_base_pa)) as *mut u64));
                                                }
                                            }
                                        }
                                    }
                                    {
                                        (0 as i32);
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d comp_ring_size=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1271 as i32), (((*(r#in)).u).dl).comp_ring_size);
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d comp_ring_size=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1271 as i32), (((*(r#in)).u).dl).comp_ring_size);
                                                }
                                            }
                                        }
                                    }
                                    {
                                        (0 as i32);
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ce_ring_base_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1273 as i32), (((&raw mut (((*(r#in)).u).dl).ce_ring_base_pa)) as *mut u64));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ce_ring_base_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1273 as i32), (((&raw mut (((*(r#in)).u).dl).ce_ring_base_pa)) as *mut u64));
                                                }
                                            }
                                        }
                                    }
                                    {
                                        (0 as i32);
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ce_ring_size=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1274 as i32), (((*(r#in)).u).dl).ce_ring_size);
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ce_ring_size=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1274 as i32), (((*(r#in)).u).dl).ce_ring_size);
                                                }
                                            }
                                        }
                                    }
                                    {
                                        (0 as i32);
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ce_ring_doorbell_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1276 as i32), (((&raw mut (((*(r#in)).u).dl).ce_door_bell_pa)) as *mut u64));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ce_ring_doorbell_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1276 as i32), (((&raw mut (((*(r#in)).u).dl).ce_door_bell_pa)) as *mut u64));
                                                }
                                            }
                                        }
                                    }
                                    {
                                        (0 as i32);
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d num_tx_buffers=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1277 as i32), (((*(r#in)).u).dl).num_tx_buffers);
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d num_tx_buffers=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1277 as i32), (((*(r#in)).u).dl).num_tx_buffers);
                                                }
                                            }
                                        }
                                    }
                                }
                            } else {
                                if (*(r#in)).smmu_enabled {
                                    {
                                        (0 as i32);
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rx_ring_size=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1282 as i32), (((*(r#in)).u).ul_smmu).rdy_ring_size);
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rx_ring_size=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1282 as i32), (((*(r#in)).u).ul_smmu).rdy_ring_size);
                                                }
                                            }
                                        }
                                    }
                                    {
                                        (0 as i32);
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rx_ring_rp_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1284 as i32), (((&raw mut (((*(r#in)).u).ul_smmu).rdy_ring_rp_pa)) as *mut u64));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rx_ring_rp_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1284 as i32), (((&raw mut (((*(r#in)).u).ul_smmu).rdy_ring_rp_pa)) as *mut u64));
                                                }
                                            }
                                        }
                                    }
                                    {
                                        (0 as i32);
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rx_comp_ring_size=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1286 as i32), (((*(r#in)).u).ul_smmu).rdy_comp_ring_size);
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rx_comp_ring_size=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1286 as i32), (((*(r#in)).u).ul_smmu).rdy_comp_ring_size);
                                                }
                                            }
                                        }
                                    }
                                    {
                                        (0 as i32);
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rx_comp_ring_wp_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1288 as i32), (((&raw mut (((*(r#in)).u).ul_smmu).rdy_comp_ring_wp_pa)) as *mut u64));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rx_comp_ring_wp_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1288 as i32), (((&raw mut (((*(r#in)).u).ul_smmu).rdy_comp_ring_wp_pa)) as *mut u64));
                                                }
                                            }
                                        }
                                    }
                                    ((*(ipa3_ctx)).wdi2_ctx).rdy_ring_rp_pa = (((*(r#in)).u).ul_smmu).rdy_ring_rp_pa;
                                    ((*(ipa3_ctx)).wdi2_ctx).rdy_ring_size = (((*(r#in)).u).ul_smmu).rdy_ring_size;
                                    ((*(ipa3_ctx)).wdi2_ctx).rdy_comp_ring_wp_pa = (((*(r#in)).u).ul_smmu).rdy_comp_ring_wp_pa;
                                    ((*(ipa3_ctx)).wdi2_ctx).rdy_comp_ring_size = (((*(r#in)).u).ul_smmu).rdy_comp_ring_size;
                                } else {
                                    {
                                        (0 as i32);
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rx_ring_base_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1299 as i32), (((&raw mut (((*(r#in)).u).ul).rdy_ring_base_pa)) as *mut u64));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rx_ring_base_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1299 as i32), (((&raw mut (((*(r#in)).u).ul).rdy_ring_base_pa)) as *mut u64));
                                                }
                                            }
                                        }
                                    }
                                    {
                                        (0 as i32);
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rx_ring_size=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1301 as i32), (((*(r#in)).u).ul).rdy_ring_size);
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rx_ring_size=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1301 as i32), (((*(r#in)).u).ul).rdy_ring_size);
                                                }
                                            }
                                        }
                                    }
                                    {
                                        (0 as i32);
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rx_ring_rp_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1303 as i32), (((&raw mut (((*(r#in)).u).ul).rdy_ring_rp_pa)) as *mut u64));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rx_ring_rp_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1303 as i32), (((&raw mut (((*(r#in)).u).ul).rdy_ring_rp_pa)) as *mut u64));
                                                }
                                            }
                                        }
                                    }
                                    {
                                        (0 as i32);
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rx_comp_ring_base_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1305 as i32), (((&raw mut (((*(r#in)).u).ul).rdy_comp_ring_base_pa)) as *mut u64));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rx_comp_ring_base_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1305 as i32), (((&raw mut (((*(r#in)).u).ul).rdy_comp_ring_base_pa)) as *mut u64));
                                                }
                                            }
                                        }
                                    }
                                    {
                                        (0 as i32);
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rx_comp_ring_size=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1307 as i32), (((*(r#in)).u).ul).rdy_comp_ring_size);
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rx_comp_ring_size=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1307 as i32), (((*(r#in)).u).ul).rdy_comp_ring_size);
                                                }
                                            }
                                        }
                                    }
                                    {
                                        (0 as i32);
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rx_comp_ring_wp_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1309 as i32), (((&raw mut (((*(r#in)).u).ul).rdy_comp_ring_wp_pa)) as *mut u64));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rx_comp_ring_wp_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1309 as i32), (((&raw mut (((*(r#in)).u).ul).rdy_comp_ring_wp_pa)) as *mut u64));
                                                }
                                            }
                                        }
                                    }
                                    ((*(ipa3_ctx)).wdi2_ctx).rdy_ring_base_pa = (((*(r#in)).u).ul).rdy_ring_base_pa;
                                    ((*(ipa3_ctx)).wdi2_ctx).rdy_ring_rp_pa = (((*(r#in)).u).ul).rdy_ring_rp_pa;
                                    ((*(ipa3_ctx)).wdi2_ctx).rdy_ring_size = (((*(r#in)).u).ul).rdy_ring_size;
                                    ((*(ipa3_ctx)).wdi2_ctx).rdy_comp_ring_base_pa = (((*(r#in)).u).ul).rdy_comp_ring_base_pa;
                                    ((*(ipa3_ctx)).wdi2_ctx).rdy_comp_ring_wp_pa = (((*(r#in)).u).ul).rdy_comp_ring_wp_pa;
                                    ((*(ipa3_ctx)).wdi2_ctx).rdy_comp_ring_size = (((*(r#in)).u).ul).rdy_comp_ring_size;
                                }
                            }
                            if ((((((*(r#in)).sys).client) < ((((134 as i32)) as u32)))) && (((((((*(r#in)).sys).client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))) {
                                len = (if ((((*(r#in)).smmu_enabled) as i32)) != 0 { (((*(r#in)).u).dl_smmu).comp_ring_size } else { (((*(r#in)).u).dl).comp_ring_size });
                                {
                                    (0 as i32);
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d TX ring smmu_en=%d ring_size=%d %d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1330 as i32), (((*(r#in)).smmu_enabled) as i32), (((*(r#in)).u).dl_smmu).comp_ring_size, (((*(r#in)).u).dl).comp_ring_size);
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d TX ring smmu_en=%d ring_size=%d %d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1330 as i32), (((*(r#in)).smmu_enabled) as i32), (((*(r#in)).u).dl_smmu).comp_ring_size, (((*(r#in)).u).dl).comp_ring_size);
                                            }
                                        }
                                    }
                                }
                                if (ipa_create_gsi_smmu_mapping((8 as i32), (*(r#in)).smmu_enabled, (((*(r#in)).u).dl).comp_ring_base_pa, (((&raw mut (((*(r#in)).u).dl_smmu).comp_ring)) as *mut sg_table), ((len) as u64), ((0 as i32)) != 0, (((&raw mut (va))) as *mut u64))) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d fail to create gsi mapping TX ring.\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1338 as i32)) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to create gsi mapping TX ring.\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1338 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to create gsi mapping TX ring.\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1338 as i32));
                                                }
                                            }
                                        }
                                    }
                                    result = ((12 as i32)).wrapping_neg();
                                    break '__lbl_gsi_timeout;
                                }
                                (gsi_channel_props).ring_base_addr = va;
                                (gsi_channel_props).ring_base_vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                                (gsi_channel_props).ring_len = len;
                                len = (if ((((*(r#in)).smmu_enabled) as i32)) != 0 { (((*(r#in)).u).dl_smmu).ce_ring_size } else { (((*(r#in)).u).dl).ce_ring_size });
                                {
                                    (0 as i32);
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d CE ring smmu_en=%d ring_size=%d %d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1351 as i32), (((*(r#in)).smmu_enabled) as i32), (((*(r#in)).u).dl_smmu).ce_ring_size, (((*(r#in)).u).dl).ce_ring_size);
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d CE ring smmu_en=%d ring_size=%d %d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1351 as i32), (((*(r#in)).smmu_enabled) as i32), (((*(r#in)).u).dl_smmu).ce_ring_size, (((*(r#in)).u).dl).ce_ring_size);
                                            }
                                        }
                                    }
                                }
                                if (ipa_create_gsi_smmu_mapping((9 as i32), (*(r#in)).smmu_enabled, (((*(r#in)).u).dl).ce_ring_base_pa, (((&raw mut (((*(r#in)).u).dl_smmu).ce_ring)) as *mut sg_table), ((len) as u64), ((0 as i32)) != 0, (((&raw mut (va))) as *mut u64))) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d fail to create gsi mapping CE ring.\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1361 as i32)) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to create gsi mapping CE ring.\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1361 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to create gsi mapping CE ring.\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1361 as i32));
                                                }
                                            }
                                        }
                                    }
                                    result = ((12 as i32)).wrapping_neg();
                                    break '__lbl_gsi_timeout;
                                }
                                (gsi_evt_ring_props).ring_base_addr = va;
                                (gsi_evt_ring_props).ring_base_vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                                (gsi_evt_ring_props).ring_len = len;
                                pa = (if ((((*(r#in)).smmu_enabled) as i32)) != 0 { (((*(r#in)).u).dl_smmu).ce_door_bell_pa } else { (((*(r#in)).u).dl).ce_door_bell_pa });
                                if (ipa_create_gsi_smmu_mapping((10 as i32), (*(r#in)).smmu_enabled, pa, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table), (((4 as i32)) as u64), ((1 as i32)) != 0, (((&raw mut (va))) as *mut u64))) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d fail to create gsi mapping CE DB.\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1377 as i32)) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to create gsi mapping CE DB.\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1377 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to create gsi mapping CE DB.\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1377 as i32));
                                                }
                                            }
                                        }
                                    }
                                    result = ((12 as i32)).wrapping_neg();
                                    break '__lbl_gsi_timeout;
                                }
                                (gsi_evt_ring_props).rp_update_addr = va;
                            } else {
                                len = (if ((((*(r#in)).smmu_enabled) as i32)) != 0 { (((*(r#in)).u).ul_smmu).rdy_ring_size } else { (((*(r#in)).u).ul).rdy_ring_size });
                                {
                                    (0 as i32);
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d RX ring smmu_en=%d ring_size=%d %d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1388 as i32), (((*(r#in)).smmu_enabled) as i32), (((*(r#in)).u).ul_smmu).rdy_ring_size, (((*(r#in)).u).ul).rdy_ring_size);
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d RX ring smmu_en=%d ring_size=%d %d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1388 as i32), (((*(r#in)).smmu_enabled) as i32), (((*(r#in)).u).ul_smmu).rdy_ring_size, (((*(r#in)).u).ul).rdy_ring_size);
                                            }
                                        }
                                    }
                                }
                                if (ipa_create_gsi_smmu_mapping((0 as i32), (*(r#in)).smmu_enabled, (((*(r#in)).u).ul).rdy_ring_base_pa, (((&raw mut (((*(r#in)).u).ul_smmu).rdy_ring)) as *mut sg_table), ((len) as u64), ((0 as i32)) != 0, (((&raw mut (va))) as *mut u64))) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d fail to create gsi RX ring.\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1396 as i32)) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to create gsi RX ring.\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1396 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to create gsi RX ring.\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1396 as i32));
                                                }
                                            }
                                        }
                                    }
                                    result = ((12 as i32)).wrapping_neg();
                                    break '__lbl_gsi_timeout;
                                }
                                (gsi_channel_props).ring_base_addr = va;
                                (gsi_channel_props).ring_base_vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                                (gsi_channel_props).ring_len = len;
                                len = (if ((((*(r#in)).smmu_enabled) as i32)) != 0 { (((*(r#in)).u).ul_smmu).rdy_comp_ring_size } else { (((*(r#in)).u).ul).rdy_comp_ring_size });
                                {
                                    (0 as i32);
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d RX ring smmu_en=%d comp_ring_size=%d %d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1409 as i32), (((*(r#in)).smmu_enabled) as i32), (((*(r#in)).u).ul_smmu).rdy_comp_ring_size, (((*(r#in)).u).ul).rdy_comp_ring_size);
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d RX ring smmu_en=%d comp_ring_size=%d %d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1409 as i32), (((*(r#in)).smmu_enabled) as i32), (((*(r#in)).u).ul_smmu).rdy_comp_ring_size, (((*(r#in)).u).ul).rdy_comp_ring_size);
                                            }
                                        }
                                    }
                                }
                                if (ipa_create_gsi_smmu_mapping((2 as i32), (*(r#in)).smmu_enabled, (((*(r#in)).u).ul).rdy_comp_ring_base_pa, (((&raw mut (((*(r#in)).u).ul_smmu).rdy_comp_ring)) as *mut sg_table), ((len) as u64), ((0 as i32)) != 0, (((&raw mut (va))) as *mut u64))) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d fail to create gsi RX comp_ring.\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1418 as i32)) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to create gsi RX comp_ring.\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1418 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to create gsi RX comp_ring.\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1418 as i32));
                                                }
                                            }
                                        }
                                    }
                                    result = ((12 as i32)).wrapping_neg();
                                    break '__lbl_gsi_timeout;
                                }
                                (gsi_evt_ring_props).ring_base_addr = va;
                                pa = (if ((((*(r#in)).smmu_enabled) as i32)) != 0 { (((*(r#in)).u).ul_smmu).rdy_ring_rp_pa } else { (((*(r#in)).u).ul).rdy_ring_rp_pa });
                                if (ipa_create_gsi_smmu_mapping((1 as i32), (*(r#in)).smmu_enabled, pa, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table), (((4 as i32)) as u64), ((0 as i32)) != 0, (((&raw mut (wifi_rx_ri_addr))) as *mut u64))) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d fail to create gsi RX rng RP\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1432 as i32)) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to create gsi RX rng RP\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1432 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to create gsi RX rng RP\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1432 as i32));
                                                }
                                            }
                                        }
                                    }
                                    result = ((12 as i32)).wrapping_neg();
                                    break '__lbl_gsi_timeout;
                                }
                                (gsi_evt_ring_props).ring_base_vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                                (gsi_evt_ring_props).ring_len = len;
                                pa = (if ((((*(r#in)).smmu_enabled) as i32)) != 0 { (((*(r#in)).u).ul_smmu).rdy_comp_ring_wp_pa } else { (((*(r#in)).u).ul).rdy_comp_ring_wp_pa });
                                if (ipa_create_gsi_smmu_mapping((3 as i32), (*(r#in)).smmu_enabled, pa, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table), (((4 as i32)) as u64), ((0 as i32)) != 0, (((&raw mut (va))) as *mut u64))) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d fail to create gsi RX comp_rng WP\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1449 as i32)) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to create gsi RX comp_rng WP\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1449 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to create gsi RX comp_rng WP\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1449 as i32));
                                                }
                                            }
                                        }
                                    }
                                    result = ((12 as i32)).wrapping_neg();
                                    break '__lbl_gsi_timeout;
                                }
                                (gsi_evt_ring_props).rp_update_addr = va;
                            }
                            (*(ep)).valid = (1 as i32);
                            (*(ep)).client = ((*(r#in)).sys).client;
                            (*(ep)).keep_ipa_awake = ((*(r#in)).sys).keep_ipa_awake;
                            (*(ep)).skip_ep_cfg = ((*(r#in)).sys).skip_ep_cfg;
                            (*(ep)).client_notify = ((*(r#in)).sys).notify;
                            (*(ep)).r#priv = ((*(r#in)).sys).r#priv;
                            if ((((((*(r#in)).sys).client) < ((((134 as i32)) as u32)))) && (((((((*(r#in)).sys).client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))) {
                                ((((*(r#in)).sys).ipa_ep_cfg).aggr).aggr_en = (((1 as i32)) as u32);
                                ((((*(r#in)).sys).ipa_ep_cfg).aggr).aggr = (((4 as i32)) as u32);
                                ((((*(r#in)).sys).ipa_ep_cfg).aggr).aggr_pkt_limit = (((1 as i32)) as u32);
                                ((((*(r#in)).sys).ipa_ep_cfg).aggr).aggr_byte_limit = (((2 as i32)) as u32);
                                ((((*(r#in)).sys).ipa_ep_cfg).aggr).aggr_hard_byte_limit_en = (((1 as i32)) as u32);
                            }
                            if (!((*(ep)).skip_ep_cfg)) {
                                if (ipa3_cfg_ep(((ipa_ep_idx) as u32), (((((&raw mut ((*(r#in)).sys).ipa_ep_cfg)) as *mut ipa_ep_cfg)) as *const ipa_ep_cfg))) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d fail to configure EP.\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1473 as i32)) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to configure EP.\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1473 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to configure EP.\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1473 as i32));
                                                }
                                            }
                                        }
                                    }
                                    break '__lbl_ipa_cfg_ep_fail;
                                }
                                {
                                    (0 as i32);
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ep configuration successful\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1476 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ep configuration successful\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1476 as i32));
                                            }
                                        }
                                    }
                                }
                            } else {
                                {
                                    (0 as i32);
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Skipping endpoint configuration.\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1478 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Skipping endpoint configuration.\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1478 as i32));
                                            }
                                        }
                                    }
                                }
                            }
                            result = ipa3_wdi2_gsi_alloc_evt_ring((((&raw mut (gsi_evt_ring_props))) as *mut gsi_evt_ring_props), ((*(r#in)).sys).client, (((&raw mut (*(ep)).gsi_evt_ring_hdl)) as *mut u64));
                            if (result) != 0 {
                                break '__lbl_fail_alloc_evt_ring;
                            }
                            is_evt_rn_db_pcie_addr = ((if ((((((*(r#in)).sys).client) < ((((134 as i32)) as u32)))) && (((((((*(r#in)).sys).client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))) { (((((*(r#in)).u).dl).is_evt_rn_db_pcie_addr) as i32) } else { (((((*(r#in)).u).ul).is_evt_rn_db_pcie_addr) as i32) })) != 0;
                            if ((((((*(r#in)).sys).client) < ((((134 as i32)) as u32)))) && (((((((*(r#in)).sys).client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))) {
                                is_evt_rn_db_pcie_addr = ((if ((((*(r#in)).smmu_enabled) as i32)) != 0 { (((((*(r#in)).u).dl_smmu).is_evt_rn_db_pcie_addr) as i32) } else { (((((*(r#in)).u).dl).is_evt_rn_db_pcie_addr) as i32) })) != 0;
                                (gsi_evt_ring_props).rp_update_addr = (if ((((*(r#in)).smmu_enabled) as i32)) != 0 { (((*(r#in)).u).dl_smmu).ce_door_bell_pa } else { (((*(r#in)).u).dl).ce_door_bell_pa });
                            } else {
                                is_evt_rn_db_pcie_addr = ((if ((((*(r#in)).smmu_enabled) as i32)) != 0 { (((((*(r#in)).u).ul_smmu).is_evt_rn_db_pcie_addr) as i32) } else { (((((*(r#in)).u).ul).is_evt_rn_db_pcie_addr) as i32) })) != 0;
                                (gsi_evt_ring_props).rp_update_addr = (if ((((*(r#in)).smmu_enabled) as i32)) != 0 { (((*(r#in)).u).ul_smmu).rdy_comp_ring_wp_pa } else { (((*(r#in)).u).ul).rdy_comp_ring_wp_pa });
                            }
                            if (!((*(r#in)).smmu_enabled)) {
                                {
                                    (0 as i32);
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d smmu disabled\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1506 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d smmu disabled\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1506 as i32));
                                            }
                                        }
                                    }
                                }
                                if ((((is_evt_rn_db_pcie_addr) as i32)) == ((1 as i32))) {
                                    (0 as i32);
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d is_evt_rn_db_pcie_addr is PCIE addr\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1508 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d is_evt_rn_db_pcie_addr is PCIE addr\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1508 as i32));
                                            }
                                        }
                                    }
                                } else {
                                    (0 as i32);
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d is_evt_rn_db_pcie_addr is DDR addr\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1510 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d is_evt_rn_db_pcie_addr is DDR addr\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1510 as i32));
                                            }
                                        }
                                    }
                                }
                                addr_low = (((gsi_evt_ring_props).rp_update_addr) as u32);
                                addr_high = (((((gsi_evt_ring_props).rp_update_addr) >> (((32 as i32)) as u32))) as u32);
                            } else {
                                {
                                    (0 as i32);
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d smmu enabled\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1515 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d smmu enabled\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1515 as i32));
                                            }
                                        }
                                    }
                                }
                                if ((((is_evt_rn_db_pcie_addr) as i32)) == ((1 as i32))) {
                                    (0 as i32);
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d is_evt_rn_db_pcie_addr is PCIE addr\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1517 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d is_evt_rn_db_pcie_addr is PCIE addr\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1517 as i32));
                                            }
                                        }
                                    }
                                } else {
                                    (0 as i32);
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d is_evt_rn_db_pcie_addr is DDR addr\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1519 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d is_evt_rn_db_pcie_addr is DDR addr\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1519 as i32));
                                            }
                                        }
                                    }
                                }
                                if ((((((*(r#in)).sys).client) < ((((134 as i32)) as u32)))) && (((((((*(r#in)).sys).client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))) {
                                    if (ipa_create_gsi_smmu_mapping((10 as i32), ((1 as i32)) != 0, (gsi_evt_ring_props).rp_update_addr, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table), (((4 as i32)) as u64), ((1 as i32)) != 0, (((&raw mut (va))) as *mut u64))) != 0 {
                                        {
                                            { {
}
_printk(((b"\x013ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1525 as i32)) };
                                            if !(ipa3_ctx).is_null() {
                                                {
                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1525 as i32));
                                                    }
                                                }
                                                {
                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1525 as i32));
                                                    }
                                                }
                                            }
                                        }
                                        result = ((14 as i32)).wrapping_neg();
                                        break '__lbl_fail_alloc_evt_ring;
                                    }
                                } else {
                                    if (ipa_create_gsi_smmu_mapping((3 as i32), ((1 as i32)) != 0, (gsi_evt_ring_props).rp_update_addr, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table), (((4 as i32)) as u64), ((1 as i32)) != 0, (((&raw mut (va))) as *mut u64))) != 0 {
                                        {
                                            { {
}
_printk(((b"\x013ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1534 as i32)) };
                                            if !(ipa3_ctx).is_null() {
                                                {
                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1534 as i32));
                                                    }
                                                }
                                                {
                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1534 as i32));
                                                    }
                                                }
                                            }
                                        }
                                        result = ((14 as i32)).wrapping_neg();
                                        break '__lbl_fail_alloc_evt_ring;
                                    }
                                }
                                addr_low = ((va) as u32);
                                addr_high = ((((va) >> (((32 as i32)) as u32))) as u32);
                            }
                            if (((!(ipa3_is_msm_device()))) && (((((*(r#in)).smmu_enabled) as i32)) != 0)) {
                                if ((((is_evt_rn_db_pcie_addr) as i32)) == ((1 as i32))) {
                                    addr_low = (((gsi_evt_ring_props).rp_update_addr) as u32);
                                    addr_high = (((((gsi_evt_ring_props).rp_update_addr) >> (((32 as i32)) as u32))) as u32);
                                }
                            }
                            if (((!(ipa3_is_msm_device()))) && ((((is_evt_rn_db_pcie_addr) as i32)) != 0)) {
                                { let __old = addr_high; let __nv = (__old | ((((256 as i32)) as u32))); addr_high = __nv; __nv };
                            }
                            gsi_wdi3_write_evt_ring_db((*(ep)).gsi_evt_ring_hdl, addr_low, addr_high);
                            ((*(ep)).gsi_mem_info).evt_ring_len = (gsi_evt_ring_props).ring_len;
                            ((*(ep)).gsi_mem_info).evt_ring_base_addr = (gsi_evt_ring_props).ring_base_addr;
                            ((*(ep)).gsi_mem_info).evt_ring_base_vaddr = (gsi_evt_ring_props).ring_base_vaddr;
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d evt ring len: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1581 as i32), ((*(ep)).gsi_mem_info).evt_ring_len) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d evt ring len: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1581 as i32), ((*(ep)).gsi_mem_info).evt_ring_len);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d evt ring len: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1581 as i32), ((*(ep)).gsi_mem_info).evt_ring_len);
                                        }
                                    }
                                }
                            }
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d element size: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1582 as i32), (gsi_evt_ring_props).re_size) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d element size: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1582 as i32), (gsi_evt_ring_props).re_size);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d element size: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1582 as i32), (gsi_evt_ring_props).re_size);
                                        }
                                    }
                                }
                            }
                            result = ipa3_wdi2_gsi_alloc_channel_ring((((&raw mut (gsi_channel_props))) as *mut gsi_chan_props), ((*(r#in)).sys).client, (((&raw mut (*(ep)).gsi_chan_hdl)) as *mut u64), (*(ep)).gsi_evt_ring_hdl);
                            if (result) != 0 {
                                break '__lbl_fail_alloc_channel;
                            }
                            if ((((((*(r#in)).sys).client) < ((((134 as i32)) as u32)))) && (((((((*(r#in)).sys).client) & ((((1 as i32)) as u32)))) == ((0 as u32))))) {
                                memset((((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *mut core::ffi::c_void), (0 as i32), (2u64));
                                (ep_cfg_ctrl).ipa_ep_delay = ((1 as i32)) != 0;
                                ipa_cfg_ep_ctrl(((ipa_ep_idx) as u32), (((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *const ipa_ep_cfg_ctrl));
                            }
                            ((*(ep)).gsi_mem_info).chan_ring_len = (gsi_channel_props).ring_len;
                            ((*(ep)).gsi_mem_info).chan_ring_base_addr = (gsi_channel_props).ring_base_addr;
                            ((*(ep)).gsi_mem_info).chan_ring_base_vaddr = (gsi_channel_props).ring_base_vaddr;
                            num_ring_ele = (({ let __a: u32 = ((*(ep)).gsi_mem_info).evt_ring_len; let __b: u32 = (gsi_evt_ring_props).re_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d UPDATE_RI_MODERATION_THRESHOLD: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1602 as i32), num_ring_ele) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d UPDATE_RI_MODERATION_THRESHOLD: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1602 as i32), num_ring_ele);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d UPDATE_RI_MODERATION_THRESHOLD: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1602 as i32), num_ring_ele);
                                        }
                                    }
                                }
                            }
                            if (((*(ipa3_ctx)).ipa_hw_type) < ((((18 as i32)) as u32))) {
                                if ((((((*(r#in)).sys).client) < ((((134 as i32)) as u32)))) && (((((((*(r#in)).sys).client) & ((((1 as i32)) as u32)))) == ((0 as u32))))) {
                                    is_txr_rn_db_pcie_addr = ((if ((((*(r#in)).smmu_enabled) as i32)) != 0 { (((((*(r#in)).u).ul_smmu).is_txr_rn_db_pcie_addr) as i32) } else { (((((*(r#in)).u).ul).is_txr_rn_db_pcie_addr) as i32) })) != 0;
                                    if (!((*(r#in)).smmu_enabled)) {
                                        {
                                            (0 as i32);
                                            if !(ipa3_ctx).is_null() {
                                                {
                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d smmu disabled\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1610 as i32));
                                                    }
                                                }
                                                {
                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d smmu disabled\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1610 as i32));
                                                    }
                                                }
                                            }
                                        }
                                        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).wdi2_new)) as *mut gsi_wdi2_channel_scratch_new)).wifi_rx_ri_addr_low)) as *mut u32, (((((((*(r#in)).u).ul).rdy_ring_rp_pa) & ((((4294967295 as u32)) as u64)))) as u32));
                                        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).wdi2_new)) as *mut gsi_wdi2_channel_scratch_new)).wifi_rx_ri_addr_high)) as *mut u32, (((((((((*(r#in)).u).ul).rdy_ring_rp_pa) & ((((4503595332403200 as i64)) as u64)))) >> (((32 as i32)) as u32))) as u32));
                                    } else {
                                        {
                                            (0 as i32);
                                            if !(ipa3_ctx).is_null() {
                                                {
                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d smmu eabled\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1617 as i32));
                                                    }
                                                }
                                                {
                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d smmu eabled\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1617 as i32));
                                                    }
                                                }
                                            }
                                        }
                                        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).wdi)) as *mut gsi_wdi_channel_scratch)).wifi_rx_ri_addr_low)) as *mut u32, ((((wifi_rx_ri_addr) & ((((4294967295 as u32)) as u64)))) as u32));
                                        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).wdi)) as *mut gsi_wdi_channel_scratch)).wifi_rx_ri_addr_high)) as *mut u32, ((((((wifi_rx_ri_addr) & ((((4503595332403200 as i64)) as u64)))) >> (((32 as i32)) as u32))) as u32));
                                    }
                                    if (((!(ipa3_is_msm_device()))) && (((((*(r#in)).smmu_enabled) as i32)) != 0)) {
                                        if ((((is_txr_rn_db_pcie_addr) as i32)) == ((1 as i32))) {
                                            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).wdi2_new)) as *mut gsi_wdi2_channel_scratch_new)).wifi_rx_ri_addr_low)) as *mut u32, (((((((*(r#in)).u).ul_smmu).rdy_ring_rp_pa) & ((((4294967295 as u32)) as u64)))) as u32));
                                            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).wdi2_new)) as *mut gsi_wdi2_channel_scratch_new)).wifi_rx_ri_addr_high)) as *mut u32, (((((((((*(r#in)).u).ul_smmu).rdy_ring_rp_pa) & ((((4503595332403200 as i64)) as u64)))) >> (((32 as i32)) as u32))) as u32));
                                        }
                                    }
                                    if (((!(ipa3_is_msm_device()))) && ((((is_txr_rn_db_pcie_addr) as i32)) != 0)) {
                                        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).wdi2_new)) as *mut gsi_wdi2_channel_scratch_new)).wifi_rx_ri_addr_high)) as *mut u32, ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).wdi2_new)) as *mut gsi_wdi2_channel_scratch_new)).wifi_rx_ri_addr_high)) as *const u32)) | ((((256 as i32)) as u32))));
                                    }
                                    gsi_wdi_channel_scratch::__bf_set_wdi_rx_vdev_id((((&raw mut (gsi_scratch).wdi)) as *mut gsi_wdi_channel_scratch), (((255 as i32)) as u32));
                                    gsi_wdi_channel_scratch::__bf_set_wdi_rx_fw_desc((((&raw mut (gsi_scratch).wdi)) as *mut gsi_wdi_channel_scratch), (((255 as i32)) as u32));
                                    gsi_wdi_channel_scratch::__bf_set_endp_metadatareg_offset((((&raw mut (gsi_scratch).wdi)) as *mut gsi_wdi_channel_scratch), { let __a: u32 = ipahal_get_reg_mn_ofst((((60 as i32)) as u32), (0 as u32), ((ipa_ep_idx) as u32)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
                                    gsi_wdi_channel_scratch::__bf_set_qmap_id((((&raw mut (gsi_scratch).wdi)) as *mut gsi_wdi_channel_scratch), (0 as u32));
                                }
                                gsi_wdi_channel_scratch::__bf_set_update_ri_moderation_threshold((((&raw mut (gsi_scratch).wdi)) as *mut gsi_wdi_channel_scratch), (({ let mut __UNIQUE_ID_x__922: i32 = (8 as i32);
let mut __UNIQUE_ID_y__923: i32 = num_ring_ele;
{
    {
    }
}
(if ((__UNIQUE_ID_x__922) < (__UNIQUE_ID_y__923)) { __UNIQUE_ID_x__922 } else { __UNIQUE_ID_y__923 }) }) as u32));
                                gsi_wdi_channel_scratch::__bf_set_update_ri_moderation_counter((((&raw mut (gsi_scratch).wdi)) as *mut gsi_wdi_channel_scratch), (0 as u32));
                                gsi_wdi_channel_scratch::__bf_set_wdi_rx_tre_proc_in_progress((((&raw mut (gsi_scratch).wdi)) as *mut gsi_wdi_channel_scratch), (0 as u32));
                            } else {
                                if ((((((*(r#in)).sys).client) < ((((134 as i32)) as u32)))) && (((((((*(r#in)).sys).client) & ((((1 as i32)) as u32)))) == ((0 as u32))))) {
                                    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).wdi2_new)) as *mut gsi_wdi2_channel_scratch_new)).wifi_rx_ri_addr_low)) as *mut u32, ((((wifi_rx_ri_addr) & ((((4294967295 as u32)) as u64)))) as u32));
                                    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).wdi2_new)) as *mut gsi_wdi2_channel_scratch_new)).wifi_rx_ri_addr_high)) as *mut u32, ((((((wifi_rx_ri_addr) & ((((4503595332403200 as i64)) as u64)))) >> (((32 as i32)) as u32))) as u32));
                                    gsi_wdi2_channel_scratch_new::__bf_set_wdi_rx_vdev_id((((&raw mut (gsi_scratch).wdi2_new)) as *mut gsi_wdi2_channel_scratch_new), (((255 as i32)) as u32));
                                    gsi_wdi2_channel_scratch_new::__bf_set_wdi_rx_fw_desc((((&raw mut (gsi_scratch).wdi2_new)) as *mut gsi_wdi2_channel_scratch_new), (((255 as i32)) as u32));
                                    gsi_wdi2_channel_scratch_new::__bf_set_endp_metadatareg_offset((((&raw mut (gsi_scratch).wdi2_new)) as *mut gsi_wdi2_channel_scratch_new), { let __a: u32 = ipahal_get_reg_mn_ofst((((60 as i32)) as u32), (0 as u32), ((ipa_ep_idx) as u32)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
                                    gsi_wdi2_channel_scratch_new::__bf_set_qmap_id((((&raw mut (gsi_scratch).wdi2_new)) as *mut gsi_wdi2_channel_scratch_new), (0 as u32));
                                }
                                gsi_wdi2_channel_scratch_new::__bf_set_update_ri_moderation_threshold((((&raw mut (gsi_scratch).wdi2_new)) as *mut gsi_wdi2_channel_scratch_new), (({ let mut __UNIQUE_ID_x__925: i32 = (8 as i32);
let mut __UNIQUE_ID_y__926: i32 = num_ring_ele;
{
    {
    }
}
(if ((__UNIQUE_ID_x__925) < (__UNIQUE_ID_y__926)) { __UNIQUE_ID_x__925 } else { __UNIQUE_ID_y__926 }) }) as u32));
                                gsi_wdi2_channel_scratch_new::__bf_set_update_ri_moderation_counter((((&raw mut (gsi_scratch).wdi2_new)) as *mut gsi_wdi2_channel_scratch_new), (0 as u32));
                                gsi_wdi2_channel_scratch_new::__bf_set_wdi_rx_tre_proc_in_progress((((&raw mut (gsi_scratch).wdi2_new)) as *mut gsi_wdi2_channel_scratch_new), (0 as u32));
                            }
                            result = gsi_write_channel_scratch((*(ep)).gsi_chan_hdl, gsi_scratch);
                            if ((result) != ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d gsi_write_channel_scratch failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1697 as i32), result) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d gsi_write_channel_scratch failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1697 as i32), result);
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d gsi_write_channel_scratch failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1697 as i32), result);
                                            }
                                        }
                                    }
                                }
                                break '__lbl_fail_write_channel_scratch;
                            }
                            if ((*(r#in)).wdi_notify).is_some() {
                                ((*(ipa3_ctx)).uc_wdi_ctx).stats_notify = (*(r#in)).wdi_notify;
                            } else {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d in->wdi_notify is null\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1705 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d in->wdi_notify is null\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1705 as i32));
                                        }
                                    }
                                }
                            }
                            ipa3_enable_data_path(((ipa_ep_idx) as u32));
                            if (((!((*(ep)).skip_ep_cfg))) && (((((((*(r#in)).sys).client) < ((((134 as i32)) as u32)))) && (((((((*(r#in)).sys).client) & ((((1 as i32)) as u32)))) == ((0 as u32))))))) {
                                ipa3_install_dflt_flt_rules(((ipa_ep_idx) as u32));
                            }
                            if (!((*(ep)).keep_ipa_awake)) {
                                (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *mut u8) });
                                (log_info__1).line = (1713 as i32);
                                (log_info__1).r#type = (0 as u32);
                                (log_info__1).id_string = (if ((((((*(r#in)).sys).client) < ((0 as u32)))) || (((((*(r#in)).sys).client) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((((*(r#in)).sys).client) as isize)) });
                                ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
                            }
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d GSI connected.\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1715 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d GSI connected.\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1715 as i32));
                                        }
                                    }
                                }
                            }
                            gsi_res = ((gsi_query_channel_db_addr((*(ep)).gsi_chan_hdl, (((&raw mut (gsi_db_reg_phs_addr_lsb))) as *mut u32), (((&raw mut (gsi_db_reg_phs_addr_msb))) as *mut u32))) as u32);
                            (*(out)).uc_door_bell_pa = ((gsi_db_reg_phs_addr_lsb) as u64);
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d GSI query result: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1720 as i32), gsi_res);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d GSI query result: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1720 as i32), gsi_res);
                                        }
                                    }
                                }
                            }
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d GSI lsb addr: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1721 as i32), gsi_db_reg_phs_addr_lsb);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d GSI lsb addr: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1721 as i32), gsi_db_reg_phs_addr_lsb);
                                        }
                                    }
                                }
                            }
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d GSI msb addr: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1722 as i32), gsi_db_reg_phs_addr_msb);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d GSI msb addr: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (1722 as i32), gsi_db_reg_phs_addr_msb);
                                        }
                                    }
                                }
                            }
                            { let __lp = ((&raw mut (*(ep)).gsi_offload_state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
                            (*(out)).clnt_hdl = ((ipa_ep_idx) as u32);
                            return (0 as i32);
                        } // label: fail_write_channel_scratch
                        gsi_dealloc_channel((*(ep)).gsi_chan_hdl);
                    } // label: fail_alloc_channel
                    if (((*(ep)).gsi_evt_ring_hdl) != ((((!((0 as i32)))) as u64))) {
                        gsi_dealloc_evt_ring((*(ep)).gsi_evt_ring_hdl);
                        (*(ep)).gsi_evt_ring_hdl = (((!((0 as i32)))) as u64);
                    }
                } // label: fail_alloc_evt_ring
            } // label: ipa_cfg_ep_fail
            memset((((((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_ep_context)) as *mut core::ffi::c_void), (0 as i32), (480u64));
        } // label: gsi_timeout
        ipa_release_ap_smmu_mappings(((*(r#in)).sys).client);
        {
            (log_info__2).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *mut u8) });
            (log_info__2).line = (1740 as i32);
            (log_info__2).r#type = (0 as u32);
            (log_info__2).id_string = (if ((((((*(r#in)).sys).client) < ((0 as u32)))) || (((((*(r#in)).sys).client) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((((*(r#in)).sys).client) as isize)) });
            ipa3_dec_client_disable_clks((((&raw mut (log_info__2))) as *mut ipa_active_client_logging_info));
        }
    } // label: fail
    return result;
    0 as i32
}

// source line 1754
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_connect_wdi_pipe(mut r#in: *mut ipa_wdi_in_params, mut out: *mut ipa_wdi_out_params) -> i32 {
    let mut ipa_ep_idx: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut cmd: ipa_mem_buffer = core::mem::zeroed::<ipa_mem_buffer>();
    let mut tx: *mut IpaHwWdiTxSetUpCmdData_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut IpaHwWdiTxSetUpCmdData_t);
    let mut rx: *mut IpaHwWdiRxSetUpCmdData_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut IpaHwWdiRxSetUpCmdData_t);
    let mut tx_2: *mut IpaHwWdi2TxSetUpCmdData_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut IpaHwWdi2TxSetUpCmdData_t);
    let mut rx_2: *mut IpaHwWdi2RxSetUpCmdData_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut IpaHwWdi2RxSetUpCmdData_t);
    let mut ep_cfg_ctrl: ipa_ep_cfg_ctrl = core::mem::zeroed::<ipa_ep_cfg_ctrl>();
    let mut va: u64 = 0 as u64;
    let mut pa: u64 = 0 as u64;
    let mut len: u32 = 0 as u32;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__2: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_fail: {
        '__lbl_dma_alloc_fail: {
            '__lbl_uc_timeout: {
                '__lbl_ipa_cfg_ep_fail: {
                    result = ((14 as i32)).wrapping_neg();
                    if (*(ipa3_ctx)).use_pm_wrapper {
                        return ipa_pm_wrapper_connect_wdi_pipe(r#in, out);
                    }
                    if ((((((r#in) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wdi_in_params)))) || (((out) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wdi_out_params)))))) || (((((*(r#in)).sys).client) >= ((((134 as i32)) as u32))))) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d bad parm. in=%pK out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1775 as i32), r#in, out) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm. in=%pK out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1775 as i32), r#in, out);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm. in=%pK out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1775 as i32), r#in, out);
                                    }
                                }
                            }
                        }
                        if !(r#in).is_null() {
                            { {
}
_printk(((b"\x013ipa %s:%d client = %d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1777 as i32), ((*(r#in)).sys).client) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client = %d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1777 as i32), ((*(r#in)).sys).client);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client = %d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1777 as i32), ((*(r#in)).sys).client);
                                    }
                                }
                            }
                        }
                        return ((22 as i32)).wrapping_neg();
                    }
                    if (!((*(r#in)).smmu_enabled)) {
                        if ((((((*(r#in)).sys).client) < ((((134 as i32)) as u32)))) && (((((((*(r#in)).sys).client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))) {
                            if ((({ let __a: u64 = (((*(r#in)).u).dl).comp_ring_base_pa; let __b: u64 = (((8 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0) || (({ let __a: u64 = (((*(r#in)).u).dl).ce_ring_base_pa; let __b: u64 = (((8 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0)) {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d alignment failure on TX\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1787 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d alignment failure on TX\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1787 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d alignment failure on TX\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1787 as i32));
                                            }
                                        }
                                    }
                                }
                                return ((22 as i32)).wrapping_neg();
                            }
                        } else {
                            if ({ let __a: u64 = (((*(r#in)).u).ul).rdy_ring_base_pa; let __b: u64 = (((8 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d alignment failure on RX\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1793 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d alignment failure on RX\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1793 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d alignment failure on RX\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1793 as i32));
                                            }
                                        }
                                    }
                                }
                                return ((22 as i32)).wrapping_neg();
                            }
                        }
                    }
                    if ((((((*(ipa3_ctx)).ipa_wdi2_over_gsi) as i32)) != 0) && (((ipa_get_wdi_version()) == ((1 as i32))))) {
                        return ipa3_connect_gsi_wdi_pipe(r#in, out);
                    }
                    result = ipa3_uc_state_check();
                    if (result) != 0 {
                        return result;
                    }
                    ipa_ep_idx = ipa_get_ep_mapping(((*(r#in)).sys).client);
                    if ((ipa_ep_idx) == (((1 as i32)).wrapping_neg())) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d fail to alloc EP.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1808 as i32)) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to alloc EP.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1808 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to alloc EP.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1808 as i32));
                                    }
                                }
                            }
                        }
                        break '__lbl_fail;
                    }
                    ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_ep_context);
                    if ((*(ep)).valid) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d EP already allocated.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1815 as i32)) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d EP already allocated.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1815 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d EP already allocated.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1815 as i32));
                                    }
                                }
                            }
                        }
                        break '__lbl_fail;
                    }
                    memset((((((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_ep_context)) as *mut core::ffi::c_void), (0 as i32), (480u64));
                    {
                        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *mut u8) });
                        (log_info).line = (1820 as i32);
                        (log_info).r#type = (0 as u32);
                        (log_info).id_string = (if ((((((*(r#in)).sys).client) < ((0 as u32)))) || (((((*(r#in)).sys).client) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((((*(r#in)).sys).client) as isize)) });
                        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                    }
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client=%d ep=%d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1822 as i32), ((*(r#in)).sys).client, ipa_ep_idx);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client=%d ep=%d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1822 as i32), ((*(r#in)).sys).client, ipa_ep_idx);
                                }
                            }
                        }
                    }
                    if ((((((*(r#in)).sys).client) < ((((134 as i32)) as u32)))) && (((((((*(r#in)).sys).client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))) {
                        if (*(ipa3_ctx)).ipa_wdi2 {
                            (cmd).size = (((36u64)) as u32);
                        } else {
                            (cmd).size = (((24u64)) as u32);
                        }
                        if (*(r#in)).smmu_enabled {
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d comp_ring_size=%d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1830 as i32), (((*(r#in)).u).dl_smmu).comp_ring_size);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d comp_ring_size=%d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1830 as i32), (((*(r#in)).u).dl_smmu).comp_ring_size);
                                        }
                                    }
                                }
                            }
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ce_ring_size=%d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1831 as i32), (((*(r#in)).u).dl_smmu).ce_ring_size);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ce_ring_size=%d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1831 as i32), (((*(r#in)).u).dl_smmu).ce_ring_size);
                                        }
                                    }
                                }
                            }
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ce_ring_doorbell_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1833 as i32), (((&raw mut (((*(r#in)).u).dl_smmu).ce_door_bell_pa)) as *mut u64));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ce_ring_doorbell_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1833 as i32), (((&raw mut (((*(r#in)).u).dl_smmu).ce_door_bell_pa)) as *mut u64));
                                        }
                                    }
                                }
                            }
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d num_tx_buffers=%d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1835 as i32), (((*(r#in)).u).dl_smmu).num_tx_buffers);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d num_tx_buffers=%d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1835 as i32), (((*(r#in)).u).dl_smmu).num_tx_buffers);
                                        }
                                    }
                                }
                            }
                        } else {
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d comp_ring_base_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1838 as i32), (((&raw mut (((*(r#in)).u).dl).comp_ring_base_pa)) as *mut u64));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d comp_ring_base_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1838 as i32), (((&raw mut (((*(r#in)).u).dl).comp_ring_base_pa)) as *mut u64));
                                        }
                                    }
                                }
                            }
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d comp_ring_size=%d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1839 as i32), (((*(r#in)).u).dl).comp_ring_size);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d comp_ring_size=%d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1839 as i32), (((*(r#in)).u).dl).comp_ring_size);
                                        }
                                    }
                                }
                            }
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ce_ring_base_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1841 as i32), (((&raw mut (((*(r#in)).u).dl).ce_ring_base_pa)) as *mut u64));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ce_ring_base_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1841 as i32), (((&raw mut (((*(r#in)).u).dl).ce_ring_base_pa)) as *mut u64));
                                        }
                                    }
                                }
                            }
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ce_ring_size=%d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1842 as i32), (((*(r#in)).u).dl).ce_ring_size);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ce_ring_size=%d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1842 as i32), (((*(r#in)).u).dl).ce_ring_size);
                                        }
                                    }
                                }
                            }
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ce_ring_doorbell_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1844 as i32), (((&raw mut (((*(r#in)).u).dl).ce_door_bell_pa)) as *mut u64));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ce_ring_doorbell_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1844 as i32), (((&raw mut (((*(r#in)).u).dl).ce_door_bell_pa)) as *mut u64));
                                        }
                                    }
                                }
                            }
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d num_tx_buffers=%d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1845 as i32), (((*(r#in)).u).dl).num_tx_buffers);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d num_tx_buffers=%d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1845 as i32), (((*(r#in)).u).dl).num_tx_buffers);
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        if (*(ipa3_ctx)).ipa_wdi2 {
                            (cmd).size = (((41u64)) as u32);
                        } else {
                            (cmd).size = (((13u64)) as u32);
                        }
                        if (*(r#in)).smmu_enabled {
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rx_ring_size=%d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1854 as i32), (((*(r#in)).u).ul_smmu).rdy_ring_size);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rx_ring_size=%d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1854 as i32), (((*(r#in)).u).ul_smmu).rdy_ring_size);
                                        }
                                    }
                                }
                            }
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rx_ring_rp_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1856 as i32), (((&raw mut (((*(r#in)).u).ul_smmu).rdy_ring_rp_pa)) as *mut u64));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rx_ring_rp_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1856 as i32), (((&raw mut (((*(r#in)).u).ul_smmu).rdy_ring_rp_pa)) as *mut u64));
                                        }
                                    }
                                }
                            }
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rx_comp_ring_size=%d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1858 as i32), (((*(r#in)).u).ul_smmu).rdy_comp_ring_size);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rx_comp_ring_size=%d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1858 as i32), (((*(r#in)).u).ul_smmu).rdy_comp_ring_size);
                                        }
                                    }
                                }
                            }
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rx_comp_ring_wp_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1860 as i32), (((&raw mut (((*(r#in)).u).ul_smmu).rdy_comp_ring_wp_pa)) as *mut u64));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rx_comp_ring_wp_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1860 as i32), (((&raw mut (((*(r#in)).u).ul_smmu).rdy_comp_ring_wp_pa)) as *mut u64));
                                        }
                                    }
                                }
                            }
                            ((*(ipa3_ctx)).uc_ctx).rdy_ring_rp_pa = (((*(r#in)).u).ul_smmu).rdy_ring_rp_pa;
                            ((*(ipa3_ctx)).uc_ctx).rdy_ring_size = (((*(r#in)).u).ul_smmu).rdy_ring_size;
                            ((*(ipa3_ctx)).uc_ctx).rdy_comp_ring_wp_pa = (((*(r#in)).u).ul_smmu).rdy_comp_ring_wp_pa;
                            ((*(ipa3_ctx)).uc_ctx).rdy_comp_ring_size = (((*(r#in)).u).ul_smmu).rdy_comp_ring_size;
                        } else {
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rx_ring_base_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1871 as i32), (((&raw mut (((*(r#in)).u).ul).rdy_ring_base_pa)) as *mut u64));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rx_ring_base_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1871 as i32), (((&raw mut (((*(r#in)).u).ul).rdy_ring_base_pa)) as *mut u64));
                                        }
                                    }
                                }
                            }
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rx_ring_size=%d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1873 as i32), (((*(r#in)).u).ul).rdy_ring_size);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rx_ring_size=%d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1873 as i32), (((*(r#in)).u).ul).rdy_ring_size);
                                        }
                                    }
                                }
                            }
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rx_ring_rp_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1875 as i32), (((&raw mut (((*(r#in)).u).ul).rdy_ring_rp_pa)) as *mut u64));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rx_ring_rp_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1875 as i32), (((&raw mut (((*(r#in)).u).ul).rdy_ring_rp_pa)) as *mut u64));
                                        }
                                    }
                                }
                            }
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rx_comp_ring_base_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1877 as i32), (((&raw mut (((*(r#in)).u).ul).rdy_comp_ring_base_pa)) as *mut u64));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rx_comp_ring_base_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1877 as i32), (((&raw mut (((*(r#in)).u).ul).rdy_comp_ring_base_pa)) as *mut u64));
                                        }
                                    }
                                }
                            }
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rx_comp_ring_size=%d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1879 as i32), (((*(r#in)).u).ul).rdy_comp_ring_size);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rx_comp_ring_size=%d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1879 as i32), (((*(r#in)).u).ul).rdy_comp_ring_size);
                                        }
                                    }
                                }
                            }
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rx_comp_ring_wp_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1881 as i32), (((&raw mut (((*(r#in)).u).ul).rdy_comp_ring_wp_pa)) as *mut u64));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rx_comp_ring_wp_pa=0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1881 as i32), (((&raw mut (((*(r#in)).u).ul).rdy_comp_ring_wp_pa)) as *mut u64));
                                        }
                                    }
                                }
                            }
                            ((*(ipa3_ctx)).uc_ctx).rdy_ring_base_pa = (((*(r#in)).u).ul).rdy_ring_base_pa;
                            ((*(ipa3_ctx)).uc_ctx).rdy_ring_rp_pa = (((*(r#in)).u).ul).rdy_ring_rp_pa;
                            ((*(ipa3_ctx)).uc_ctx).rdy_ring_size = (((*(r#in)).u).ul).rdy_ring_size;
                            ((*(ipa3_ctx)).uc_ctx).rdy_comp_ring_base_pa = (((*(r#in)).u).ul).rdy_comp_ring_base_pa;
                            ((*(ipa3_ctx)).uc_ctx).rdy_comp_ring_wp_pa = (((*(r#in)).u).ul).rdy_comp_ring_wp_pa;
                            ((*(ipa3_ctx)).uc_ctx).rdy_comp_ring_size = (((*(r#in)).u).ul).rdy_comp_ring_size;
                        }
                    }
                    (cmd).base = dma_alloc_coherent((*(ipa3_ctx)).uc_pdev, (((cmd).size) as u64), (((&raw mut (cmd).phys_base)) as *mut u64), (3264 as u32));
                    if (((cmd).base) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d fail to get DMA memory.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1900 as i32)) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to get DMA memory.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1900 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to get DMA memory.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1900 as i32));
                                    }
                                }
                            }
                        }
                        result = ((12 as i32)).wrapping_neg();
                        break '__lbl_dma_alloc_fail;
                    }
                    if ((((((*(r#in)).sys).client) < ((((134 as i32)) as u32)))) && (((((((*(r#in)).sys).client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))) {
                        if (*(ipa3_ctx)).ipa_wdi2 {
                            tx_2 = (((cmd).base) as *mut IpaHwWdi2TxSetUpCmdData_t);
                            len = (if ((((*(r#in)).smmu_enabled) as i32)) != 0 { (((*(r#in)).u).dl_smmu).comp_ring_size } else { (((*(r#in)).u).dl).comp_ring_size });
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d TX_2 ring smmu_en=%d ring_size=%d %d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1914 as i32), (((*(r#in)).smmu_enabled) as i32), (((*(r#in)).u).dl_smmu).comp_ring_size, (((*(r#in)).u).dl).comp_ring_size);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d TX_2 ring smmu_en=%d ring_size=%d %d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1914 as i32), (((*(r#in)).smmu_enabled) as i32), (((*(r#in)).u).dl_smmu).comp_ring_size, (((*(r#in)).u).dl).comp_ring_size);
                                        }
                                    }
                                }
                            }
                            if (ipa_create_uc_smmu_mapping((8 as i32), (*(r#in)).smmu_enabled, (((*(r#in)).u).dl).comp_ring_base_pa, (((&raw mut (((*(r#in)).u).dl_smmu).comp_ring)) as *mut sg_table), ((len) as u64), ((0 as i32)) != 0, (((&raw mut (va))) as *mut u64))) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d fail to create uc mapping TX ring.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1922 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to create uc mapping TX ring.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1922 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to create uc mapping TX ring.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1922 as i32));
                                            }
                                        }
                                    }
                                }
                                result = ((12 as i32)).wrapping_neg();
                                break '__lbl_uc_timeout;
                            }
                            core::ptr::write_unaligned(((&raw mut (*(tx_2)).comp_ring_base_pa_hi)) as *mut u32, ((((((va) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32))) as u32));
                            core::ptr::write_unaligned(((&raw mut (*(tx_2)).comp_ring_base_pa)) as *mut u32, ((((va) & ((((4294967295 as u32)) as u64)))) as u32));
                            core::ptr::write_unaligned(((&raw mut (*(tx_2)).comp_ring_size)) as *mut u16, ((len) as u16));
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d TX_2 comp_ring_base_pa_hi=0x%08x :0x%08x\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1932 as i32), core::ptr::read_unaligned(((&raw mut (*(tx_2)).comp_ring_base_pa_hi)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(tx_2)).comp_ring_base_pa)) as *const u32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d TX_2 comp_ring_base_pa_hi=0x%08x :0x%08x\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1932 as i32), core::ptr::read_unaligned(((&raw mut (*(tx_2)).comp_ring_base_pa_hi)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(tx_2)).comp_ring_base_pa)) as *const u32));
                                        }
                                    }
                                }
                            }
                            len = (if ((((*(r#in)).smmu_enabled) as i32)) != 0 { (((*(r#in)).u).dl_smmu).ce_ring_size } else { (((*(r#in)).u).dl).ce_ring_size });
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d TX_2 CE ring smmu_en=%d ring_size=%d %d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1939 as i32), (((*(r#in)).smmu_enabled) as i32), (((*(r#in)).u).dl_smmu).ce_ring_size, (((*(r#in)).u).dl).ce_ring_size);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d TX_2 CE ring smmu_en=%d ring_size=%d %d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1939 as i32), (((*(r#in)).smmu_enabled) as i32), (((*(r#in)).u).dl_smmu).ce_ring_size, (((*(r#in)).u).dl).ce_ring_size);
                                        }
                                    }
                                }
                            }
                            if (ipa_create_uc_smmu_mapping((9 as i32), (*(r#in)).smmu_enabled, (((*(r#in)).u).dl).ce_ring_base_pa, (((&raw mut (((*(r#in)).u).dl_smmu).ce_ring)) as *mut sg_table), ((len) as u64), ((0 as i32)) != 0, (((&raw mut (va))) as *mut u64))) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d fail to create uc mapping CE ring.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1948 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to create uc mapping CE ring.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1948 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to create uc mapping CE ring.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1948 as i32));
                                            }
                                        }
                                    }
                                }
                                result = ((12 as i32)).wrapping_neg();
                                break '__lbl_uc_timeout;
                            }
                            core::ptr::write_unaligned(((&raw mut (*(tx_2)).ce_ring_base_pa_hi)) as *mut u32, ((((((va) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32))) as u32));
                            core::ptr::write_unaligned(((&raw mut (*(tx_2)).ce_ring_base_pa)) as *mut u32, ((((va) & ((((4294967295 as u32)) as u64)))) as u32));
                            core::ptr::write_unaligned(((&raw mut (*(tx_2)).ce_ring_size)) as *mut u16, ((len) as u16));
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d TX_2 ce_ring_base_pa_hi=0x%08x :0x%08x\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1958 as i32), core::ptr::read_unaligned(((&raw mut (*(tx_2)).ce_ring_base_pa_hi)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(tx_2)).ce_ring_base_pa)) as *const u32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d TX_2 ce_ring_base_pa_hi=0x%08x :0x%08x\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1958 as i32), core::ptr::read_unaligned(((&raw mut (*(tx_2)).ce_ring_base_pa_hi)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(tx_2)).ce_ring_base_pa)) as *const u32));
                                        }
                                    }
                                }
                            }
                            pa = (if ((((*(r#in)).smmu_enabled) as i32)) != 0 { (((*(r#in)).u).dl_smmu).ce_door_bell_pa } else { (((*(r#in)).u).dl).ce_door_bell_pa });
                            if (ipa_create_uc_smmu_mapping((10 as i32), (*(r#in)).smmu_enabled, pa, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table), (((4 as i32)) as u64), ((1 as i32)) != 0, (((&raw mut (va))) as *mut u64))) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d fail to create uc mapping CE DB.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1969 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to create uc mapping CE DB.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1969 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to create uc mapping CE DB.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1969 as i32));
                                            }
                                        }
                                    }
                                }
                                result = ((12 as i32)).wrapping_neg();
                                break '__lbl_uc_timeout;
                            }
                            core::ptr::write_unaligned(((&raw mut (*(tx_2)).ce_ring_doorbell_pa_hi)) as *mut u32, ((((((va) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32))) as u32));
                            core::ptr::write_unaligned(((&raw mut (*(tx_2)).ce_ring_doorbell_pa)) as *mut u32, ((((va) & ((((4294967295 as u32)) as u64)))) as u32));
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d TX_2 ce_ring_doorbell_pa_hi=0x%08x :0x%08x\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1978 as i32), core::ptr::read_unaligned(((&raw mut (*(tx_2)).ce_ring_doorbell_pa_hi)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(tx_2)).ce_ring_doorbell_pa)) as *const u32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d TX_2 ce_ring_doorbell_pa_hi=0x%08x :0x%08x\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1978 as i32), core::ptr::read_unaligned(((&raw mut (*(tx_2)).ce_ring_doorbell_pa_hi)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(tx_2)).ce_ring_doorbell_pa)) as *const u32));
                                        }
                                    }
                                }
                            }
                            core::ptr::write_unaligned(((&raw mut (*(tx_2)).num_tx_buffers)) as *mut u16, (((if ((((*(r#in)).smmu_enabled) as i32)) != 0 { (((*(r#in)).u).dl_smmu).num_tx_buffers } else { (((*(r#in)).u).dl).num_tx_buffers })) as u16));
                            core::ptr::write_unaligned(((&raw mut (*(tx_2)).ipa_pipe_number)) as *mut u8, ((ipa_ep_idx) as u8));
                        } else {
                            tx = (((cmd).base) as *mut IpaHwWdiTxSetUpCmdData_t);
                            len = (if ((((*(r#in)).smmu_enabled) as i32)) != 0 { (((*(r#in)).u).dl_smmu).comp_ring_size } else { (((*(r#in)).u).dl).comp_ring_size });
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d TX ring smmu_en=%d ring_size=%d %d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1992 as i32), (((*(r#in)).smmu_enabled) as i32), (((*(r#in)).u).dl_smmu).comp_ring_size, (((*(r#in)).u).dl).comp_ring_size);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d TX ring smmu_en=%d ring_size=%d %d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (1992 as i32), (((*(r#in)).smmu_enabled) as i32), (((*(r#in)).u).dl_smmu).comp_ring_size, (((*(r#in)).u).dl).comp_ring_size);
                                        }
                                    }
                                }
                            }
                            if (ipa_create_uc_smmu_mapping((8 as i32), (*(r#in)).smmu_enabled, (((*(r#in)).u).dl).comp_ring_base_pa, (((&raw mut (((*(r#in)).u).dl_smmu).comp_ring)) as *mut sg_table), ((len) as u64), ((0 as i32)) != 0, (((&raw mut (va))) as *mut u64))) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d fail to create uc mapping TX ring.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2000 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to create uc mapping TX ring.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2000 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to create uc mapping TX ring.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2000 as i32));
                                            }
                                        }
                                    }
                                }
                                result = ((12 as i32)).wrapping_neg();
                                break '__lbl_uc_timeout;
                            }
                            core::ptr::write_unaligned(((&raw mut (*(tx)).comp_ring_base_pa)) as *mut u32, ((va) as u32));
                            core::ptr::write_unaligned(((&raw mut (*(tx)).comp_ring_size)) as *mut u16, ((len) as u16));
                            len = (if ((((*(r#in)).smmu_enabled) as i32)) != 0 { (((*(r#in)).u).dl_smmu).ce_ring_size } else { (((*(r#in)).u).dl).ce_ring_size });
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d TX CE ring smmu_en=%d ring_size=%d %d 0x%lx\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2012 as i32), (((*(r#in)).smmu_enabled) as i32), (((*(r#in)).u).dl_smmu).ce_ring_size, (((*(r#in)).u).dl).ce_ring_size, va);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d TX CE ring smmu_en=%d ring_size=%d %d 0x%lx\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2012 as i32), (((*(r#in)).smmu_enabled) as i32), (((*(r#in)).u).dl_smmu).ce_ring_size, (((*(r#in)).u).dl).ce_ring_size, va);
                                        }
                                    }
                                }
                            }
                            if (ipa_create_uc_smmu_mapping((9 as i32), (*(r#in)).smmu_enabled, (((*(r#in)).u).dl).ce_ring_base_pa, (((&raw mut (((*(r#in)).u).dl_smmu).ce_ring)) as *mut sg_table), ((len) as u64), ((0 as i32)) != 0, (((&raw mut (va))) as *mut u64))) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d fail to create uc mapping CE ring.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2020 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to create uc mapping CE ring.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2020 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to create uc mapping CE ring.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2020 as i32));
                                            }
                                        }
                                    }
                                }
                                result = ((12 as i32)).wrapping_neg();
                                break '__lbl_uc_timeout;
                            }
                            core::ptr::write_unaligned(((&raw mut (*(tx)).ce_ring_base_pa)) as *mut u32, ((va) as u32));
                            core::ptr::write_unaligned(((&raw mut (*(tx)).ce_ring_size)) as *mut u16, ((len) as u16));
                            pa = (if ((((*(r#in)).smmu_enabled) as i32)) != 0 { (((*(r#in)).u).dl_smmu).ce_door_bell_pa } else { (((*(r#in)).u).dl).ce_door_bell_pa });
                            if (ipa_create_uc_smmu_mapping((10 as i32), (*(r#in)).smmu_enabled, pa, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table), (((4 as i32)) as u64), ((1 as i32)) != 0, (((&raw mut (va))) as *mut u64))) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d fail to create uc mapping CE DB.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2035 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to create uc mapping CE DB.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2035 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to create uc mapping CE DB.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2035 as i32));
                                            }
                                        }
                                    }
                                }
                                result = ((12 as i32)).wrapping_neg();
                                break '__lbl_uc_timeout;
                            }
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d CE doorbell pa: 0x%pa va:0x%lx\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2040 as i32), (((&raw mut (pa))) as *mut u64), va);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d CE doorbell pa: 0x%pa va:0x%lx\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2040 as i32), (((&raw mut (pa))) as *mut u64), va);
                                        }
                                    }
                                }
                            }
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Is wdi_over_pcie ? (%s)\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2042 as i32), (if ((((*(ipa3_ctx)).wdi_over_pcie) as i32)) != 0 { ((b"Yes\0".as_ptr()) as *mut u8) } else { ((b"No\0".as_ptr()) as *mut u8) }));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Is wdi_over_pcie ? (%s)\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2042 as i32), (if ((((*(ipa3_ctx)).wdi_over_pcie) as i32)) != 0 { ((b"Yes\0".as_ptr()) as *mut u8) } else { ((b"No\0".as_ptr()) as *mut u8) }));
                                        }
                                    }
                                }
                            }
                            if (*(ipa3_ctx)).wdi_over_pcie {
                                core::ptr::write_unaligned(((&raw mut (*(tx)).ce_ring_doorbell_pa)) as *mut u32, ((pa) as u32));
                            } else {
                                core::ptr::write_unaligned(((&raw mut (*(tx)).ce_ring_doorbell_pa)) as *mut u32, ((va) as u32));
                            }
                            core::ptr::write_unaligned(((&raw mut (*(tx)).num_tx_buffers)) as *mut u16, (((if ((((*(r#in)).smmu_enabled) as i32)) != 0 { (((*(r#in)).u).dl_smmu).num_tx_buffers } else { (((*(r#in)).u).dl).num_tx_buffers })) as u16));
                            core::ptr::write_unaligned(((&raw mut (*(tx)).ipa_pipe_number)) as *mut u8, ((ipa_ep_idx) as u8));
                        }
                        (*(out)).uc_door_bell_pa = (((((((*(ipa3_ctx)).ipa_wrapper_base).wrapping_add(ipahal_get_reg_base()))).wrapping_add(ipahal_get_reg_mn_ofst((((66 as i32)) as u32), (((1 as i32)) as u32), (((18 as i32)) as u32))))) as u64);
                    } else {
                        if (*(ipa3_ctx)).ipa_wdi2 {
                            rx_2 = (((cmd).base) as *mut IpaHwWdi2RxSetUpCmdData_t);
                            len = (if ((((*(r#in)).smmu_enabled) as i32)) != 0 { (((*(r#in)).u).ul_smmu).rdy_ring_size } else { (((*(r#in)).u).ul).rdy_ring_size });
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d RX_2 ring smmu_en=%d ring_size=%d %d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2068 as i32), (((*(r#in)).smmu_enabled) as i32), (((*(r#in)).u).ul_smmu).rdy_ring_size, (((*(r#in)).u).ul).rdy_ring_size);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d RX_2 ring smmu_en=%d ring_size=%d %d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2068 as i32), (((*(r#in)).smmu_enabled) as i32), (((*(r#in)).u).ul_smmu).rdy_ring_size, (((*(r#in)).u).ul).rdy_ring_size);
                                        }
                                    }
                                }
                            }
                            if (ipa_create_uc_smmu_mapping((0 as i32), (*(r#in)).smmu_enabled, (((*(r#in)).u).ul).rdy_ring_base_pa, (((&raw mut (((*(r#in)).u).ul_smmu).rdy_ring)) as *mut sg_table), ((len) as u64), ((0 as i32)) != 0, (((&raw mut (va))) as *mut u64))) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d fail to create uc RX_2 ring.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2076 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to create uc RX_2 ring.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2076 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to create uc RX_2 ring.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2076 as i32));
                                            }
                                        }
                                    }
                                }
                                result = ((12 as i32)).wrapping_neg();
                                break '__lbl_uc_timeout;
                            }
                            core::ptr::write_unaligned(((&raw mut (*(rx_2)).rx_ring_base_pa_hi)) as *mut u32, ((((((va) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32))) as u32));
                            core::ptr::write_unaligned(((&raw mut (*(rx_2)).rx_ring_base_pa)) as *mut u32, ((((va) & ((((4294967295 as u32)) as u64)))) as u32));
                            core::ptr::write_unaligned(((&raw mut (*(rx_2)).rx_ring_size)) as *mut u32, len);
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d RX_2 rx_ring_base_pa_hi=0x%08x:0x%08x\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2086 as i32), core::ptr::read_unaligned(((&raw mut (*(rx_2)).rx_ring_base_pa_hi)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(rx_2)).rx_ring_base_pa)) as *const u32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d RX_2 rx_ring_base_pa_hi=0x%08x:0x%08x\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2086 as i32), core::ptr::read_unaligned(((&raw mut (*(rx_2)).rx_ring_base_pa_hi)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(rx_2)).rx_ring_base_pa)) as *const u32));
                                        }
                                    }
                                }
                            }
                            pa = (if ((((*(r#in)).smmu_enabled) as i32)) != 0 { (((*(r#in)).u).ul_smmu).rdy_ring_rp_pa } else { (((*(r#in)).u).ul).rdy_ring_rp_pa });
                            if (ipa_create_uc_smmu_mapping((1 as i32), (*(r#in)).smmu_enabled, pa, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table), (((4 as i32)) as u64), ((0 as i32)) != 0, (((&raw mut (va))) as *mut u64))) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d fail to create uc RX_2 rng RP\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2097 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to create uc RX_2 rng RP\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2097 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to create uc RX_2 rng RP\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2097 as i32));
                                            }
                                        }
                                    }
                                }
                                result = ((12 as i32)).wrapping_neg();
                                break '__lbl_uc_timeout;
                            }
                            core::ptr::write_unaligned(((&raw mut (*(rx_2)).rx_ring_rp_pa_hi)) as *mut u32, ((((((va) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32))) as u32));
                            core::ptr::write_unaligned(((&raw mut (*(rx_2)).rx_ring_rp_pa)) as *mut u32, ((((va) & ((((4294967295 as u32)) as u64)))) as u32));
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d RX_2 rx_ring_rp_pa_hi=0x%08x :0x%08x\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2106 as i32), core::ptr::read_unaligned(((&raw mut (*(rx_2)).rx_ring_rp_pa_hi)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(rx_2)).rx_ring_rp_pa)) as *const u32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d RX_2 rx_ring_rp_pa_hi=0x%08x :0x%08x\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2106 as i32), core::ptr::read_unaligned(((&raw mut (*(rx_2)).rx_ring_rp_pa_hi)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(rx_2)).rx_ring_rp_pa)) as *const u32));
                                        }
                                    }
                                }
                            }
                            len = (if ((((*(r#in)).smmu_enabled) as i32)) != 0 { (((*(r#in)).u).ul_smmu).rdy_comp_ring_size } else { (((*(r#in)).u).ul).rdy_comp_ring_size });
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d RX_2 ring smmu_en=%d comp_ring_size=%d %d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2113 as i32), (((*(r#in)).smmu_enabled) as i32), (((*(r#in)).u).ul_smmu).rdy_comp_ring_size, (((*(r#in)).u).ul).rdy_comp_ring_size);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d RX_2 ring smmu_en=%d comp_ring_size=%d %d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2113 as i32), (((*(r#in)).smmu_enabled) as i32), (((*(r#in)).u).ul_smmu).rdy_comp_ring_size, (((*(r#in)).u).ul).rdy_comp_ring_size);
                                        }
                                    }
                                }
                            }
                            if (ipa_create_uc_smmu_mapping((2 as i32), (*(r#in)).smmu_enabled, (((*(r#in)).u).ul).rdy_comp_ring_base_pa, (((&raw mut (((*(r#in)).u).ul_smmu).rdy_comp_ring)) as *mut sg_table), ((len) as u64), ((0 as i32)) != 0, (((&raw mut (va))) as *mut u64))) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d fail to create uc RX_2 comp_ring.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2121 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to create uc RX_2 comp_ring.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2121 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to create uc RX_2 comp_ring.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2121 as i32));
                                            }
                                        }
                                    }
                                }
                                result = ((12 as i32)).wrapping_neg();
                                break '__lbl_uc_timeout;
                            }
                            core::ptr::write_unaligned(((&raw mut (*(rx_2)).rx_comp_ring_base_pa_hi)) as *mut u32, ((((((va) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32))) as u32));
                            core::ptr::write_unaligned(((&raw mut (*(rx_2)).rx_comp_ring_base_pa)) as *mut u32, ((((va) & ((((4294967295 as u32)) as u64)))) as u32));
                            core::ptr::write_unaligned(((&raw mut (*(rx_2)).rx_comp_ring_size)) as *mut u32, len);
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d RX_2 rx_comp_ring_base_pa_hi=0x%08x:0x%08x\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2131 as i32), core::ptr::read_unaligned(((&raw mut (*(rx_2)).rx_comp_ring_base_pa_hi)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(rx_2)).rx_comp_ring_base_pa)) as *const u32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d RX_2 rx_comp_ring_base_pa_hi=0x%08x:0x%08x\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2131 as i32), core::ptr::read_unaligned(((&raw mut (*(rx_2)).rx_comp_ring_base_pa_hi)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(rx_2)).rx_comp_ring_base_pa)) as *const u32));
                                        }
                                    }
                                }
                            }
                            pa = (if ((((*(r#in)).smmu_enabled) as i32)) != 0 { (((*(r#in)).u).ul_smmu).rdy_comp_ring_wp_pa } else { (((*(r#in)).u).ul).rdy_comp_ring_wp_pa });
                            if (ipa_create_uc_smmu_mapping((3 as i32), (*(r#in)).smmu_enabled, pa, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table), (((4 as i32)) as u64), ((0 as i32)) != 0, (((&raw mut (va))) as *mut u64))) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d fail to create uc RX_2 comp_rng WP\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2144 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to create uc RX_2 comp_rng WP\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2144 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to create uc RX_2 comp_rng WP\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2144 as i32));
                                            }
                                        }
                                    }
                                }
                                result = ((12 as i32)).wrapping_neg();
                                break '__lbl_uc_timeout;
                            }
                            core::ptr::write_unaligned(((&raw mut (*(rx_2)).rx_comp_ring_wp_pa_hi)) as *mut u32, ((((((va) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32))) as u32));
                            core::ptr::write_unaligned(((&raw mut (*(rx_2)).rx_comp_ring_wp_pa)) as *mut u32, ((((va) & ((((4294967295 as u32)) as u64)))) as u32));
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d RX_2 rx_comp_ring_wp_pa_hi=0x%08x:0x%08x\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2153 as i32), core::ptr::read_unaligned(((&raw mut (*(rx_2)).rx_comp_ring_wp_pa_hi)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(rx_2)).rx_comp_ring_wp_pa)) as *const u32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d RX_2 rx_comp_ring_wp_pa_hi=0x%08x:0x%08x\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2153 as i32), core::ptr::read_unaligned(((&raw mut (*(rx_2)).rx_comp_ring_wp_pa_hi)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(rx_2)).rx_comp_ring_wp_pa)) as *const u32));
                                        }
                                    }
                                }
                            }
                            core::ptr::write_unaligned(((&raw mut (*(rx_2)).ipa_pipe_number)) as *mut u8, ((ipa_ep_idx) as u8));
                        } else {
                            rx = (((cmd).base) as *mut IpaHwWdiRxSetUpCmdData_t);
                            len = (if ((((*(r#in)).smmu_enabled) as i32)) != 0 { (((*(r#in)).u).ul_smmu).rdy_ring_size } else { (((*(r#in)).u).ul).rdy_ring_size });
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d RX ring smmu_en=%d ring_size=%d %d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2163 as i32), (((*(r#in)).smmu_enabled) as i32), (((*(r#in)).u).ul_smmu).rdy_ring_size, (((*(r#in)).u).ul).rdy_ring_size);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d RX ring smmu_en=%d ring_size=%d %d\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2163 as i32), (((*(r#in)).smmu_enabled) as i32), (((*(r#in)).u).ul_smmu).rdy_ring_size, (((*(r#in)).u).ul).rdy_ring_size);
                                        }
                                    }
                                }
                            }
                            if (ipa_create_uc_smmu_mapping((0 as i32), (*(r#in)).smmu_enabled, (((*(r#in)).u).ul).rdy_ring_base_pa, (((&raw mut (((*(r#in)).u).ul_smmu).rdy_ring)) as *mut sg_table), ((len) as u64), ((0 as i32)) != 0, (((&raw mut (va))) as *mut u64))) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d fail to create uc mapping RX ring.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2171 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to create uc mapping RX ring.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2171 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to create uc mapping RX ring.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2171 as i32));
                                            }
                                        }
                                    }
                                }
                                result = ((12 as i32)).wrapping_neg();
                                break '__lbl_uc_timeout;
                            }
                            core::ptr::write_unaligned(((&raw mut (*(rx)).rx_ring_base_pa)) as *mut u32, ((va) as u32));
                            core::ptr::write_unaligned(((&raw mut (*(rx)).rx_ring_size)) as *mut u32, len);
                            pa = (if ((((*(r#in)).smmu_enabled) as i32)) != 0 { (((*(r#in)).u).ul_smmu).rdy_ring_rp_pa } else { (((*(r#in)).u).ul).rdy_ring_rp_pa });
                            if (ipa_create_uc_smmu_mapping((1 as i32), (*(r#in)).smmu_enabled, pa, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table), (((4 as i32)) as u64), ((0 as i32)) != 0, (((&raw mut (va))) as *mut u64))) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d fail to create uc mapping RX rng RP\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2187 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to create uc mapping RX rng RP\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2187 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to create uc mapping RX rng RP\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2187 as i32));
                                            }
                                        }
                                    }
                                }
                                result = ((12 as i32)).wrapping_neg();
                                break '__lbl_uc_timeout;
                            }
                            core::ptr::write_unaligned(((&raw mut (*(rx)).rx_ring_rp_pa)) as *mut u32, ((va) as u32));
                            core::ptr::write_unaligned(((&raw mut (*(rx)).ipa_pipe_number)) as *mut u8, ((ipa_ep_idx) as u8));
                        }
                        (*(out)).uc_door_bell_pa = (((((((*(ipa3_ctx)).ipa_wrapper_base).wrapping_add(ipahal_get_reg_base()))).wrapping_add(ipahal_get_reg_mn_ofst((((66 as i32)) as u32), (((1 as i32)) as u32), (((16 as i32)) as u32))))) as u64);
                    }
                    (*(ep)).valid = (1 as i32);
                    (*(ep)).client = ((*(r#in)).sys).client;
                    (*(ep)).keep_ipa_awake = ((*(r#in)).sys).keep_ipa_awake;
                    result = ipa3_disable_data_path(((ipa_ep_idx) as u32));
                    if (result) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d disable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2207 as i32), result, ipa_ep_idx) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d disable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2207 as i32), result, ipa_ep_idx);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d disable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2207 as i32), result, ipa_ep_idx);
                                    }
                                }
                            }
                        }
                        break '__lbl_uc_timeout;
                    }
                    if ((((((*(r#in)).sys).client) < ((((134 as i32)) as u32)))) && (((((((*(r#in)).sys).client) & ((((1 as i32)) as u32)))) == ((0 as u32))))) {
                        memset((((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *mut core::ffi::c_void), (0 as i32), (2u64));
                        (ep_cfg_ctrl).ipa_ep_delay = ((1 as i32)) != 0;
                        ipa_cfg_ep_ctrl(((ipa_ep_idx) as u32), (((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *const ipa_ep_cfg_ctrl));
                    }
                    result = ipa3_uc_send_cmd((((cmd).phys_base) as u32), (((if ((((((*(r#in)).sys).client) < ((((134 as i32)) as u32)))) && (((((((*(r#in)).sys).client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))) { (96 as i32) } else { (97 as i32) })) as u32), (((96 as i32)) as u32), ((0 as i32)) != 0, (((3000 as i32)) as u64));
                    if (result) != 0 {
                        result = ((14 as i32)).wrapping_neg();
                        break '__lbl_uc_timeout;
                    }
                    (*(ep)).skip_ep_cfg = ((*(r#in)).sys).skip_ep_cfg;
                    (*(ep)).client_notify = ((*(r#in)).sys).notify;
                    (*(ep)).r#priv = ((*(r#in)).sys).r#priv;
                    if ((*(r#in)).wdi_notify).is_some() {
                        ((*(ipa3_ctx)).uc_wdi_ctx).stats_notify = (*(r#in)).wdi_notify;
                    } else {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d in->wdi_notify is null\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2236 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d in->wdi_notify is null\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2236 as i32));
                                }
                            }
                        }
                    }
                    if ((((((*(r#in)).sys).client) < ((((134 as i32)) as u32)))) && (((((((*(r#in)).sys).client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))) {
                        ((((*(r#in)).sys).ipa_ep_cfg).aggr).aggr_en = (((1 as i32)) as u32);
                        ((((*(r#in)).sys).ipa_ep_cfg).aggr).aggr = (((4 as i32)) as u32);
                        ((((*(r#in)).sys).ipa_ep_cfg).aggr).aggr_pkt_limit = (((1 as i32)) as u32);
                        ((((*(r#in)).sys).ipa_ep_cfg).aggr).aggr_byte_limit = (((2 as i32)) as u32);
                        ((((*(r#in)).sys).ipa_ep_cfg).aggr).aggr_hard_byte_limit_en = (((1 as i32)) as u32);
                    }
                    if (!((*(ep)).skip_ep_cfg)) {
                        if (ipa3_cfg_ep(((ipa_ep_idx) as u32), (((((&raw mut ((*(r#in)).sys).ipa_ep_cfg)) as *mut ipa_ep_cfg)) as *const ipa_ep_cfg))) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d fail to configure EP.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2249 as i32)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to configure EP.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2249 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to configure EP.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2249 as i32));
                                        }
                                    }
                                }
                            }
                            break '__lbl_ipa_cfg_ep_fail;
                        }
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ep configuration successful\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2252 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ep configuration successful\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2252 as i32));
                                    }
                                }
                            }
                        }
                    } else {
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Skipping endpoint configuration.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2254 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Skipping endpoint configuration.\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2254 as i32));
                                    }
                                }
                            }
                        }
                    }
                    ipa3_enable_data_path(((ipa_ep_idx) as u32));
                    (*(out)).clnt_hdl = ((ipa_ep_idx) as u32);
                    if (((!((*(ep)).skip_ep_cfg))) && (((((((*(r#in)).sys).client) < ((((134 as i32)) as u32)))) && (((((((*(r#in)).sys).client) & ((((1 as i32)) as u32)))) == ((0 as u32))))))) {
                        ipa3_install_dflt_flt_rules(((ipa_ep_idx) as u32));
                    }
                    if (!((*(ep)).keep_ipa_awake)) {
                        (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *mut u8) });
                        (log_info__1).line = (2265 as i32);
                        (log_info__1).r#type = (0 as u32);
                        (log_info__1).id_string = (if ((((((*(r#in)).sys).client) < ((0 as u32)))) || (((((*(r#in)).sys).client) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((((*(r#in)).sys).client) as isize)) });
                        ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
                    }
                    dma_free_coherent((*(ipa3_ctx)).uc_pdev, (((cmd).size) as u64), (cmd).base, (cmd).phys_base);
                    { let __lp = ((&raw mut (*(ep)).uc_offload_state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client %d (ep: %d) connected\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2269 as i32), ((*(r#in)).sys).client, ipa_ep_idx);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client %d (ep: %d) connected\n\0".as_ptr()) as *const u8), ((b"ipa_connect_wdi_pipe\0".as_ptr()) as *const u8), (2269 as i32), ((*(r#in)).sys).client, ipa_ep_idx);
                                }
                            }
                        }
                    }
                    return (0 as i32);
                } // label: ipa_cfg_ep_fail
                memset((((((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_ep_context)) as *mut core::ffi::c_void), (0 as i32), (480u64));
            } // label: uc_timeout
            ipa_release_uc_smmu_mappings(((*(r#in)).sys).client);
            dma_free_coherent((*(ipa3_ctx)).uc_pdev, (((cmd).size) as u64), (cmd).base, (cmd).phys_base);
        } // label: dma_alloc_fail
        {
            (log_info__2).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *mut u8) });
            (log_info__2).line = (2279 as i32);
            (log_info__2).r#type = (0 as u32);
            (log_info__2).id_string = (if ((((((*(r#in)).sys).client) < ((0 as u32)))) || (((((*(r#in)).sys).client) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((((*(r#in)).sys).client) as isize)) });
            ipa3_dec_client_disable_clks((((&raw mut (log_info__2))) as *mut ipa_active_client_logging_info));
        }
    } // label: fail
    return result;
    0 as i32
}

// source line 2285
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_disconnect_gsi_wdi_pipe(mut clnt_hdl: u32) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_fail_dealloc_channel: {
        result = (0 as i32);
        ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))) as *mut ipa3_ep_context);
        if (((((*(ep)).gsi_offload_state) as u64)) != ((1 as u64))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d WDI channel bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconnect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2293 as i32), (*(ep)).gsi_offload_state) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d WDI channel bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconnect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2293 as i32), (*(ep)).gsi_offload_state);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d WDI channel bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconnect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2293 as i32), (*(ep)).gsi_offload_state);
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        if (!((*(ep)).keep_ipa_awake)) {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (2298 as i32);
            (log_info).r#type = (0 as u32);
            (log_info).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        ipa3_reset_gsi_channel(clnt_hdl);
        ipa3_reset_gsi_event_ring(clnt_hdl);
        if (!((*(ep)).keep_ipa_awake)) {
            (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *mut u8) });
            (log_info__1).line = (2304 as i32);
            (log_info__1).r#type = (0 as u32);
            (log_info__1).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
            ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
        }
        result = ipa3_release_gsi_channel(clnt_hdl);
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d GSI dealloc channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconnect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2309 as i32), result) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d GSI dealloc channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconnect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2309 as i32), result);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d GSI dealloc channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconnect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2309 as i32), result);
                        }
                    }
                }
            }
            break '__lbl_fail_dealloc_channel;
        }
        ipa_release_ap_smmu_mappings(clnt_hdl);
        if (((*(ipa3_ctx)).uc_wdi_ctx).stats_notify).is_some() {
            ((*(ipa3_ctx)).uc_wdi_ctx).stats_notify = (Option::<unsafe extern "C" fn(u32, *mut core::ffi::c_void)>::None);
        } else {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d uc_wdi_ctx.stats_notify already null\n\0".as_ptr()) as *const u8), ((b"ipa3_disconnect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2318 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d uc_wdi_ctx.stats_notify already null\n\0".as_ptr()) as *const u8), ((b"ipa3_disconnect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2318 as i32));
                    }
                }
            }
        }
        if (((((((((*(ipa3_ctx)).ipa_hw_type) >= ((((17 as i32)) as u32)))) && ((((*(ipa3_ctx)).ipa_hw_type) != ((((18 as i32)) as u32)))))) && ((((*(ipa3_ctx)).ipa_hw_type) != ((((20 as i32)) as u32)))))) && ((((*(ipa3_ctx)).ipa_hw_type) != ((((23 as i32)) as u32))))) {
            ipa3_uc_debug_stats_dealloc((((3 as i32)) as u32));
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (ep: %d) disconnected\n\0".as_ptr()) as *const u8), ((b"ipa3_disconnect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2324 as i32), clnt_hdl);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (ep: %d) disconnected\n\0".as_ptr()) as *const u8), ((b"ipa3_disconnect_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2324 as i32), clnt_hdl);
                    }
                }
            }
        }
    } // label: fail_dealloc_channel
    return result;
    0 as i32
}

// source line 2338
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_disconnect_wdi_pipe(mut clnt_hdl: u32) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut tear: IpaHwWdiCommonChCmdData_t = core::mem::zeroed::<IpaHwWdiCommonChCmdData_t>();
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_uc_timeout: {
        result = (0 as i32);
        if (*(ipa3_ctx)).use_pm_wrapper {
            return ipa_pm_wrapper_disconnect_wdi_pipe(clnt_hdl);
        }
        if ((((clnt_hdl) >= ((*(ipa3_ctx)).ipa_num_pipes))) || (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))).valid) == ((0 as i32))))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d bad parm, %d\n\0".as_ptr()) as *const u8), ((b"ipa_disconnect_wdi_pipe\0".as_ptr()) as *const u8), (2349 as i32), clnt_hdl) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm, %d\n\0".as_ptr()) as *const u8), ((b"ipa_disconnect_wdi_pipe\0".as_ptr()) as *const u8), (2349 as i32), clnt_hdl);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm, %d\n\0".as_ptr()) as *const u8), ((b"ipa_disconnect_wdi_pipe\0".as_ptr()) as *const u8), (2349 as i32), clnt_hdl);
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if ((((((*(ipa3_ctx)).ipa_wdi2_over_gsi) as i32)) != 0) && (((ipa_get_wdi_version()) == ((1 as i32))))) {
            return ipa3_disconnect_gsi_wdi_pipe(clnt_hdl);
        }
        result = ipa3_uc_state_check();
        if (result) != 0 {
            return result;
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ep=%d\n\0".as_ptr()) as *const u8), ((b"ipa_disconnect_wdi_pipe\0".as_ptr()) as *const u8), (2360 as i32), clnt_hdl);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ep=%d\n\0".as_ptr()) as *const u8), ((b"ipa_disconnect_wdi_pipe\0".as_ptr()) as *const u8), (2360 as i32), clnt_hdl);
                    }
                }
            }
        }
        ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))) as *mut ipa3_ep_context);
        if (((((*(ep)).uc_offload_state) as u64)) != ((1 as u64))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d WDI channel bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa_disconnect_wdi_pipe\0".as_ptr()) as *const u8), (2365 as i32), (*(ep)).uc_offload_state) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d WDI channel bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa_disconnect_wdi_pipe\0".as_ptr()) as *const u8), (2365 as i32), (*(ep)).uc_offload_state);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d WDI channel bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa_disconnect_wdi_pipe\0".as_ptr()) as *const u8), (2365 as i32), (*(ep)).uc_offload_state);
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        if (!((*(ep)).keep_ipa_awake)) {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (2370 as i32);
            (log_info).r#type = (0 as u32);
            (log_info).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        IpaHwWdiCommonChCmdParams_t::__bf_set_ipa_pipe_number((((&raw mut (tear).params)) as *mut IpaHwWdiCommonChCmdParams_t), clnt_hdl);
        result = ipa3_uc_send_cmd(IpaHwWdiCommonChCmdData_t::__fld_get_raw32b((((&raw mut (tear))) as *const IpaHwWdiCommonChCmdData_t)), (((103 as i32)) as u32), (((96 as i32)) as u32), ((0 as i32)) != 0, (((3000 as i32)) as u64));
        if (result) != 0 {
            result = ((14 as i32)).wrapping_neg();
            break '__lbl_uc_timeout;
        }
        ipa3_delete_dflt_flt_rules(clnt_hdl);
        ipa_release_uc_smmu_mappings((*(ep)).client);
        memset((((((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))) as *mut ipa3_ep_context)) as *mut core::ffi::c_void), (0 as i32), (480u64));
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (ep: %d) disconnected\n\0".as_ptr()) as *const u8), ((b"ipa_disconnect_wdi_pipe\0".as_ptr()) as *const u8), (2389 as i32), clnt_hdl);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (ep: %d) disconnected\n\0".as_ptr()) as *const u8), ((b"ipa_disconnect_wdi_pipe\0".as_ptr()) as *const u8), (2389 as i32), clnt_hdl);
                    }
                }
            }
        }
        if (((*(ipa3_ctx)).uc_wdi_ctx).stats_notify).is_some() {
            ((*(ipa3_ctx)).uc_wdi_ctx).stats_notify = (Option::<unsafe extern "C" fn(u32, *mut core::ffi::c_void)>::None);
        } else {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d uc_wdi_ctx.stats_notify already null\n\0".as_ptr()) as *const u8), ((b"ipa_disconnect_wdi_pipe\0".as_ptr()) as *const u8), (2395 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d uc_wdi_ctx.stats_notify already null\n\0".as_ptr()) as *const u8), ((b"ipa_disconnect_wdi_pipe\0".as_ptr()) as *const u8), (2395 as i32));
                    }
                }
            }
        }
    } // label: uc_timeout
    {
        (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *mut u8) });
        (log_info__1).line = (2398 as i32);
        (log_info__1).r#type = (0 as u32);
        (log_info__1).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
        ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
    }
    return result;
    0 as i32
}

// source line 2403
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_enable_gsi_wdi_pipe(mut clnt_hdl: u32) -> i32 {
    let mut result: i32 = (0 as i32);
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut ep_cfg_ctrl: ipa_ep_cfg_ctrl = core::mem::zeroed::<ipa_ep_cfg_ctrl>();
    let mut ipa_ep_idx: i32 = 0 as i32;
    let mut holb_cfg: ipa_ep_cfg_holb = core::mem::zeroed::<ipa_ep_cfg_holb>();
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ep=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2411 as i32), clnt_hdl);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ep=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2411 as i32), clnt_hdl);
                }
            }
        }
    }
    ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))) as *mut ipa3_ep_context);
    if (((((*(ep)).gsi_offload_state) as u64)) != ((1 as u64))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d WDI channel bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2415 as i32), (*(ep)).gsi_offload_state) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d WDI channel bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2415 as i32), (*(ep)).gsi_offload_state);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d WDI channel bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2415 as i32), (*(ep)).gsi_offload_state);
                    }
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    ipa_ep_idx = ipa_get_ep_mapping(ipa3_get_client_mapping(((clnt_hdl) as i32)));
    if ((ipa_ep_idx) == (((1 as i32)).wrapping_neg())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d fail to alloc EP.\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2421 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to alloc EP.\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2421 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to alloc EP.\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2421 as i32));
                    }
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (2425 as i32);
        (log_info).r#type = (0 as u32);
        (log_info).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    memset((((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *mut core::ffi::c_void), (0 as i32), (2u64));
    ipa_cfg_ep_ctrl(((ipa_ep_idx) as u32), (((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *const ipa_ep_cfg_ctrl));
    if (((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))) {
        memset((((((&raw mut (holb_cfg))) as *mut ipa_ep_cfg_holb)) as *mut core::ffi::c_void), (0 as i32), (16u64));
        (holb_cfg).en = (0 as u16);
        (holb_cfg).tmr_val = (0 as u32);
        ipa3_cfg_ep_holb(clnt_hdl, (((((&raw mut (holb_cfg))) as *mut ipa_ep_cfg_holb)) as *const ipa_ep_cfg_holb));
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (2438 as i32);
        (log_info).r#type = (0 as u32);
        (log_info).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    { let __lp = ((&raw mut (*(ep)).gsi_offload_state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as u64)) as u32))); *__lp = __nv; __nv };
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (ep: %d) enabled\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2440 as i32), clnt_hdl);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (ep: %d) enabled\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2440 as i32), clnt_hdl);
                }
            }
        }
    }
    return result;
}

// source line 2444
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_disable_gsi_wdi_pipe(mut clnt_hdl: u32) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut ep_cfg_ctrl: ipa_ep_cfg_ctrl = core::mem::zeroed::<ipa_ep_cfg_ctrl>();
    let mut cons_hdl: u32 = 0 as u32;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_gsi_timeout: {
        result = (0 as i32);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ep=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2451 as i32), clnt_hdl);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ep=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2451 as i32), clnt_hdl);
                    }
                }
            }
        }
        ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))) as *mut ipa3_ep_context);
        if (((((*(ep)).gsi_offload_state) as u64)) != ((3 as u64))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d WDI channel bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2456 as i32), (*(ep)).gsi_offload_state) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d WDI channel bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2456 as i32), (*(ep)).gsi_offload_state);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d WDI channel bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2456 as i32), (*(ep)).gsi_offload_state);
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (2459 as i32);
            (log_info).r#type = (0 as u32);
            (log_info).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        result = ipa3_disable_data_path(clnt_hdl);
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d disable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2464 as i32), result, clnt_hdl) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d disable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2464 as i32), result, clnt_hdl);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d disable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2464 as i32), result, clnt_hdl);
                        }
                    }
                }
            }
            break '__lbl_gsi_timeout;
        }
        if (((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((0 as u32))))) {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Stopping PROD channel - hdl=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2475 as i32), clnt_hdl, (*(ep)).client);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Stopping PROD channel - hdl=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2475 as i32), clnt_hdl, (*(ep)).client);
                        }
                    }
                }
            }
            memset((((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *mut core::ffi::c_void), (0 as i32), (2u64));
            ipa_cfg_ep_ctrl(clnt_hdl, (((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *const ipa_ep_cfg_ctrl));
            cons_hdl = ((ipa_get_ep_mapping((((11 as i32)) as u32))) as u32);
            if ((cons_hdl) == (((((1 as i32)).wrapping_neg()) as u32))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Client %u is not mapped\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2483 as i32), (11 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Client %u is not mapped\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2483 as i32), (11 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Client %u is not mapped\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2483 as i32), (11 as i32));
                            }
                        }
                    }
                }
                break '__lbl_gsi_timeout;
            }
            if ((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((cons_hdl) as isize))).valid) == ((1 as i32))) {
                result = ipa3_disable_data_path(cons_hdl);
                if (result) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d disable data path failed\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2489 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d disable data path failed\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2489 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d disable data path failed\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2489 as i32));
                                }
                            }
                        }
                    }
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d res=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2491 as i32), result, cons_hdl) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d res=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2491 as i32), result, cons_hdl);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d res=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2491 as i32), result, cons_hdl);
                                }
                            }
                        }
                    }
                    break '__lbl_gsi_timeout;
                }
            }
            usleep_range((((10000 as i32)) as u64), (((10000 as i32)) as u64));
        }
        if (((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((0 as u32))))) {
            memset((((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *mut core::ffi::c_void), (0 as i32), (2u64));
            (ep_cfg_ctrl).ipa_ep_delay = ((1 as i32)) != 0;
            ipa_cfg_ep_ctrl(clnt_hdl, (((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *const ipa_ep_cfg_ctrl));
        }
        { let __lp = ((&raw mut (*(ep)).gsi_offload_state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((2 as u64)))) as u32))); *__lp = __nv; __nv };
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (ep: %d) disabled\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2507 as i32), clnt_hdl);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (ep: %d) disabled\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2507 as i32), clnt_hdl);
                    }
                }
            }
        }
    } // label: gsi_timeout
    {
        (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *mut u8) });
        (log_info__1).line = (2510 as i32);
        (log_info__1).r#type = (0 as u32);
        (log_info__1).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
        ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
    }
    return result;
    0 as i32
}

// source line 2521
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_enable_wdi_pipe(mut clnt_hdl: u32) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut enable: IpaHwWdiCommonChCmdData_t = core::mem::zeroed::<IpaHwWdiCommonChCmdData_t>();
    let mut holb_cfg: ipa_ep_cfg_holb = core::mem::zeroed::<ipa_ep_cfg_holb>();
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_uc_timeout: {
        result = (0 as i32);
        if (*(ipa3_ctx)).use_pm_wrapper {
            return ipa_pm_wrapper_enable_wdi_pipe(clnt_hdl);
        }
        if ((((clnt_hdl) >= ((*(ipa3_ctx)).ipa_num_pipes))) || (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))).valid) == ((0 as i32))))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d bad parm, %d\n\0".as_ptr()) as *const u8), ((b"ipa_enable_wdi_pipe\0".as_ptr()) as *const u8), (2533 as i32), clnt_hdl) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm, %d\n\0".as_ptr()) as *const u8), ((b"ipa_enable_wdi_pipe\0".as_ptr()) as *const u8), (2533 as i32), clnt_hdl);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm, %d\n\0".as_ptr()) as *const u8), ((b"ipa_enable_wdi_pipe\0".as_ptr()) as *const u8), (2533 as i32), clnt_hdl);
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if ((((((*(ipa3_ctx)).ipa_wdi2_over_gsi) as i32)) != 0) && (((ipa_get_wdi_version()) == ((1 as i32))))) {
            return ipa3_enable_gsi_wdi_pipe(clnt_hdl);
        }
        result = ipa3_uc_state_check();
        if (result) != 0 {
            return result;
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ep=%d\n\0".as_ptr()) as *const u8), ((b"ipa_enable_wdi_pipe\0".as_ptr()) as *const u8), (2544 as i32), clnt_hdl);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ep=%d\n\0".as_ptr()) as *const u8), ((b"ipa_enable_wdi_pipe\0".as_ptr()) as *const u8), (2544 as i32), clnt_hdl);
                    }
                }
            }
        }
        ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))) as *mut ipa3_ep_context);
        if (((((*(ep)).uc_offload_state) as u64)) != ((1 as u64))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d WDI channel bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa_enable_wdi_pipe\0".as_ptr()) as *const u8), (2549 as i32), (*(ep)).uc_offload_state) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d WDI channel bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa_enable_wdi_pipe\0".as_ptr()) as *const u8), (2549 as i32), (*(ep)).uc_offload_state);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d WDI channel bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa_enable_wdi_pipe\0".as_ptr()) as *const u8), (2549 as i32), (*(ep)).uc_offload_state);
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (2552 as i32);
            (log_info).r#type = (0 as u32);
            (log_info).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        IpaHwWdiCommonChCmdParams_t::__bf_set_ipa_pipe_number((((&raw mut (enable).params)) as *mut IpaHwWdiCommonChCmdParams_t), clnt_hdl);
        result = ipa3_uc_send_cmd(IpaHwWdiCommonChCmdData_t::__fld_get_raw32b((((&raw mut (enable))) as *const IpaHwWdiCommonChCmdData_t)), (((99 as i32)) as u32), (((96 as i32)) as u32), ((0 as i32)) != 0, (((3000 as i32)) as u64));
        if (result) != 0 {
            result = ((14 as i32)).wrapping_neg();
            break '__lbl_uc_timeout;
        }
        if (((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))) {
            memset((((((&raw mut (holb_cfg))) as *mut ipa_ep_cfg_holb)) as *mut core::ffi::c_void), (0 as i32), (16u64));
            (holb_cfg).en = (0 as u16);
            (holb_cfg).tmr_val = (0 as u32);
            result = ipa3_cfg_ep_holb(clnt_hdl, (((((&raw mut (holb_cfg))) as *mut ipa_ep_cfg_holb)) as *const ipa_ep_cfg_holb));
        }
        { let __lp = ((&raw mut (*(ep)).uc_offload_state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as u64)) as u32))); *__lp = __nv; __nv };
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (ep: %d) enabled\n\0".as_ptr()) as *const u8), ((b"ipa_enable_wdi_pipe\0".as_ptr()) as *const u8), (2573 as i32), clnt_hdl);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (ep: %d) enabled\n\0".as_ptr()) as *const u8), ((b"ipa_enable_wdi_pipe\0".as_ptr()) as *const u8), (2573 as i32), clnt_hdl);
                    }
                }
            }
        }
    } // label: uc_timeout
    {
        (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *mut u8) });
        (log_info__1).line = (2576 as i32);
        (log_info__1).r#type = (0 as u32);
        (log_info__1).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
        ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
    }
    return result;
    0 as i32
}

// source line 2589
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_disable_wdi_pipe(mut clnt_hdl: u32) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut disable: IpaHwWdiCommonChCmdData_t = core::mem::zeroed::<IpaHwWdiCommonChCmdData_t>();
    let mut ep_cfg_ctrl: ipa_ep_cfg_ctrl = core::mem::zeroed::<ipa_ep_cfg_ctrl>();
    let mut cons_hdl: u32 = 0 as u32;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_uc_timeout: {
        result = (0 as i32);
        if (*(ipa3_ctx)).use_pm_wrapper {
            return ipa_pm_wrapper_disable_pipe(clnt_hdl);
        }
        if ((((clnt_hdl) >= ((*(ipa3_ctx)).ipa_num_pipes))) || (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))).valid) == ((0 as i32))))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d bad parm, %d\n\0".as_ptr()) as *const u8), ((b"ipa_disable_wdi_pipe\0".as_ptr()) as *const u8), (2602 as i32), clnt_hdl) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm, %d\n\0".as_ptr()) as *const u8), ((b"ipa_disable_wdi_pipe\0".as_ptr()) as *const u8), (2602 as i32), clnt_hdl);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm, %d\n\0".as_ptr()) as *const u8), ((b"ipa_disable_wdi_pipe\0".as_ptr()) as *const u8), (2602 as i32), clnt_hdl);
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if ((((((*(ipa3_ctx)).ipa_wdi2_over_gsi) as i32)) != 0) && (((ipa_get_wdi_version()) == ((1 as i32))))) {
            return ipa3_disable_gsi_wdi_pipe(clnt_hdl);
        }
        result = ipa3_uc_state_check();
        if (result) != 0 {
            return result;
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ep=%d\n\0".as_ptr()) as *const u8), ((b"ipa_disable_wdi_pipe\0".as_ptr()) as *const u8), (2613 as i32), clnt_hdl);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ep=%d\n\0".as_ptr()) as *const u8), ((b"ipa_disable_wdi_pipe\0".as_ptr()) as *const u8), (2613 as i32), clnt_hdl);
                    }
                }
            }
        }
        ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))) as *mut ipa3_ep_context);
        if (((((*(ep)).uc_offload_state) as u64)) != ((3 as u64))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d WDI channel bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa_disable_wdi_pipe\0".as_ptr()) as *const u8), (2618 as i32), (*(ep)).uc_offload_state) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d WDI channel bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa_disable_wdi_pipe\0".as_ptr()) as *const u8), (2618 as i32), (*(ep)).uc_offload_state);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d WDI channel bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa_disable_wdi_pipe\0".as_ptr()) as *const u8), (2618 as i32), (*(ep)).uc_offload_state);
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (2621 as i32);
            (log_info).r#type = (0 as u32);
            (log_info).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        result = ipa3_disable_data_path(clnt_hdl);
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d disable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa_disable_wdi_pipe\0".as_ptr()) as *const u8), (2626 as i32), result, clnt_hdl) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d disable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa_disable_wdi_pipe\0".as_ptr()) as *const u8), (2626 as i32), result, clnt_hdl);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d disable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa_disable_wdi_pipe\0".as_ptr()) as *const u8), (2626 as i32), result, clnt_hdl);
                        }
                    }
                }
            }
            result = ((1 as i32)).wrapping_neg();
            break '__lbl_uc_timeout;
        }
        if (((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((0 as u32))))) {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Stopping PROD channel - hdl=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa_disable_wdi_pipe\0".as_ptr()) as *const u8), (2638 as i32), clnt_hdl, (*(ep)).client);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Stopping PROD channel - hdl=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa_disable_wdi_pipe\0".as_ptr()) as *const u8), (2638 as i32), clnt_hdl, (*(ep)).client);
                        }
                    }
                }
            }
            memset((((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *mut core::ffi::c_void), (0 as i32), (2u64));
            ipa_cfg_ep_ctrl(clnt_hdl, (((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *const ipa_ep_cfg_ctrl));
            cons_hdl = ((ipa_get_ep_mapping((((11 as i32)) as u32))) as u32);
            if ((cons_hdl) == (((((1 as i32)).wrapping_neg()) as u32))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Client %u is not mapped\n\0".as_ptr()) as *const u8), ((b"ipa_disable_wdi_pipe\0".as_ptr()) as *const u8), (2646 as i32), (11 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Client %u is not mapped\n\0".as_ptr()) as *const u8), ((b"ipa_disable_wdi_pipe\0".as_ptr()) as *const u8), (2646 as i32), (11 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Client %u is not mapped\n\0".as_ptr()) as *const u8), ((b"ipa_disable_wdi_pipe\0".as_ptr()) as *const u8), (2646 as i32), (11 as i32));
                            }
                        }
                    }
                }
                break '__lbl_uc_timeout;
            }
            if ((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((cons_hdl) as isize))).valid) == ((1 as i32))) {
                result = ipa3_disable_data_path(cons_hdl);
                if (result) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d disable data path failed\n\0".as_ptr()) as *const u8), ((b"ipa_disable_wdi_pipe\0".as_ptr()) as *const u8), (2652 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d disable data path failed\n\0".as_ptr()) as *const u8), ((b"ipa_disable_wdi_pipe\0".as_ptr()) as *const u8), (2652 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d disable data path failed\n\0".as_ptr()) as *const u8), ((b"ipa_disable_wdi_pipe\0".as_ptr()) as *const u8), (2652 as i32));
                                }
                            }
                        }
                    }
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d res=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa_disable_wdi_pipe\0".as_ptr()) as *const u8), (2654 as i32), result, cons_hdl) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d res=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa_disable_wdi_pipe\0".as_ptr()) as *const u8), (2654 as i32), result, cons_hdl);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d res=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa_disable_wdi_pipe\0".as_ptr()) as *const u8), (2654 as i32), result, cons_hdl);
                                }
                            }
                        }
                    }
                    result = ((1 as i32)).wrapping_neg();
                    break '__lbl_uc_timeout;
                }
            }
            usleep_range((((10000 as i32)) as u64), (((10000 as i32)) as u64));
        }
        IpaHwWdiCommonChCmdParams_t::__bf_set_ipa_pipe_number((((&raw mut (disable).params)) as *mut IpaHwWdiCommonChCmdParams_t), clnt_hdl);
        result = ipa3_uc_send_cmd(IpaHwWdiCommonChCmdData_t::__fld_get_raw32b((((&raw mut (disable))) as *const IpaHwWdiCommonChCmdData_t)), (((100 as i32)) as u32), (((96 as i32)) as u32), ((0 as i32)) != 0, (((3000 as i32)) as u64));
        if (result) != 0 {
            result = ((14 as i32)).wrapping_neg();
            break '__lbl_uc_timeout;
        }
        if (((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((0 as u32))))) {
            memset((((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *mut core::ffi::c_void), (0 as i32), (2u64));
            (ep_cfg_ctrl).ipa_ep_delay = ((1 as i32)) != 0;
            ipa_cfg_ep_ctrl(clnt_hdl, (((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *const ipa_ep_cfg_ctrl));
        }
        { let __lp = ((&raw mut (*(ep)).uc_offload_state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((2 as u64)))) as u32))); *__lp = __nv; __nv };
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (ep: %d) disabled\n\0".as_ptr()) as *const u8), ((b"ipa_disable_wdi_pipe\0".as_ptr()) as *const u8), (2682 as i32), clnt_hdl);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (ep: %d) disabled\n\0".as_ptr()) as *const u8), ((b"ipa_disable_wdi_pipe\0".as_ptr()) as *const u8), (2682 as i32), clnt_hdl);
                    }
                }
            }
        }
    } // label: uc_timeout
    {
        (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *mut u8) });
        (log_info__1).line = (2686 as i32);
        (log_info__1).r#type = (0 as u32);
        (log_info__1).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
        ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
    }
    return result;
    0 as i32
}

// source line 2691
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_resume_gsi_wdi_pipe(mut clnt_hdl: u32) -> i32 {
    let mut result: i32 = (0 as i32);
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut ep_cfg_ctrl: ipa_ep_cfg_ctrl = core::mem::zeroed::<ipa_ep_cfg_ctrl>();
    let mut chan_info: gsi_chan_info = core::mem::zeroed::<gsi_chan_info>();
    let mut gsi_scratch: gsi_channel_scratch = core::mem::zeroed::<gsi_channel_scratch>();
    let mut pcmd_t: *mut IpaHwOffloadStatsAllocCmdData_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut IpaHwOffloadStatsAllocCmdData_t);
    let mut holb_max_cnt: u32 = (((*(ipa3_ctx)).uc_ctx).holb_monitor).max_cnt_wlan;
    let mut res: i32 = (0 as i32);
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ep=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_resume_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2702 as i32), clnt_hdl);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ep=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_resume_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2702 as i32), clnt_hdl);
                }
            }
        }
    }
    ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))) as *mut ipa3_ep_context);
    if (((((*(ep)).gsi_offload_state) as u64)) != ((3 as u64))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d WDI channel bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa3_resume_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2706 as i32), (*(ep)).gsi_offload_state) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d WDI channel bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa3_resume_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2706 as i32), (*(ep)).gsi_offload_state);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d WDI channel bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa3_resume_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2706 as i32), (*(ep)).gsi_offload_state);
                    }
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (2709 as i32);
        (log_info).r#type = (0 as u32);
        (log_info).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    memset((((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *mut core::ffi::c_void), (0 as i32), (2u64));
    result = ipa_cfg_ep_ctrl(clnt_hdl, (((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *const ipa_ep_cfg_ctrl));
    if (result) != 0 {
        { {
}
_printk(((b"\x013ipa %s:%d client (ep: %d) fail un-susp/delay result=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_resume_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2715 as i32), clnt_hdl, result) };
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (ep: %d) fail un-susp/delay result=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_resume_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2715 as i32), clnt_hdl, result);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (ep: %d) fail un-susp/delay result=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_resume_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2715 as i32), clnt_hdl, result);
                }
            }
        }
    } else {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (ep: %d) un-susp/delay\n\0".as_ptr()) as *const u8), ((b"ipa3_resume_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2717 as i32), clnt_hdl);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (ep: %d) un-susp/delay\n\0".as_ptr()) as *const u8), ((b"ipa3_resume_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2717 as i32), clnt_hdl);
                }
            }
        }
    }
    result = gsi_start_channel((*(ep)).gsi_chan_hdl);
    if ((result) != ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d gsi_start_channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_resume_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2721 as i32), result) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d gsi_start_channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_resume_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2721 as i32), result);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d gsi_start_channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_resume_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2721 as i32), result);
                    }
                }
            }
        }
        ipa_assert();
    }
    if (((((((((((((((*(ep)).client) == ((((19 as i32)) as u32)))) || ((((*(ep)).client) == ((((13 as i32)) as u32)))))) || ((((*(ep)).client) == ((((11 as i32)) as u32)))))) || ((((*(ep)).client) == ((((87 as i32)) as u32)))))) || ((((*(ep)).client) == ((((89 as i32)) as u32)))))) || ((((*(ep)).client) == ((((91 as i32)) as u32)))))) || ((((*(ep)).client) == ((((93 as i32)) as u32))))) {
        res = ipa3_uc_client_add_holb_monitor((((*(ep)).gsi_chan_hdl) as u16), (((3 as i32)) as u32), holb_max_cnt, (0 as u8));
        if (res) != 0 {
            { {
}
_printk(((b"\x013ipa %s:%d Add HOLB monitor failed for gsi ch %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_resume_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2730 as i32), (*(ep)).gsi_chan_hdl) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Add HOLB monitor failed for gsi ch %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_resume_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2730 as i32), (*(ep)).gsi_chan_hdl);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Add HOLB monitor failed for gsi ch %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_resume_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2730 as i32), (*(ep)).gsi_chan_hdl);
                    }
                }
            }
        }
    }
    pcmd_t = (((((((&raw mut (*(ipa3_ctx)).gsi_info)) as *mut IpaHwOffloadStatsAllocCmdData_t)).wrapping_offset(((3 as i32)) as isize))) as *mut IpaHwOffloadStatsAllocCmdData_t);
    if (((((((((*(ipa3_ctx)).ipa_hw_type) >= ((((17 as i32)) as u32)))) && ((((*(ipa3_ctx)).ipa_hw_type) != ((((18 as i32)) as u32)))))) && ((((*(ipa3_ctx)).ipa_hw_type) != ((((20 as i32)) as u32)))))) && ((((*(ipa3_ctx)).ipa_hw_type) != ((((23 as i32)) as u32))))) {
        if (((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((0 as u32))))) {
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(pcmd_t)).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset(((0 as i32)) as isize))).ch_id)) as *mut u8, (((*(ep)).gsi_chan_hdl) as u8));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(pcmd_t)).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset(((0 as i32)) as isize))).dir)) as *mut u8, (((1 as i32)) as u8));
        } else {
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(pcmd_t)).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset(((1 as i32)) as isize))).ch_id)) as *mut u8, (((*(ep)).gsi_chan_hdl) as u8));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(pcmd_t)).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset(((1 as i32)) as isize))).dir)) as *mut u8, (0 as u8));
        }
        ipa3_uc_debug_stats_alloc((*((((&raw mut (*(ipa3_ctx)).gsi_info)) as *mut IpaHwOffloadStatsAllocCmdData_t)).wrapping_offset(((3 as i32)) as isize)));
    }
    gsi_query_channel_info((*(ep)).gsi_chan_hdl, (((&raw mut (chan_info))) as *mut gsi_chan_info));
    gsi_read_channel_scratch((*(ep)).gsi_chan_hdl, (((&raw mut (gsi_scratch))) as *mut gsi_channel_scratch));
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ch=%lu channel base = 0x%llx , event base 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa3_resume_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2757 as i32), (*(ep)).gsi_chan_hdl, ((*(ep)).gsi_mem_info).chan_ring_base_addr, ((*(ep)).gsi_mem_info).evt_ring_base_addr);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ch=%lu channel base = 0x%llx , event base 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa3_resume_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2757 as i32), (*(ep)).gsi_chan_hdl, ((*(ep)).gsi_mem_info).chan_ring_base_addr, ((*(ep)).gsi_mem_info).evt_ring_base_addr);
                }
            }
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d RP=0x%llx WP=0x%llx ev_valid=%d ERP=0x%llx EWP=0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa3_resume_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2760 as i32), (chan_info).rp, (chan_info).wp, (((chan_info).evt_valid) as i32), (chan_info).evt_rp, (chan_info).evt_wp);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d RP=0x%llx WP=0x%llx ev_valid=%d ERP=0x%llx EWP=0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa3_resume_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2760 as i32), (chan_info).rp, (chan_info).wp, (((chan_info).evt_valid) as i32), (chan_info).evt_rp, (chan_info).evt_wp);
                }
            }
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Scratch 0 = %x Scratch 1 = %x Scratch 2 = %x Scratch 3 = %x\n\0".as_ptr()) as *const u8), ((b"ipa3_resume_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2763 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).data)) as *mut __anon_rec_0dca295237c2)).word1)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).data)) as *mut __anon_rec_0dca295237c2)).word2)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).data)) as *mut __anon_rec_0dca295237c2)).word3)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).data)) as *mut __anon_rec_0dca295237c2)).word4)) as *const u32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Scratch 0 = %x Scratch 1 = %x Scratch 2 = %x Scratch 3 = %x\n\0".as_ptr()) as *const u8), ((b"ipa3_resume_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2763 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).data)) as *mut __anon_rec_0dca295237c2)).word1)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).data)) as *mut __anon_rec_0dca295237c2)).word2)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).data)) as *mut __anon_rec_0dca295237c2)).word3)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).data)) as *mut __anon_rec_0dca295237c2)).word4)) as *const u32));
                }
            }
        }
    }
    { let __lp = ((&raw mut (*(ep)).gsi_offload_state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as u64)) as u32))); *__lp = __nv; __nv };
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_resume_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2766 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_resume_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2766 as i32));
                }
            }
        }
    }
    return result;
}

// source line 2778
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_resume_wdi_pipe(mut clnt_hdl: u32) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut resume: IpaHwWdiCommonChCmdData_t = core::mem::zeroed::<IpaHwWdiCommonChCmdData_t>();
    let mut ep_cfg_ctrl: ipa_ep_cfg_ctrl = core::mem::zeroed::<ipa_ep_cfg_ctrl>();
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_uc_timeout: {
        result = (0 as i32);
        if ((((clnt_hdl) >= ((*(ipa3_ctx)).ipa_num_pipes))) || (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))).valid) == ((0 as i32))))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d bad parm, %d\n\0".as_ptr()) as *const u8), ((b"ipa_resume_wdi_pipe\0".as_ptr()) as *const u8), (2787 as i32), clnt_hdl) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm, %d\n\0".as_ptr()) as *const u8), ((b"ipa_resume_wdi_pipe\0".as_ptr()) as *const u8), (2787 as i32), clnt_hdl);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm, %d\n\0".as_ptr()) as *const u8), ((b"ipa_resume_wdi_pipe\0".as_ptr()) as *const u8), (2787 as i32), clnt_hdl);
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if ((((((*(ipa3_ctx)).ipa_wdi2_over_gsi) as i32)) != 0) && (((ipa_get_wdi_version()) == ((1 as i32))))) {
            return ipa3_resume_gsi_wdi_pipe(clnt_hdl);
        }
        result = ipa3_uc_state_check();
        if (result) != 0 {
            return result;
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ep=%d\n\0".as_ptr()) as *const u8), ((b"ipa_resume_wdi_pipe\0".as_ptr()) as *const u8), (2798 as i32), clnt_hdl);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ep=%d\n\0".as_ptr()) as *const u8), ((b"ipa_resume_wdi_pipe\0".as_ptr()) as *const u8), (2798 as i32), clnt_hdl);
                    }
                }
            }
        }
        ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))) as *mut ipa3_ep_context);
        if (((((*(ep)).uc_offload_state) as u64)) != ((3 as u64))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d WDI channel bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa_resume_wdi_pipe\0".as_ptr()) as *const u8), (2803 as i32), (*(ep)).uc_offload_state) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d WDI channel bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa_resume_wdi_pipe\0".as_ptr()) as *const u8), (2803 as i32), (*(ep)).uc_offload_state);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d WDI channel bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa_resume_wdi_pipe\0".as_ptr()) as *const u8), (2803 as i32), (*(ep)).uc_offload_state);
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (2806 as i32);
            (log_info).r#type = (0 as u32);
            (log_info).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        IpaHwWdiCommonChCmdParams_t::__bf_set_ipa_pipe_number((((&raw mut (resume).params)) as *mut IpaHwWdiCommonChCmdParams_t), clnt_hdl);
        result = ipa3_uc_send_cmd(IpaHwWdiCommonChCmdData_t::__fld_get_raw32b((((&raw mut (resume))) as *const IpaHwWdiCommonChCmdData_t)), (((102 as i32)) as u32), (((96 as i32)) as u32), ((0 as i32)) != 0, (((3000 as i32)) as u64));
        if (result) != 0 {
            result = ((14 as i32)).wrapping_neg();
            {
                (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *mut u8) });
                (log_info__1).line = (2816 as i32);
                (log_info__1).r#type = (0 as u32);
                (log_info__1).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
                ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
            }
            break '__lbl_uc_timeout;
        }
        memset((((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *mut core::ffi::c_void), (0 as i32), (2u64));
        result = ipa_cfg_ep_ctrl(clnt_hdl, (((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *const ipa_ep_cfg_ctrl));
        if (result) != 0 {
            { {
}
_printk(((b"\x013ipa %s:%d client (ep: %d) fail un-susp/delay result=%d\n\0".as_ptr()) as *const u8), ((b"ipa_resume_wdi_pipe\0".as_ptr()) as *const u8), (2824 as i32), clnt_hdl, result) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (ep: %d) fail un-susp/delay result=%d\n\0".as_ptr()) as *const u8), ((b"ipa_resume_wdi_pipe\0".as_ptr()) as *const u8), (2824 as i32), clnt_hdl, result);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (ep: %d) fail un-susp/delay result=%d\n\0".as_ptr()) as *const u8), ((b"ipa_resume_wdi_pipe\0".as_ptr()) as *const u8), (2824 as i32), clnt_hdl, result);
                    }
                }
            }
        } else {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (ep: %d) un-susp/delay\n\0".as_ptr()) as *const u8), ((b"ipa_resume_wdi_pipe\0".as_ptr()) as *const u8), (2826 as i32), clnt_hdl);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (ep: %d) un-susp/delay\n\0".as_ptr()) as *const u8), ((b"ipa_resume_wdi_pipe\0".as_ptr()) as *const u8), (2826 as i32), clnt_hdl);
                    }
                }
            }
        }
        { let __lp = ((&raw mut (*(ep)).uc_offload_state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as u64)) as u32))); *__lp = __nv; __nv };
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (ep: %d) resumed\n\0".as_ptr()) as *const u8), ((b"ipa_resume_wdi_pipe\0".as_ptr()) as *const u8), (2829 as i32), clnt_hdl);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (ep: %d) resumed\n\0".as_ptr()) as *const u8), ((b"ipa_resume_wdi_pipe\0".as_ptr()) as *const u8), (2829 as i32), clnt_hdl);
                    }
                }
            }
        }
    } // label: uc_timeout
    return result;
    0 as i32
}

// source line 2836
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_suspend_gsi_wdi_pipe(mut clnt_hdl: u32) -> i32 {
    let mut ipa_ep_idx: i32 = 0 as i32;
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut res: i32 = 0 as i32;
    let mut source_pipe_bitmask: u32 = 0 as u32;
    let mut source_pipe_reg_idx: u32 = 0 as u32;
    let mut disable_force_clear: bool = false;
    let mut ep_ctrl_scnd: ipahal_ep_cfg_ctrl_scnd = core::mem::zeroed::<ipahal_ep_cfg_ctrl_scnd>();
    let mut retry_cnt: i32 = 0 as i32;
    let mut chan_info: gsi_chan_info = core::mem::zeroed::<gsi_chan_info>();
    let mut gsi_scratch: gsi_channel_scratch = core::mem::zeroed::<gsi_channel_scratch>();
    let mut pcmd_t: *mut IpaHwOffloadStatsAllocCmdData_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut IpaHwOffloadStatsAllocCmdData_t);
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                res = (0 as i32);
                source_pipe_bitmask = (0 as u32);
                source_pipe_reg_idx = (0 as u32);
                disable_force_clear = ((0 as i32)) != 0;
                ep_ctrl_scnd = { let mut __init: ipahal_ep_cfg_ctrl_scnd = core::mem::zeroed();
__init.endp_delay = ((0 as i32)) != 0;
__init };
                retry_cnt = (0 as i32);
                pcmd_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut IpaHwOffloadStatsAllocCmdData_t);
                ipa_ep_idx = ipa_get_ep_mapping(ipa3_get_client_mapping(((clnt_hdl) as i32)));
                if ((ipa_ep_idx) < ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d IPA client mapping failed\n\0".as_ptr()) as *const u8), ((b"ipa3_suspend_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2852 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPA client mapping failed\n\0".as_ptr()) as *const u8), ((b"ipa3_suspend_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2852 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPA client mapping failed\n\0".as_ptr()) as *const u8), ((b"ipa3_suspend_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2852 as i32));
                                }
                            }
                        }
                    }
                    return ((1 as i32)).wrapping_neg();
                }
                ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_ep_context);
                if (((((*(ep)).gsi_offload_state) as u64)) != ((7 as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d WDI channel bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa3_suspend_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2859 as i32), (*(ep)).gsi_offload_state) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d WDI channel bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa3_suspend_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2859 as i32), (*(ep)).gsi_offload_state);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d WDI channel bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa3_suspend_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2859 as i32), (*(ep)).gsi_offload_state);
                                }
                            }
                        }
                    }
                    return ((14 as i32)).wrapping_neg();
                }
                if (!(((*(ep)).valid) != 0)) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if (((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((0 as u32))))) {
                    source_pipe_bitmask = ipahal_get_ep_bit(((ipa_ep_idx) as u32));
                    source_pipe_reg_idx = ipahal_get_ep_reg_idx(((ipa_ep_idx) as u32));
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d suspended pipe %d\n\0".as_ptr()) as *const u8), ((b"ipa3_suspend_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2867 as i32), ipa_ep_idx);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d suspended pipe %d\n\0".as_ptr()) as *const u8), ((b"ipa3_suspend_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2867 as i32), ipa_ep_idx);
                                }
                            }
                        }
                    }
                    res = ipa3_enable_force_clear(clnt_hdl, ((0 as i32)) != 0, source_pipe_bitmask, source_pipe_reg_idx);
                    if (res) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d failed to force clear %d\n\0".as_ptr()) as *const u8), ((b"ipa3_suspend_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2876 as i32), res) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to force clear %d\n\0".as_ptr()) as *const u8), ((b"ipa3_suspend_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2876 as i32), res);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to force clear %d\n\0".as_ptr()) as *const u8), ((b"ipa3_suspend_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2876 as i32), res);
                                    }
                                }
                            }
                        }
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d remove delay from SCND reg\n\0".as_ptr()) as *const u8), ((b"ipa3_suspend_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2877 as i32)) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d remove delay from SCND reg\n\0".as_ptr()) as *const u8), ((b"ipa3_suspend_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2877 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d remove delay from SCND reg\n\0".as_ptr()) as *const u8), ((b"ipa3_suspend_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2877 as i32));
                                    }
                                }
                            }
                        }
                        if (*(ipa3_ctx)).ipa_endp_delay_wa_v2 {
                            ipa3_remove_secondary_flow_ctrl((((*(ep)).gsi_chan_hdl) as i32));
                        } else {
                            (ep_ctrl_scnd).endp_delay = ((0 as i32)) != 0;
                            ipahal_write_reg_n_fields((((50 as i32)) as u32), clnt_hdl, (((((&raw mut (ep_ctrl_scnd))) as *mut ipahal_ep_cfg_ctrl_scnd)) as *const core::ffi::c_void));
                        }
                    } else {
                        disable_force_clear = ((1 as i32)) != 0;
                    }
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: retry_gsi_stop
            1 => {
                res = ipa_stop_gsi_channel(((ipa_ep_idx) as u32));
                if ((((((res) != ((0 as i32)))) && (((res) != (((12 as i32)).wrapping_neg()))))) && (((res) != (((11 as i32)).wrapping_neg())))) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed to stop channel res = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_suspend_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2895 as i32), res) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to stop channel res = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_suspend_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2895 as i32), res);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to stop channel res = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_suspend_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2895 as i32), res);
                                }
                            }
                        }
                    }
                    __kforge_lbl = 3; continue '__kforge_sm;
                } else {
                    if ((res) == (((12 as i32)).wrapping_neg())) {
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d GSI stop channel failed retry cnt = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_suspend_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2899 as i32), retry_cnt);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d GSI stop channel failed retry cnt = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_suspend_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2899 as i32), retry_cnt);
                                    }
                                }
                            }
                        }
                        { let __old = retry_cnt; let __nv = (__old).wrapping_add(1); retry_cnt = __nv; __old };
                        if ((retry_cnt) >= ((10 as i32))) {
                            __kforge_lbl = 3; continue '__kforge_sm;
                        }
                        __kforge_lbl = 1; continue '__kforge_sm;
                    } else {
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d GSI channel %ld STOP\n\0".as_ptr()) as *const u8), ((b"ipa3_suspend_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2905 as i32), (*(ep)).gsi_chan_hdl);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d GSI channel %ld STOP\n\0".as_ptr()) as *const u8), ((b"ipa3_suspend_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2905 as i32), (*(ep)).gsi_chan_hdl);
                                    }
                                }
                            }
                        }
                    }
                }
                gsi_query_channel_info((*(ep)).gsi_chan_hdl, (((&raw mut (chan_info))) as *mut gsi_chan_info));
                gsi_read_channel_scratch((*(ep)).gsi_chan_hdl, (((&raw mut (gsi_scratch))) as *mut gsi_channel_scratch));
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ch=%lu channel base = 0x%llx , event base 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa3_suspend_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2912 as i32), (*(ep)).gsi_chan_hdl, ((*(ep)).gsi_mem_info).chan_ring_base_addr, ((*(ep)).gsi_mem_info).evt_ring_base_addr);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ch=%lu channel base = 0x%llx , event base 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa3_suspend_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2912 as i32), (*(ep)).gsi_chan_hdl, ((*(ep)).gsi_mem_info).chan_ring_base_addr, ((*(ep)).gsi_mem_info).evt_ring_base_addr);
                            }
                        }
                    }
                }
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d RP=0x%llx WP=0x%llx ev_valid=%d ERP=0x%llx\0".as_ptr()) as *const u8), ((b"ipa3_suspend_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2915 as i32), (chan_info).rp, (chan_info).wp, (((chan_info).evt_valid) as i32), (chan_info).evt_rp);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d RP=0x%llx WP=0x%llx ev_valid=%d ERP=0x%llx\0".as_ptr()) as *const u8), ((b"ipa3_suspend_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2915 as i32), (chan_info).rp, (chan_info).wp, (((chan_info).evt_valid) as i32), (chan_info).evt_rp);
                            }
                        }
                    }
                }
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d EWP=0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa3_suspend_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2916 as i32), (chan_info).evt_wp);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d EWP=0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa3_suspend_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2916 as i32), (chan_info).evt_wp);
                            }
                        }
                    }
                }
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Scratch 0 = %x Scratch 1 = %x Scratch 2 = %x\0".as_ptr()) as *const u8), ((b"ipa3_suspend_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2919 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).data)) as *mut __anon_rec_0dca295237c2)).word1)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).data)) as *mut __anon_rec_0dca295237c2)).word2)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).data)) as *mut __anon_rec_0dca295237c2)).word3)) as *const u32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Scratch 0 = %x Scratch 1 = %x Scratch 2 = %x\0".as_ptr()) as *const u8), ((b"ipa3_suspend_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2919 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).data)) as *mut __anon_rec_0dca295237c2)).word1)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).data)) as *mut __anon_rec_0dca295237c2)).word2)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).data)) as *mut __anon_rec_0dca295237c2)).word3)) as *const u32));
                            }
                        }
                    }
                }
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Scratch 3 = %x\n\0".as_ptr()) as *const u8), ((b"ipa3_suspend_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2920 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).data)) as *mut __anon_rec_0dca295237c2)).word4)) as *const u32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Scratch 3 = %x\n\0".as_ptr()) as *const u8), ((b"ipa3_suspend_gsi_wdi_pipe\0".as_ptr()) as *const u8), (2920 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).data)) as *mut __anon_rec_0dca295237c2)).word4)) as *const u32));
                            }
                        }
                    }
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_0
            2 => {
                pcmd_t = (((((((&raw mut (*(ipa3_ctx)).gsi_info)) as *mut IpaHwOffloadStatsAllocCmdData_t)).wrapping_offset(((3 as i32)) as isize))) as *mut IpaHwOffloadStatsAllocCmdData_t);
                if (((((((((*(ipa3_ctx)).ipa_hw_type) >= ((((17 as i32)) as u32)))) && ((((*(ipa3_ctx)).ipa_hw_type) != ((((18 as i32)) as u32)))))) && ((((*(ipa3_ctx)).ipa_hw_type) != ((((20 as i32)) as u32)))))) && ((((*(ipa3_ctx)).ipa_hw_type) != ((((23 as i32)) as u32))))) {
                    if (((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((0 as u32))))) {
                        core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(pcmd_t)).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset(((0 as i32)) as isize))).ch_id)) as *mut u8, (((255 as i32)) as u8));
                        core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(pcmd_t)).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset(((0 as i32)) as isize))).dir)) as *mut u8, (((1 as i32)) as u8));
                    } else {
                        core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(pcmd_t)).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset(((1 as i32)) as isize))).ch_id)) as *mut u8, (((255 as i32)) as u8));
                        core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(pcmd_t)).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset(((1 as i32)) as isize))).dir)) as *mut u8, (0 as u8));
                    }
                    ipa3_uc_debug_stats_alloc((*((((&raw mut (*(ipa3_ctx)).gsi_info)) as *mut IpaHwOffloadStatsAllocCmdData_t)).wrapping_offset(((3 as i32)) as isize)));
                }
                if disable_force_clear {
                    ipa3_disable_force_clear(clnt_hdl);
                }
                {
                    (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *mut u8) });
                    (log_info).line = (2944 as i32);
                    (log_info).r#type = (0 as u32);
                    (log_info).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
                    ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                }
                { let __lp = ((&raw mut (*(ep)).gsi_offload_state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((4 as u64)))) as u32))); *__lp = __nv; __nv };
                return res;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: fail_stop_channel
            3 => {
                ipa_assert();
                return res;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 2960
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_suspend_wdi_pipe(mut clnt_hdl: u32) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut suspend: IpaHwWdiCommonChCmdData_t = core::mem::zeroed::<IpaHwWdiCommonChCmdData_t>();
    let mut ep_cfg_ctrl: ipa_ep_cfg_ctrl = core::mem::zeroed::<ipa_ep_cfg_ctrl>();
    let mut source_pipe_bitmask: u32 = 0 as u32;
    let mut source_pipe_reg_idx: u32 = 0 as u32;
    let mut disable_force_clear: bool = false;
    let mut ep_ctrl_scnd: ipahal_ep_cfg_ctrl_scnd = core::mem::zeroed::<ipahal_ep_cfg_ctrl_scnd>();
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_uc_timeout: {
        result = (0 as i32);
        source_pipe_bitmask = (0 as u32);
        source_pipe_reg_idx = (0 as u32);
        disable_force_clear = ((0 as i32)) != 0;
        ep_ctrl_scnd = { let mut __init: ipahal_ep_cfg_ctrl_scnd = core::mem::zeroed();
__init.endp_delay = ((0 as i32)) != 0;
__init };
        if ((((clnt_hdl) >= ((*(ipa3_ctx)).ipa_num_pipes))) || (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))).valid) == ((0 as i32))))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d bad parm, %d\n\0".as_ptr()) as *const u8), ((b"ipa_suspend_wdi_pipe\0".as_ptr()) as *const u8), (2973 as i32), clnt_hdl) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm, %d\n\0".as_ptr()) as *const u8), ((b"ipa_suspend_wdi_pipe\0".as_ptr()) as *const u8), (2973 as i32), clnt_hdl);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm, %d\n\0".as_ptr()) as *const u8), ((b"ipa_suspend_wdi_pipe\0".as_ptr()) as *const u8), (2973 as i32), clnt_hdl);
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if ((((((*(ipa3_ctx)).ipa_wdi2_over_gsi) as i32)) != 0) && (((ipa_get_wdi_version()) == ((1 as i32))))) {
            return ipa3_suspend_gsi_wdi_pipe(clnt_hdl);
        }
        result = ipa3_uc_state_check();
        if (result) != 0 {
            return result;
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ep=%d\n\0".as_ptr()) as *const u8), ((b"ipa_suspend_wdi_pipe\0".as_ptr()) as *const u8), (2984 as i32), clnt_hdl);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ep=%d\n\0".as_ptr()) as *const u8), ((b"ipa_suspend_wdi_pipe\0".as_ptr()) as *const u8), (2984 as i32), clnt_hdl);
                    }
                }
            }
        }
        ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))) as *mut ipa3_ep_context);
        if (((((*(ep)).uc_offload_state) as u64)) != ((7 as u64))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d WDI channel bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa_suspend_wdi_pipe\0".as_ptr()) as *const u8), (2990 as i32), (*(ep)).uc_offload_state) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d WDI channel bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa_suspend_wdi_pipe\0".as_ptr()) as *const u8), (2990 as i32), (*(ep)).uc_offload_state);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d WDI channel bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa_suspend_wdi_pipe\0".as_ptr()) as *const u8), (2990 as i32), (*(ep)).uc_offload_state);
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        IpaHwWdiCommonChCmdParams_t::__bf_set_ipa_pipe_number((((&raw mut (suspend).params)) as *mut IpaHwWdiCommonChCmdParams_t), clnt_hdl);
        if (((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((0 as u32))))) {
            if (*(ipa3_ctx)).ipa_wdi2 {
                source_pipe_bitmask = ipahal_get_ep_bit(clnt_hdl);
                source_pipe_reg_idx = ipahal_get_ep_reg_idx(clnt_hdl);
                result = ipa3_enable_force_clear(clnt_hdl, ((0 as i32)) != 0, source_pipe_bitmask, source_pipe_reg_idx);
                if (result) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed to force clear %d\n\0".as_ptr()) as *const u8), ((b"ipa_suspend_wdi_pipe\0".as_ptr()) as *const u8), (3011 as i32), result) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to force clear %d\n\0".as_ptr()) as *const u8), ((b"ipa_suspend_wdi_pipe\0".as_ptr()) as *const u8), (3011 as i32), result);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to force clear %d\n\0".as_ptr()) as *const u8), ((b"ipa_suspend_wdi_pipe\0".as_ptr()) as *const u8), (3011 as i32), result);
                                }
                            }
                        }
                    }
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d remove delay from SCND reg\n\0".as_ptr()) as *const u8), ((b"ipa_suspend_wdi_pipe\0".as_ptr()) as *const u8), (3012 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d remove delay from SCND reg\n\0".as_ptr()) as *const u8), ((b"ipa_suspend_wdi_pipe\0".as_ptr()) as *const u8), (3012 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d remove delay from SCND reg\n\0".as_ptr()) as *const u8), ((b"ipa_suspend_wdi_pipe\0".as_ptr()) as *const u8), (3012 as i32));
                                }
                            }
                        }
                    }
                    if (*(ipa3_ctx)).ipa_endp_delay_wa_v2 {
                        ipa3_remove_secondary_flow_ctrl((((*(ep)).gsi_chan_hdl) as i32));
                    } else {
                        (ep_ctrl_scnd).endp_delay = ((0 as i32)) != 0;
                        ipahal_write_reg_n_fields((((50 as i32)) as u32), clnt_hdl, (((((&raw mut (ep_ctrl_scnd))) as *mut ipahal_ep_cfg_ctrl_scnd)) as *const core::ffi::c_void));
                    }
                } else {
                    disable_force_clear = ((1 as i32)) != 0;
                }
            }
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Post suspend event first for IPA Producer\n\0".as_ptr()) as *const u8), ((b"ipa_suspend_wdi_pipe\0".as_ptr()) as *const u8), (3027 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Post suspend event first for IPA Producer\n\0".as_ptr()) as *const u8), ((b"ipa_suspend_wdi_pipe\0".as_ptr()) as *const u8), (3027 as i32));
                        }
                    }
                }
            }
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Client: %d clnt_hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_suspend_wdi_pipe\0".as_ptr()) as *const u8), (3028 as i32), (*(ep)).client, clnt_hdl);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Client: %d clnt_hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_suspend_wdi_pipe\0".as_ptr()) as *const u8), (3028 as i32), (*(ep)).client, clnt_hdl);
                        }
                    }
                }
            }
            result = ipa3_uc_send_cmd(IpaHwWdiCommonChCmdData_t::__fld_get_raw32b((((&raw mut (suspend))) as *const IpaHwWdiCommonChCmdData_t)), (((101 as i32)) as u32), (((96 as i32)) as u32), ((0 as i32)) != 0, (((3000 as i32)) as u64));
            if (result) != 0 {
                result = ((14 as i32)).wrapping_neg();
                break '__lbl_uc_timeout;
            }
        }
        memset((((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *mut core::ffi::c_void), (0 as i32), (2u64));
        if (((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))) {
            if (((*(ipa3_ctx)).ipa_hw_type) < ((((14 as i32)) as u32))) {
                (ep_cfg_ctrl).ipa_ep_suspend = ((1 as i32)) != 0;
                result = ipa_cfg_ep_ctrl(clnt_hdl, (((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *const ipa_ep_cfg_ctrl));
                if (result) != 0 {
                    { {
}
_printk(((b"\x013ipa %s:%d (ep: %d) failed to suspend result=%d\n\0".as_ptr()) as *const u8), ((b"ipa_suspend_wdi_pipe\0".as_ptr()) as *const u8), (3047 as i32), clnt_hdl, result) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d (ep: %d) failed to suspend result=%d\n\0".as_ptr()) as *const u8), ((b"ipa_suspend_wdi_pipe\0".as_ptr()) as *const u8), (3047 as i32), clnt_hdl, result);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d (ep: %d) failed to suspend result=%d\n\0".as_ptr()) as *const u8), ((b"ipa_suspend_wdi_pipe\0".as_ptr()) as *const u8), (3047 as i32), clnt_hdl, result);
                            }
                        }
                    }
                } else {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d (ep: %d) suspended\n\0".as_ptr()) as *const u8), ((b"ipa_suspend_wdi_pipe\0".as_ptr()) as *const u8), (3049 as i32), clnt_hdl);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d (ep: %d) suspended\n\0".as_ptr()) as *const u8), ((b"ipa_suspend_wdi_pipe\0".as_ptr()) as *const u8), (3049 as i32), clnt_hdl);
                            }
                        }
                    }
                }
            }
        } else {
            (ep_cfg_ctrl).ipa_ep_delay = ((1 as i32)) != 0;
            result = ipa_cfg_ep_ctrl(clnt_hdl, (((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *const ipa_ep_cfg_ctrl));
            if (result) != 0 {
                { {
}
_printk(((b"\x013ipa %s:%d client (ep: %d) failed to delay result=%d\n\0".as_ptr()) as *const u8), ((b"ipa_suspend_wdi_pipe\0".as_ptr()) as *const u8), (3056 as i32), clnt_hdl, result) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (ep: %d) failed to delay result=%d\n\0".as_ptr()) as *const u8), ((b"ipa_suspend_wdi_pipe\0".as_ptr()) as *const u8), (3056 as i32), clnt_hdl, result);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (ep: %d) failed to delay result=%d\n\0".as_ptr()) as *const u8), ((b"ipa_suspend_wdi_pipe\0".as_ptr()) as *const u8), (3056 as i32), clnt_hdl, result);
                        }
                    }
                }
            } else {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (ep: %d) delayed\n\0".as_ptr()) as *const u8), ((b"ipa_suspend_wdi_pipe\0".as_ptr()) as *const u8), (3058 as i32), clnt_hdl);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (ep: %d) delayed\n\0".as_ptr()) as *const u8), ((b"ipa_suspend_wdi_pipe\0".as_ptr()) as *const u8), (3058 as i32), clnt_hdl);
                        }
                    }
                }
            }
        }
        if (((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))) {
            result = ipa3_uc_send_cmd(IpaHwWdiCommonChCmdData_t::__fld_get_raw32b((((&raw mut (suspend))) as *const IpaHwWdiCommonChCmdData_t)), (((101 as i32)) as u32), (((96 as i32)) as u32), ((0 as i32)) != 0, (((3000 as i32)) as u64));
            if (result) != 0 {
                result = ((14 as i32)).wrapping_neg();
                break '__lbl_uc_timeout;
            }
        }
        if disable_force_clear {
            ipa3_disable_force_clear(clnt_hdl);
        }
        (*(ipa3_ctx)).tag_process_before_gating = ((1 as i32)) != 0;
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (3077 as i32);
            (log_info).r#type = (0 as u32);
            (log_info).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
            ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        { let __lp = ((&raw mut (*(ep)).uc_offload_state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((4 as u64)))) as u32))); *__lp = __nv; __nv };
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (ep: %d) suspended\n\0".as_ptr()) as *const u8), ((b"ipa_suspend_wdi_pipe\0".as_ptr()) as *const u8), (3079 as i32), clnt_hdl);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (ep: %d) suspended\n\0".as_ptr()) as *const u8), ((b"ipa_suspend_wdi_pipe\0".as_ptr()) as *const u8), (3079 as i32), clnt_hdl);
                    }
                }
            }
        }
    } // label: uc_timeout
    return result;
    0 as i32
}

// source line 3093
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_broadcast_wdi_quota_reach_ind(mut fid: u32, mut num_bytes: u64) -> i32 {
    {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_broadcast_wdi_quota_reach_ind\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Quota reached indication on fid(%d) Mbytes(%lu)\n\0".as_ptr()) as *const u8), ((b"ipa_broadcast_wdi_quota_reach_ind\0".as_ptr()) as *const u8), (3097 as i32), fid, num_bytes) };
}
 };
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Quota reached indication on fid(%d) Mbytes(%lu)\n\0".as_ptr()) as *const u8), ((b"ipa_broadcast_wdi_quota_reach_ind\0".as_ptr()) as *const u8), (3097 as i32), fid, num_bytes);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Quota reached indication on fid(%d) Mbytes(%lu)\n\0".as_ptr()) as *const u8), ((b"ipa_broadcast_wdi_quota_reach_ind\0".as_ptr()) as *const u8), (3097 as i32), fid, num_bytes);
                }
            }
        }
    }
    ipa3_broadcast_quota_reach_ind((0 as u32), (((2 as i32)) as u32), ((0 as i32)) != 0);
    return (0 as i32);
}

// source line 3103
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_write_qmapid_gsi_wdi_pipe(mut clnt_hdl: u32, mut qmap_id: u8) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut gsi_scratch3: gsi_wdi_channel_scratch3_reg = core::mem::zeroed::<gsi_wdi_channel_scratch3_reg>();
    let mut gsi_scratch2: gsi_wdi2_channel_scratch2_reg = core::mem::zeroed::<gsi_wdi2_channel_scratch2_reg>();
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_fail_write_channel_scratch: {
        result = (0 as i32);
        ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))) as *mut ipa3_ep_context);
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (3111 as i32);
            (log_info).r#type = (0 as u32);
            (log_info).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        if (((*(ipa3_ctx)).ipa_hw_type) < ((((18 as i32)) as u32))) {
            memset((((((&raw mut (gsi_scratch3))) as *mut gsi_wdi_channel_scratch3_reg)) as *mut core::ffi::c_void), (0 as i32), (4u64));
            gsi_wdi_channel_scratch3::__bf_set_qmap_id((((&raw mut (gsi_scratch3).wdi)) as *mut gsi_wdi_channel_scratch3), ((qmap_id) as u32));
            gsi_wdi_channel_scratch3::__bf_set_endp_metadatareg_offset((((&raw mut (gsi_scratch3).wdi)) as *mut gsi_wdi_channel_scratch3), { let __a: u32 = ipahal_get_reg_mn_ofst((((60 as i32)) as u32), (0 as u32), clnt_hdl); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
            result = gsi_write_channel_scratch3_reg((*(ep)).gsi_chan_hdl, gsi_scratch3);
        } else {
            memset((((((&raw mut (gsi_scratch2))) as *mut gsi_wdi2_channel_scratch2_reg)) as *mut core::ffi::c_void), (0 as i32), (4u64));
            gsi_wdi2_channel_scratch2::__bf_set_qmap_id((((&raw mut (gsi_scratch2).wdi)) as *mut gsi_wdi2_channel_scratch2), ((qmap_id) as u32));
            gsi_wdi2_channel_scratch2::__bf_set_endp_metadatareg_offset((((&raw mut (gsi_scratch2).wdi)) as *mut gsi_wdi2_channel_scratch2), { let __a: u32 = ipahal_get_reg_mn_ofst((((60 as i32)) as u32), (0 as u32), clnt_hdl); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
            result = gsi_write_channel_scratch2_reg((*(ep)).gsi_chan_hdl, gsi_scratch2);
        }
        if ((result) != ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d gsi_write_channel_scratch failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_write_qmapid_gsi_wdi_pipe\0".as_ptr()) as *const u8), (3132 as i32), result) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d gsi_write_channel_scratch failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_write_qmapid_gsi_wdi_pipe\0".as_ptr()) as *const u8), (3132 as i32), result);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d gsi_write_channel_scratch failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_write_qmapid_gsi_wdi_pipe\0".as_ptr()) as *const u8), (3132 as i32), result);
                        }
                    }
                }
            }
            break '__lbl_fail_write_channel_scratch;
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (ep: %d) qmap_id %d updated\n\0".as_ptr()) as *const u8), ((b"ipa3_write_qmapid_gsi_wdi_pipe\0".as_ptr()) as *const u8), (3136 as i32), clnt_hdl, ((qmap_id) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (ep: %d) qmap_id %d updated\n\0".as_ptr()) as *const u8), ((b"ipa3_write_qmapid_gsi_wdi_pipe\0".as_ptr()) as *const u8), (3136 as i32), clnt_hdl, ((qmap_id) as i32));
                    }
                }
            }
        }
        {
            (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *mut u8) });
            (log_info__1).line = (3137 as i32);
            (log_info__1).r#type = (0 as u32);
            (log_info__1).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
            ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
        }
        return (0 as i32);
    } // label: fail_write_channel_scratch
    ipa_assert();
    return result;
    0 as i32
}

// source line 3143
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_write_qmapid_wdi_pipe(mut clnt_hdl: u32, mut qmap_id: u8) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut qmap: IpaHwWdiRxExtCfgCmdData_t = core::mem::zeroed::<IpaHwWdiRxExtCfgCmdData_t>();
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__2: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_uc_timeout: {
        result = (0 as i32);
        if ((((clnt_hdl) >= ((*(ipa3_ctx)).ipa_num_pipes))) || (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))).valid) == ((0 as i32))))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_write_qmapid_wdi_pipe\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad parm, %d\n\0".as_ptr()) as *const u8), ((b"ipa3_write_qmapid_wdi_pipe\0".as_ptr()) as *const u8), (3151 as i32), clnt_hdl) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm, %d\n\0".as_ptr()) as *const u8), ((b"ipa3_write_qmapid_wdi_pipe\0".as_ptr()) as *const u8), (3151 as i32), clnt_hdl);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm, %d\n\0".as_ptr()) as *const u8), ((b"ipa3_write_qmapid_wdi_pipe\0".as_ptr()) as *const u8), (3151 as i32), clnt_hdl);
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if (*(ipa3_ctx)).ipa_wdi2_over_gsi {
            return ipa3_write_qmapid_gsi_wdi_pipe(clnt_hdl, qmap_id);
        }
        result = ipa3_uc_state_check();
        if (result) != 0 {
            return result;
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ep=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_write_qmapid_wdi_pipe\0".as_ptr()) as *const u8), (3161 as i32), clnt_hdl);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ep=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_write_qmapid_wdi_pipe\0".as_ptr()) as *const u8), (3161 as i32), clnt_hdl);
                    }
                }
            }
        }
        ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))) as *mut ipa3_ep_context);
        if (!(((((((*(ep)).uc_offload_state) as u64)) & ((1 as u64)))) != 0)) {
            {
                { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_write_qmapid_wdi_pipe\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d WDI channel bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa3_write_qmapid_wdi_pipe\0".as_ptr()) as *const u8), (3166 as i32), (*(ep)).uc_offload_state) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d WDI channel bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa3_write_qmapid_wdi_pipe\0".as_ptr()) as *const u8), (3166 as i32), (*(ep)).uc_offload_state);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d WDI channel bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa3_write_qmapid_wdi_pipe\0".as_ptr()) as *const u8), (3166 as i32), (*(ep)).uc_offload_state);
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (3169 as i32);
            (log_info).r#type = (0 as u32);
            (log_info).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        IpaHwWdiRxExtCfgCmdParams_t::__bf_set_ipa_pipe_number((((&raw mut (qmap).params)) as *mut IpaHwWdiRxExtCfgCmdParams_t), clnt_hdl);
        IpaHwWdiRxExtCfgCmdParams_t::__bf_set_qmap_id((((&raw mut (qmap).params)) as *mut IpaHwWdiRxExtCfgCmdParams_t), ((qmap_id) as u32));
        result = ipa3_uc_send_cmd(IpaHwWdiRxExtCfgCmdData_t::__fld_get_raw32b((((&raw mut (qmap))) as *const IpaHwWdiRxExtCfgCmdData_t)), (((98 as i32)) as u32), (((96 as i32)) as u32), ((0 as i32)) != 0, (((3000 as i32)) as u64));
        if (result) != 0 {
            result = ((14 as i32)).wrapping_neg();
            break '__lbl_uc_timeout;
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (ep: %d) qmap_id %d updated\n\0".as_ptr()) as *const u8), ((b"ipa3_write_qmapid_wdi_pipe\0".as_ptr()) as *const u8), (3183 as i32), clnt_hdl, ((qmap_id) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (ep: %d) qmap_id %d updated\n\0".as_ptr()) as *const u8), ((b"ipa3_write_qmapid_wdi_pipe\0".as_ptr()) as *const u8), (3183 as i32), clnt_hdl, ((qmap_id) as i32));
                    }
                }
            }
        }
    } // label: uc_timeout
    {
        (log_info__2).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_wdi.c\0".as_ptr()) as *mut u8) });
        (log_info__2).line = (3186 as i32);
        (log_info__2).r#type = (0 as u32);
        (log_info__2).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
        ipa3_dec_client_disable_clks((((&raw mut (log_info__2))) as *mut ipa_active_client_logging_info));
    }
    return result;
    0 as i32
}

// source line 3199
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_reg_rdyCB(mut inout: *mut ipa_wdi_uc_ready_params) -> i32 {
    let mut result: i32 = (0 as i32);
    if ((inout) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wdi_uc_ready_params))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d bad parm. inout=%pK \0".as_ptr()) as *const u8), ((b"ipa3_uc_reg_rdyCB\0".as_ptr()) as *const u8), (3205 as i32), inout) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm. inout=%pK \0".as_ptr()) as *const u8), ((b"ipa3_uc_reg_rdyCB\0".as_ptr()) as *const u8), (3205 as i32), inout);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm. inout=%pK \0".as_ptr()) as *const u8), ((b"ipa3_uc_reg_rdyCB\0".as_ptr()) as *const u8), (3205 as i32), inout);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    result = ipa3_uc_state_check();
    if (result) != 0 {
        (*(inout)).is_uC_ready = ((0 as i32)) != 0;
        ((*(ipa3_ctx)).uc_wdi_ctx).uc_ready_cb = (*(inout)).notify;
        ((*(ipa3_ctx)).uc_wdi_ctx).r#priv = (*(inout)).r#priv;
    } else {
        (*(inout)).is_uC_ready = ((1 as i32)) != 0;
    }
    return (0 as i32);
}

// source line 3228
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_dereg_rdyCB() -> i32 {
    ((*(ipa3_ctx)).uc_wdi_ctx).uc_ready_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
    ((*(ipa3_ctx)).uc_wdi_ctx).r#priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 3246
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_uc_wdi_get_dbpa(mut param: *mut ipa_wdi_db_params) -> i32 {
    if ((((param) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wdi_db_params)))) || ((((*(param)).client) >= ((((134 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d bad parm. param=%pK \0".as_ptr()) as *const u8), ((b"ipa_uc_wdi_get_dbpa\0".as_ptr()) as *const u8), (3250 as i32), param) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm. param=%pK \0".as_ptr()) as *const u8), ((b"ipa_uc_wdi_get_dbpa\0".as_ptr()) as *const u8), (3250 as i32), param);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm. param=%pK \0".as_ptr()) as *const u8), ((b"ipa_uc_wdi_get_dbpa\0".as_ptr()) as *const u8), (3250 as i32), param);
                    }
                }
            }
        }
        if !(param).is_null() {
            { {
}
_printk(((b"\x013ipa %s:%d client = %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_wdi_get_dbpa\0".as_ptr()) as *const u8), (3252 as i32), (*(param)).client) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client = %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_wdi_get_dbpa\0".as_ptr()) as *const u8), (3252 as i32), (*(param)).client);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client = %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_wdi_get_dbpa\0".as_ptr()) as *const u8), (3252 as i32), (*(param)).client);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(param)).client) < ((((134 as i32)) as u32)))) && ((((((*(param)).client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))) {
        (*(param)).uc_door_bell_pa = (((((((*(ipa3_ctx)).ipa_wrapper_base).wrapping_add(ipahal_get_reg_base()))).wrapping_add(ipahal_get_reg_mn_ofst((((66 as i32)) as u32), (((1 as i32)) as u32), (((18 as i32)) as u32))))) as u64);
    } else {
        (*(param)).uc_door_bell_pa = (((((((*(ipa3_ctx)).ipa_wrapper_base).wrapping_add(ipahal_get_reg_base()))).wrapping_add(ipahal_get_reg_mn_ofst((((66 as i32)) as u32), (((1 as i32)) as u32), (((16 as i32)) as u32))))) as u64);
    }
    return (0 as i32);
}

// source line 3274
unsafe extern "C" fn ipa3_uc_wdi_loaded_handler() {
    if (!(!(ipa3_ctx).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d IPA ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_wdi_loaded_handler\0".as_ptr()) as *const u8), (3277 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPA ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_wdi_loaded_handler\0".as_ptr()) as *const u8), (3277 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPA ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_wdi_loaded_handler\0".as_ptr()) as *const u8), (3277 as i32));
                    }
                }
            }
        }
        return;
    }
    if (((*(ipa3_ctx)).uc_wdi_ctx).uc_ready_cb).is_some() {
        ((((*(ipa3_ctx)).uc_wdi_ctx).uc_ready_cb).unwrap_unchecked())(((*(ipa3_ctx)).uc_wdi_ctx).r#priv);
        ((*(ipa3_ctx)).uc_wdi_ctx).uc_ready_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
        ((*(ipa3_ctx)).uc_wdi_ctx).r#priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
}

// source line 3291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_create_wdi_mapping(mut num_buffers: u32, mut info: *mut ipa_wdi_buffer_info) -> i32 {
    let mut cb: *mut ipa_smmu_cb_ctx = ipa3_get_smmu_ctx((((1 as i32)) as u32));
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    let mut prot: i32 = (3 as i32);
    if (!(!(info).is_null())) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_create_wdi_mapping\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d info = %pK\n\0".as_ptr()) as *const u8), ((b"ipa3_create_wdi_mapping\0".as_ptr()) as *const u8), (3299 as i32), info) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d info = %pK\n\0".as_ptr()) as *const u8), ((b"ipa3_create_wdi_mapping\0".as_ptr()) as *const u8), (3299 as i32), info);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d info = %pK\n\0".as_ptr()) as *const u8), ((b"ipa3_create_wdi_mapping\0".as_ptr()) as *const u8), (3299 as i32), info);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (!((*(cb)).valid)) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_create_wdi_mapping\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d No SMMU CB setup\n\0".as_ptr()) as *const u8), ((b"ipa3_create_wdi_mapping\0".as_ptr()) as *const u8), (3304 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d No SMMU CB setup\n\0".as_ptr()) as *const u8), ((b"ipa3_create_wdi_mapping\0".as_ptr()) as *const u8), (3304 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d No SMMU CB setup\n\0".as_ptr()) as *const u8), ((b"ipa3_create_wdi_mapping\0".as_ptr()) as *const u8), (3304 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (*((((&raw mut (*(ipa3_ctx)).s1_bypass_arr)) as *mut bool)).wrapping_offset(((1 as i32)) as isize)) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_create_wdi_mapping\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d IPA SMMU not enabled\n\0".as_ptr()) as *const u8), ((b"ipa3_create_wdi_mapping\0".as_ptr()) as *const u8), (3309 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPA SMMU not enabled\n\0".as_ptr()) as *const u8), ((b"ipa3_create_wdi_mapping\0".as_ptr()) as *const u8), (3309 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPA SMMU not enabled\n\0".as_ptr()) as *const u8), ((b"ipa3_create_wdi_mapping\0".as_ptr()) as *const u8), (3309 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_buffers))) { break '__kf_loop_1; }
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d i=%d pa=0x%pa iova=0x%lx sz=0x%zx\n\0".as_ptr()) as *const u8), ((b"ipa3_create_wdi_mapping\0".as_ptr()) as *const u8), (3315 as i32), i, (((&raw mut ((*(info).wrapping_offset((i) as isize))).pa)) as *mut u64), ((*(info).wrapping_offset((i) as isize))).iova, ((*(info).wrapping_offset((i) as isize))).size);
                    }
                }
            }
            ((*(info).wrapping_offset((i) as isize))).result = ipa3_iommu_map((*(cb)).iommu_domain, { let mut __x: u64 = ((*(info).wrapping_offset((i) as isize))).iova;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }, { let mut __x: u64 = ((*(info).wrapping_offset((i) as isize))).pa;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }, { let mut __y: u64 = (4096 as u64);
(({ let __a: u64 = ((((((((*(info).wrapping_offset((i) as isize))).size).wrapping_add(((*(info).wrapping_offset((i) as isize))).pa))).wrapping_sub({ let mut __x: u64 = ((*(info).wrapping_offset((i) as isize))).pa;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }))).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }, prot);
        }
    }
    return ret;
}

// source line 3328
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_release_wdi_mapping(mut num_buffers: u32, mut info: *mut ipa_wdi_buffer_info) -> i32 {
    let mut cb: *mut ipa_smmu_cb_ctx = ipa3_get_smmu_ctx((((1 as i32)) as u32));
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    if (!(!(info).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d info = %pK\n\0".as_ptr()) as *const u8), ((b"ipa3_release_wdi_mapping\0".as_ptr()) as *const u8), (3335 as i32), info) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d info = %pK\n\0".as_ptr()) as *const u8), ((b"ipa3_release_wdi_mapping\0".as_ptr()) as *const u8), (3335 as i32), info);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d info = %pK\n\0".as_ptr()) as *const u8), ((b"ipa3_release_wdi_mapping\0".as_ptr()) as *const u8), (3335 as i32), info);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (!((*(cb)).valid)) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d No SMMU CB setup\n\0".as_ptr()) as *const u8), ((b"ipa3_release_wdi_mapping\0".as_ptr()) as *const u8), (3340 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d No SMMU CB setup\n\0".as_ptr()) as *const u8), ((b"ipa3_release_wdi_mapping\0".as_ptr()) as *const u8), (3340 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d No SMMU CB setup\n\0".as_ptr()) as *const u8), ((b"ipa3_release_wdi_mapping\0".as_ptr()) as *const u8), (3340 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_buffers))) { break '__kf_loop_1; }
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d i=%d pa=0x%pa iova=0x%lx sz=0x%zx\n\0".as_ptr()) as *const u8), ((b"ipa3_release_wdi_mapping\0".as_ptr()) as *const u8), (3346 as i32), i, (((&raw mut ((*(info).wrapping_offset((i) as isize))).pa)) as *mut u64), ((*(info).wrapping_offset((i) as isize))).iova, ((*(info).wrapping_offset((i) as isize))).size);
                    }
                }
            }
            ((*(info).wrapping_offset((i) as isize))).result = ((iommu_unmap((*(cb)).iommu_domain, { let mut __x: u64 = ((*(info).wrapping_offset((i) as isize))).iova;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }, { let mut __y: u64 = (4096 as u64);
(({ let __a: u64 = ((((((((*(info).wrapping_offset((i) as isize))).size).wrapping_add(((*(info).wrapping_offset((i) as isize))).pa))).wrapping_sub({ let mut __x: u64 = ((*(info).wrapping_offset((i) as isize))).pa;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }))).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) })) as i32);
        }
    }
    return ret;
}

// source line 3357
unsafe extern "C" fn ipa_wdi_pm_wrapper_cb(mut p: *mut core::ffi::c_void, mut event: u32) {
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d received pm event %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_pm_wrapper_cb\0".as_ptr()) as *const u8), (3359 as i32), event);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d received pm event %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_pm_wrapper_cb\0".as_ptr()) as *const u8), (3359 as i32), event);
                }
            }
        }
    }
}

// source line 3362
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_pm_wrapper_wdi_set_perf_profile_internal(mut profile: *mut ipa_wdi_perf_profile) -> i32 {
    let mut res: i32 = (0 as i32);
    if ((profile) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wdi_perf_profile))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Invalid input\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_wdi_set_perf_profile_internal\0".as_ptr()) as *const u8), (3367 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid input\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_wdi_set_perf_profile_internal\0".as_ptr()) as *const u8), (3367 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid input\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_wdi_set_perf_profile_internal\0".as_ptr()) as *const u8), (3367 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    res = ipa_pm_set_throughput((ipa_pm_wdi_ctx).ipa_wrapper_pm_hdl, (((*(profile)).max_supported_bw_mbps) as i32));
    if (res) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d fail to set pm throughput\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_wdi_set_perf_profile_internal\0".as_ptr()) as *const u8), (3374 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to set pm throughput\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_wdi_set_perf_profile_internal\0".as_ptr()) as *const u8), (3374 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to set pm throughput\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_wdi_set_perf_profile_internal\0".as_ptr()) as *const u8), (3374 as i32));
                    }
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 3382
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_pm_wrapper_connect_wdi_pipe(mut r#in: *mut ipa_wdi_in_params, mut out: *mut ipa_wdi_out_params) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut pm_params: ipa_pm_register_params = core::mem::zeroed::<ipa_pm_register_params>();
    if (!(((!(r#in).is_null()) && (!(out).is_null())))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d empty parameters. in=%pK out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_connect_wdi_pipe\0".as_ptr()) as *const u8), (3389 as i32), r#in, out) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d empty parameters. in=%pK out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_connect_wdi_pipe\0".as_ptr()) as *const u8), (3389 as i32), r#in, out);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d empty parameters. in=%pK out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_connect_wdi_pipe\0".as_ptr()) as *const u8), (3389 as i32), r#in, out);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((((ipa_pm_wdi_ctx).curr_pm_state) != ((((5 as i32)) as u32)))) && ((((ipa_pm_wdi_ctx).curr_pm_state) != ((0 as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Unexpected current ipa pm state\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_connect_wdi_pipe\0".as_ptr()) as *const u8), (3394 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Unexpected current ipa pm state\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_connect_wdi_pipe\0".as_ptr()) as *const u8), (3394 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Unexpected current ipa pm state\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_connect_wdi_pipe\0".as_ptr()) as *const u8), (3394 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((ipa_pm_wdi_ctx).curr_pm_state) != ((0 as u32))) {
        memset((((((&raw mut (pm_params))) as *mut ipa_pm_register_params)) as *mut core::ffi::c_void), (0 as i32), (32u64));
        (pm_params).name = ((b"wdi\0".as_ptr()) as *const u8);
        (pm_params).callback = Some(ipa_wdi_pm_wrapper_cb);
        (pm_params).user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        (pm_params).group = (0 as u32);
        if (ipa_pm_register((((&raw mut (pm_params))) as *mut ipa_pm_register_params), (((&raw mut (ipa_pm_wdi_ctx).ipa_wrapper_pm_hdl)) as *mut u32))) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to register ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_connect_wdi_pipe\0".as_ptr()) as *const u8), (3405 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to register ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_connect_wdi_pipe\0".as_ptr()) as *const u8), (3405 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to register ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_connect_wdi_pipe\0".as_ptr()) as *const u8), (3405 as i32));
                        }
                    }
                }
            }
            ret = ((14 as i32)).wrapping_neg();
            return ret;
        }
        (ipa_pm_wdi_ctx).curr_pm_state = (0 as u32);
    }
    if (ipa_connect_wdi_pipe(r#in, out)) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d fail to setup pipe\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_connect_wdi_pipe\0".as_ptr()) as *const u8), (3413 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to setup pipe\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_connect_wdi_pipe\0".as_ptr()) as *const u8), (3413 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to setup pipe\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_connect_wdi_pipe\0".as_ptr()) as *const u8), (3413 as i32));
                    }
                }
            }
        }
        ret = ((14 as i32)).wrapping_neg();
        return ret;
    }
    return ret;
}

// source line 3422
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_pm_wrapper_disconnect_wdi_pipe(mut clnt_hdl: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((((ipa_pm_wdi_ctx).curr_pm_state) == ((((2 as i32)) as u32)))) || ((((ipa_pm_wdi_ctx).curr_pm_state) == ((((1 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Unexpected current ipa pm state\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_disconnect_wdi_pipe\0".as_ptr()) as *const u8), (3427 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Unexpected current ipa pm state\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_disconnect_wdi_pipe\0".as_ptr()) as *const u8), (3427 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Unexpected current ipa pm state\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_disconnect_wdi_pipe\0".as_ptr()) as *const u8), (3427 as i32));
                    }
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (ipa_disconnect_wdi_pipe(clnt_hdl)) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d fail to tear down pipe\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_disconnect_wdi_pipe\0".as_ptr()) as *const u8), (3431 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to tear down pipe\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_disconnect_wdi_pipe\0".as_ptr()) as *const u8), (3431 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to tear down pipe\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_disconnect_wdi_pipe\0".as_ptr()) as *const u8), (3431 as i32));
                    }
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (((ipa_pm_wdi_ctx).curr_pm_state) != ((((4 as i32)) as u32))) {
        (ipa_pm_wdi_ctx).curr_pm_state = (((4 as i32)) as u32);
    } else {
        if (ipa_pm_deregister((ipa_pm_wdi_ctx).ipa_wrapper_pm_hdl)) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to deregister ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_disconnect_wdi_pipe\0".as_ptr()) as *const u8), (3440 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to deregister ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_disconnect_wdi_pipe\0".as_ptr()) as *const u8), (3440 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to deregister ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_disconnect_wdi_pipe\0".as_ptr()) as *const u8), (3440 as i32));
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        (ipa_pm_wdi_ctx).curr_pm_state = (((5 as i32)) as u32);
    }
    return ret;
}

// source line 3450
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_pm_wrapper_enable_wdi_pipe(mut clnt_hdl: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((((((ipa_pm_wdi_ctx).curr_pm_state) == ((((4 as i32)) as u32)))) || ((((ipa_pm_wdi_ctx).curr_pm_state) == ((((5 as i32)) as u32)))))) || ((((ipa_pm_wdi_ctx).curr_pm_state) == ((((2 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Unexpected current ipa pm state\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_enable_wdi_pipe\0".as_ptr()) as *const u8), (3456 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Unexpected current ipa pm state\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_enable_wdi_pipe\0".as_ptr()) as *const u8), (3456 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Unexpected current ipa pm state\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_enable_wdi_pipe\0".as_ptr()) as *const u8), (3456 as i32));
                    }
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (((ipa_pm_wdi_ctx).curr_pm_state) != ((((1 as i32)) as u32))) {
        if (ipa_pm_activate_sync((ipa_pm_wdi_ctx).ipa_wrapper_pm_hdl)) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to activate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_enable_wdi_pipe\0".as_ptr()) as *const u8), (3462 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to activate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_enable_wdi_pipe\0".as_ptr()) as *const u8), (3462 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to activate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_enable_wdi_pipe\0".as_ptr()) as *const u8), (3462 as i32));
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        (ipa_pm_wdi_ctx).curr_pm_state = (((1 as i32)) as u32);
    }
    if (ipa_enable_wdi_pipe(clnt_hdl)) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d fail to enable wdi pipe\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_enable_wdi_pipe\0".as_ptr()) as *const u8), (3469 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to enable wdi pipe\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_enable_wdi_pipe\0".as_ptr()) as *const u8), (3469 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to enable wdi pipe\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_enable_wdi_pipe\0".as_ptr()) as *const u8), (3469 as i32));
                    }
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 3476
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_pm_wrapper_disable_pipe(mut clnt_hdl: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((((((ipa_pm_wdi_ctx).curr_pm_state) == ((0 as u32)))) || ((((ipa_pm_wdi_ctx).curr_pm_state) == ((((4 as i32)) as u32)))))) || ((((ipa_pm_wdi_ctx).curr_pm_state) == ((((5 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Unexpected current ipa pm state\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_disable_pipe\0".as_ptr()) as *const u8), (3482 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Unexpected current ipa pm state\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_disable_pipe\0".as_ptr()) as *const u8), (3482 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Unexpected current ipa pm state\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_disable_pipe\0".as_ptr()) as *const u8), (3482 as i32));
                    }
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (ipa_disable_wdi_pipe(clnt_hdl)) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d fail to disable wdi pipe\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_disable_pipe\0".as_ptr()) as *const u8), (3487 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to disable wdi pipe\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_disable_pipe\0".as_ptr()) as *const u8), (3487 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to disable wdi pipe\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_disable_pipe\0".as_ptr()) as *const u8), (3487 as i32));
                    }
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (((ipa_pm_wdi_ctx).curr_pm_state) != ((((2 as i32)) as u32))) {
        (ipa_pm_wdi_ctx).curr_pm_state = (((2 as i32)) as u32);
    } else {
        if (ipa_pm_deactivate_sync((ipa_pm_wdi_ctx).ipa_wrapper_pm_hdl)) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to deactivate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_disable_pipe\0".as_ptr()) as *const u8), (3496 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to deactivate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_disable_pipe\0".as_ptr()) as *const u8), (3496 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to deactivate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wrapper_disable_pipe\0".as_ptr()) as *const u8), (3496 as i32));
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        (ipa_pm_wdi_ctx).curr_pm_state = (((3 as i32)) as u32);
    }
    return ret;
}

