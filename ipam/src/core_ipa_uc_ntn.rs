// ===========================================================================
// LAYER 1: Module Core Logic — ipa_uc_ntn
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_uc_ntn.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_ntn_uc_reg_rdyCB: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_ntn_uc_reg_rdyCB ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_ntn_uc_dereg_rdyCB: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_ntn_uc_dereg_rdyCB ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_setup_uc_ntn_pipes: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_setup_uc_ntn_pipes ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_tear_down_uc_offload_pipes: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_tear_down_uc_offload_pipes ; .previous");

// source line 11
unsafe extern "C" fn ipa3_uc_ntn_event_log_info_handler(mut uc_event_top_mmio: *mut IpaHwEventLogInfoData_t) {
    let mut statsPtr: *mut Ipa3HwEventInfoData_t = (((&raw mut (*(uc_event_top_mmio)).statsInfo)) as *mut Ipa3HwEventInfoData_t);
    if ((((core::ptr::read_unaligned(((&raw mut (*(uc_event_top_mmio)).protocolMask)) as *const u32)) & ((((32 as i32)) as u32)))) == ((0 as u32))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d NTN protocol missing 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_ntn_event_log_info_handler\0".as_ptr()) as *const u8), (19 as i32), core::ptr::read_unaligned(((&raw mut (*(uc_event_top_mmio)).protocolMask)) as *const u32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d NTN protocol missing 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_ntn_event_log_info_handler\0".as_ptr()) as *const u8), (19 as i32), core::ptr::read_unaligned(((&raw mut (*(uc_event_top_mmio)).protocolMask)) as *const u32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d NTN protocol missing 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_ntn_event_log_info_handler\0".as_ptr()) as *const u8), (19 as i32), core::ptr::read_unaligned(((&raw mut (*(uc_event_top_mmio)).protocolMask)) as *const u32));
                    }
                }
            }
        }
        return;
    }
    if ((((IpaHwFeatureInfoParams_t::__bf_get_size((((&raw mut ((*((((&raw mut (*(statsPtr)).featureInfo)) as *mut Ipa3HwFeatureInfoData_t)).wrapping_offset(((5 as i32)) as isize))).params)) as *const IpaHwFeatureInfoParams_t))) as u64)) != ((224u64))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d NTN stats sz invalid exp=%zu is=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_ntn_event_log_info_handler\0".as_ptr()) as *const u8), (27 as i32), (224u64), ((IpaHwFeatureInfoParams_t::__bf_get_size((((&raw mut ((*((((&raw mut (*(statsPtr)).featureInfo)) as *mut Ipa3HwFeatureInfoData_t)).wrapping_offset(((5 as i32)) as isize))).params)) as *const IpaHwFeatureInfoParams_t))) as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d NTN stats sz invalid exp=%zu is=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_ntn_event_log_info_handler\0".as_ptr()) as *const u8), (27 as i32), (224u64), ((IpaHwFeatureInfoParams_t::__bf_get_size((((&raw mut ((*((((&raw mut (*(statsPtr)).featureInfo)) as *mut Ipa3HwFeatureInfoData_t)).wrapping_offset(((5 as i32)) as isize))).params)) as *const IpaHwFeatureInfoParams_t))) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d NTN stats sz invalid exp=%zu is=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_ntn_event_log_info_handler\0".as_ptr()) as *const u8), (27 as i32), (224u64), ((IpaHwFeatureInfoParams_t::__bf_get_size((((&raw mut ((*((((&raw mut (*(statsPtr)).featureInfo)) as *mut Ipa3HwFeatureInfoData_t)).wrapping_offset(((5 as i32)) as isize))).params)) as *const IpaHwFeatureInfoParams_t))) as i32));
                    }
                }
            }
        }
        return;
    }
    ((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_ofst = ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(uc_event_top_mmio)).statsInfo)) as *mut Ipa3HwEventInfoData_t)).baseAddrOffset)) as *const u32)).wrapping_add(IpaHwFeatureInfoParams_t::__bf_get_offset((((&raw mut ((*((((&raw mut (*(statsPtr)).featureInfo)) as *mut Ipa3HwFeatureInfoData_t)).wrapping_offset(((5 as i32)) as isize))).params)) as *const IpaHwFeatureInfoParams_t))));
    {
        { {
}
_printk(((b"\x013ipa %s:%d NTN stats ofst=0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_ntn_event_log_info_handler\0".as_ptr()) as *const u8), (34 as i32), ((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_ofst) };
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d NTN stats ofst=0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_ntn_event_log_info_handler\0".as_ptr()) as *const u8), (34 as i32), ((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_ofst);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d NTN stats ofst=0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_ntn_event_log_info_handler\0".as_ptr()) as *const u8), (34 as i32), ((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_ofst);
                }
            }
        }
    }
    if ((((((((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_ofst) as u64)).wrapping_add((224u64)))) >= ((((((((*((*(ipa3_ctx)).ctrl)).ipa_reg_base_ofst).wrapping_add(ipahal_get_reg_n_ofst((((64 as i32)) as u32), (0 as u32))))).wrapping_add((((*(ipa3_ctx)).smem_sz) as u32)))) as u64))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d uc_ntn_stats 0x%x outside SRAM\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_ntn_event_log_info_handler\0".as_ptr()) as *const u8), (41 as i32), ((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_ofst) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d uc_ntn_stats 0x%x outside SRAM\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_ntn_event_log_info_handler\0".as_ptr()) as *const u8), (41 as i32), ((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_ofst);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d uc_ntn_stats 0x%x outside SRAM\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_ntn_event_log_info_handler\0".as_ptr()) as *const u8), (41 as i32), ((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_ofst);
                    }
                }
            }
        }
        return;
    }
    ((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_mmio = ((__ioremap_prot((((((*(ipa3_ctx)).ipa_wrapper_base).wrapping_add(((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_ofst))) as u64), (224u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init })) as *mut Ipa3HwStatsNTNInfoData_t);
    if (!(!(((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_mmio).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d fail to ioremap uc ntn stats\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_ntn_event_log_info_handler\0".as_ptr()) as *const u8), (50 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to ioremap uc ntn stats\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_ntn_event_log_info_handler\0".as_ptr()) as *const u8), (50 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to ioremap uc ntn stats\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_ntn_event_log_info_handler\0".as_ptr()) as *const u8), (50 as i32));
                    }
                }
            }
        }
        return;
    }
}

// source line 64
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_get_ntn_stats(mut stats: *mut Ipa3HwStatsNTNInfoData_t) -> i32 {
    let mut i: i32 = (0 as i32);
    if core::hint::unlikely((!(!(ipa3_ctx).is_null()))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d IPA driver was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_get_ntn_stats\0".as_ptr()) as *const u8), (74 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPA driver was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_get_ntn_stats\0".as_ptr()) as *const u8), (74 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPA driver was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_get_ntn_stats\0".as_ptr()) as *const u8), (74 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(!(stats).is_null()))) || ((!(!(((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_mmio).is_null())))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d bad parms stats=%pK ntn_stats=%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_get_ntn_stats\0".as_ptr()) as *const u8), (81 as i32), stats, ((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_mmio) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parms stats=%pK ntn_stats=%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_get_ntn_stats\0".as_ptr()) as *const u8), (81 as i32), stats, ((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_mmio);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parms stats=%pK ntn_stats=%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_get_ntn_stats\0".as_ptr()) as *const u8), (81 as i32), stats, ((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_mmio);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_ntn.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_ntn.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_ntn.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (85 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_get_ntn_stats\0".as_ptr()) as *const u8);
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(stats)).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset((i) as isize))).num_pkts_processed)) as *mut u32, core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_mmio)).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset(((0 as i32)) as isize))).num_pkts_processed)) as *const u32));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(stats)).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset((i) as isize))).ring_stats)) as *mut IpaHwRingStats_t)).ringFull)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_mmio)).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset(((0 as i32)) as isize))).ring_stats)) as *mut IpaHwRingStats_t)).ringFull)) as *const u32));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(stats)).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset((i) as isize))).ring_stats)) as *mut IpaHwRingStats_t)).ringEmpty)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_mmio)).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset(((0 as i32)) as isize))).ring_stats)) as *mut IpaHwRingStats_t)).ringEmpty)) as *const u32));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(stats)).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset((i) as isize))).ring_stats)) as *mut IpaHwRingStats_t)).ringUsageHigh)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_mmio)).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset(((0 as i32)) as isize))).ring_stats)) as *mut IpaHwRingStats_t)).ringUsageHigh)) as *const u32));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(stats)).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset((i) as isize))).ring_stats)) as *mut IpaHwRingStats_t)).ringUsageLow)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_mmio)).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset(((0 as i32)) as isize))).ring_stats)) as *mut IpaHwRingStats_t)).ringUsageLow)) as *const u32));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(stats)).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset((i) as isize))).ring_stats)) as *mut IpaHwRingStats_t)).RingUtilCount)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_mmio)).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset(((0 as i32)) as isize))).ring_stats)) as *mut IpaHwRingStats_t)).RingUtilCount)) as *const u32));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(stats)).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset((i) as isize))).gsi_stats)) as *mut IpaHwBamStats_t)).bamFifoFull)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_mmio)).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset(((0 as i32)) as isize))).gsi_stats)) as *mut IpaHwBamStats_t)).bamFifoFull)) as *const u32));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(stats)).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset((i) as isize))).gsi_stats)) as *mut IpaHwBamStats_t)).bamFifoEmpty)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_mmio)).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset(((0 as i32)) as isize))).gsi_stats)) as *mut IpaHwBamStats_t)).bamFifoEmpty)) as *const u32));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(stats)).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset((i) as isize))).gsi_stats)) as *mut IpaHwBamStats_t)).bamFifoUsageHigh)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_mmio)).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset(((0 as i32)) as isize))).gsi_stats)) as *mut IpaHwBamStats_t)).bamFifoUsageHigh)) as *const u32));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(stats)).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset((i) as isize))).gsi_stats)) as *mut IpaHwBamStats_t)).bamFifoUsageLow)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_mmio)).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset(((0 as i32)) as isize))).gsi_stats)) as *mut IpaHwBamStats_t)).bamFifoUsageLow)) as *const u32));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(stats)).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset((i) as isize))).gsi_stats)) as *mut IpaHwBamStats_t)).bamUtilCount)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_mmio)).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset(((0 as i32)) as isize))).gsi_stats)) as *mut IpaHwBamStats_t)).bamUtilCount)) as *const u32));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(stats)).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset((i) as isize))).num_db)) as *mut u32, core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_mmio)).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset(((0 as i32)) as isize))).num_db)) as *const u32));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(stats)).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset((i) as isize))).num_qmb_int_handled)) as *mut u32, core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_mmio)).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset(((0 as i32)) as isize))).num_qmb_int_handled)) as *const u32));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(stats)).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset((i) as isize))).ipa_pipe_number)) as *mut u32, core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_mmio)).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset(((0 as i32)) as isize))).ipa_pipe_number)) as *const u32));
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_2; }
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(stats)).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).num_pkts_processed)) as *mut u32, core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_mmio)).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).num_pkts_processed)) as *const u32));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(stats)).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).ring_stats)) as *mut IpaHwRingStats_t)).ringFull)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_mmio)).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).ring_stats)) as *mut IpaHwRingStats_t)).ringFull)) as *const u32));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(stats)).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).ring_stats)) as *mut IpaHwRingStats_t)).ringEmpty)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_mmio)).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).ring_stats)) as *mut IpaHwRingStats_t)).ringEmpty)) as *const u32));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(stats)).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).ring_stats)) as *mut IpaHwRingStats_t)).ringUsageHigh)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_mmio)).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).ring_stats)) as *mut IpaHwRingStats_t)).ringUsageHigh)) as *const u32));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(stats)).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).ring_stats)) as *mut IpaHwRingStats_t)).ringUsageLow)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_mmio)).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).ring_stats)) as *mut IpaHwRingStats_t)).ringUsageLow)) as *const u32));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(stats)).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).ring_stats)) as *mut IpaHwRingStats_t)).RingUtilCount)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_mmio)).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).ring_stats)) as *mut IpaHwRingStats_t)).RingUtilCount)) as *const u32));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(stats)).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).gsi_stats)) as *mut IpaHwBamStats_t)).bamFifoFull)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_mmio)).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).gsi_stats)) as *mut IpaHwBamStats_t)).bamFifoFull)) as *const u32));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(stats)).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).gsi_stats)) as *mut IpaHwBamStats_t)).bamFifoEmpty)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_mmio)).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).gsi_stats)) as *mut IpaHwBamStats_t)).bamFifoEmpty)) as *const u32));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(stats)).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).gsi_stats)) as *mut IpaHwBamStats_t)).bamFifoUsageHigh)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_mmio)).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).gsi_stats)) as *mut IpaHwBamStats_t)).bamFifoUsageHigh)) as *const u32));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(stats)).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).gsi_stats)) as *mut IpaHwBamStats_t)).bamFifoUsageLow)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_mmio)).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).gsi_stats)) as *mut IpaHwBamStats_t)).bamFifoUsageLow)) as *const u32));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(stats)).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).gsi_stats)) as *mut IpaHwBamStats_t)).bamUtilCount)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (*(((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_mmio)).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).gsi_stats)) as *mut IpaHwBamStats_t)).bamUtilCount)) as *const u32));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(stats)).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).num_db)) as *mut u32, core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_mmio)).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).num_db)) as *const u32));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(stats)).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).num_qmb_int_handled)) as *mut u32, core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_mmio)).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).num_qmb_int_handled)) as *const u32));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(stats)).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).ipa_pipe_number)) as *mut u32, core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(((*(ipa3_ctx)).uc_ntn_ctx).ntn_uc_stats_mmio)).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).ipa_pipe_number)) as *const u32));
        }
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_ntn.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_ntn.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_ntn.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (121 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_get_ntn_stats\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    return (0 as i32);
}

// source line 127
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_ntn_uc_reg_rdyCB(mut ipa_ready_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, mut user_data: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = 0 as i32;
    if (!(!(ipa3_ctx).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d IPA ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa3_ntn_uc_reg_rdyCB\0".as_ptr()) as *const u8), (132 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPA ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa3_ntn_uc_reg_rdyCB\0".as_ptr()) as *const u8), (132 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPA ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa3_ntn_uc_reg_rdyCB\0".as_ptr()) as *const u8), (132 as i32));
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    ret = ipa3_uc_state_check();
    if (ret) != 0 {
        ((*(ipa3_ctx)).uc_ntn_ctx).uc_ready_cb = ipa_ready_cb;
        ((*(ipa3_ctx)).uc_ntn_ctx).r#priv = user_data;
        return (0 as i32);
    }
    return ((17 as i32)).wrapping_neg();
}

// source line 147
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_ntn_uc_dereg_rdyCB() {
    ((*(ipa3_ctx)).uc_ntn_ctx).uc_ready_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
    ((*(ipa3_ctx)).uc_ntn_ctx).r#priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 154
unsafe extern "C" fn ipa3_uc_ntn_loaded_handler() {
    if (!(!(ipa3_ctx).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d IPA ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_ntn_loaded_handler\0".as_ptr()) as *const u8), (157 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPA ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_ntn_loaded_handler\0".as_ptr()) as *const u8), (157 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPA ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_ntn_loaded_handler\0".as_ptr()) as *const u8), (157 as i32));
                    }
                }
            }
        }
        return;
    }
    if (((*(ipa3_ctx)).uc_ntn_ctx).uc_ready_cb).is_some() {
        ((((*(ipa3_ctx)).uc_ntn_ctx).uc_ready_cb).unwrap_unchecked())(((*(ipa3_ctx)).uc_ntn_ctx).r#priv);
        ((*(ipa3_ctx)).uc_ntn_ctx).uc_ready_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
        ((*(ipa3_ctx)).uc_ntn_ctx).r#priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
}

// source line 171
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_ntn_init() -> i32 {
    let mut uc_ntn_cbs: ipa3_uc_hdlrs = { let mut __init: ipa3_uc_hdlrs = core::mem::zeroed();
__init.ipa_uc_loaded_hdlr = (Option::<unsafe extern "C" fn()>::None);
__init };
    (uc_ntn_cbs).ipa_uc_event_log_info_hdlr = Some(ipa3_uc_ntn_event_log_info_handler);
    (uc_ntn_cbs).ipa_uc_loaded_hdlr = Some(ipa3_uc_ntn_loaded_handler);
    ipa3_uc_register_handlers((((5 as i32)) as u32), (((&raw mut (uc_ntn_cbs))) as *mut ipa3_uc_hdlrs));
    ((*(ipa3_ctx)).uc_ntn_ctx).uc_ready_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
    ((*(ipa3_ctx)).uc_ntn_ctx).r#priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    ((*(ipa3_ctx)).uc_ntn_ctx).ntn_reg_base_ptr_pa_rd = (0 as u64);
    ((*(ipa3_ctx)).uc_ntn_ctx).smmu_mapped = (0 as u32);
    return (0 as i32);
}

// source line 191
unsafe extern "C" fn ipa3_uc_send_ntn_setup_pipe_cmd(mut ntn_info: *mut ipa_ntn_setup_info, mut dir: u8) -> i32 {
    let mut ipa_ep_idx: i32 = 0 as i32;
    let mut result: i32 = (0 as i32);
    let mut cmd: ipa_mem_buffer = core::mem::zeroed::<ipa_mem_buffer>();
    let mut Ntn_params: *mut uc_channel_setup_cmd_hw_ntn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut uc_channel_setup_cmd_hw_ntn);
    let mut cmd_data: *mut IpaHwOffloadSetUpCmdData_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut IpaHwOffloadSetUpCmdData_t);
    let mut cmd_data_v4_0: *mut IpaHwOffloadSetUpCmdData_t_v4_0 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut IpaHwOffloadSetUpCmdData_t_v4_0);
    if ((ntn_info) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ntn_setup_info))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d invalid input\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_ntn_setup_pipe_cmd\0".as_ptr()) as *const u8), (202 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid input\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_ntn_setup_pipe_cmd\0".as_ptr()) as *const u8), (202 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid input\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_ntn_setup_pipe_cmd\0".as_ptr()) as *const u8), (202 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ipa_ep_idx = ipa_get_ep_mapping((*(ntn_info)).client);
    if ((ipa_ep_idx) == (((1 as i32)).wrapping_neg())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d fail to get ep idx.\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_ntn_setup_pipe_cmd\0".as_ptr()) as *const u8), (208 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to get ep idx.\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_ntn_setup_pipe_cmd\0".as_ptr()) as *const u8), (208 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to get ep idx.\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_ntn_setup_pipe_cmd\0".as_ptr()) as *const u8), (208 as i32));
                    }
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client=%d ep=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_ntn_setup_pipe_cmd\0".as_ptr()) as *const u8), (212 as i32), (*(ntn_info)).client, ipa_ep_idx);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client=%d ep=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_ntn_setup_pipe_cmd\0".as_ptr()) as *const u8), (212 as i32), (*(ntn_info)).client, ipa_ep_idx);
                }
            }
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ring_base_pa = 0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_ntn_setup_pipe_cmd\0".as_ptr()) as *const u8), (215 as i32), (((&raw mut (*(ntn_info)).ring_base_pa)) as *mut u64));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ring_base_pa = 0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_ntn_setup_pipe_cmd\0".as_ptr()) as *const u8), (215 as i32), (((&raw mut (*(ntn_info)).ring_base_pa)) as *mut u64));
                }
            }
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ring_base_iova = 0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_ntn_setup_pipe_cmd\0".as_ptr()) as *const u8), (217 as i32), (((&raw mut (*(ntn_info)).ring_base_iova)) as *mut u64));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ring_base_iova = 0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_ntn_setup_pipe_cmd\0".as_ptr()) as *const u8), (217 as i32), (((&raw mut (*(ntn_info)).ring_base_iova)) as *mut u64));
                }
            }
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ntn_ring_size = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_ntn_setup_pipe_cmd\0".as_ptr()) as *const u8), (218 as i32), (*(ntn_info)).ntn_ring_size);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ntn_ring_size = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_ntn_setup_pipe_cmd\0".as_ptr()) as *const u8), (218 as i32), (*(ntn_info)).ntn_ring_size);
                }
            }
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d buff_pool_base_pa = 0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_ntn_setup_pipe_cmd\0".as_ptr()) as *const u8), (219 as i32), (((&raw mut (*(ntn_info)).buff_pool_base_pa)) as *mut u64));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d buff_pool_base_pa = 0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_ntn_setup_pipe_cmd\0".as_ptr()) as *const u8), (219 as i32), (((&raw mut (*(ntn_info)).buff_pool_base_pa)) as *mut u64));
                }
            }
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d buff_pool_base_iova = 0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_ntn_setup_pipe_cmd\0".as_ptr()) as *const u8), (220 as i32), (((&raw mut (*(ntn_info)).buff_pool_base_iova)) as *mut u64));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d buff_pool_base_iova = 0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_ntn_setup_pipe_cmd\0".as_ptr()) as *const u8), (220 as i32), (((&raw mut (*(ntn_info)).buff_pool_base_iova)) as *mut u64));
                }
            }
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d num_buffers = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_ntn_setup_pipe_cmd\0".as_ptr()) as *const u8), (221 as i32), (*(ntn_info)).num_buffers);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d num_buffers = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_ntn_setup_pipe_cmd\0".as_ptr()) as *const u8), (221 as i32), (*(ntn_info)).num_buffers);
                }
            }
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d data_buff_size = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_ntn_setup_pipe_cmd\0".as_ptr()) as *const u8), (222 as i32), (*(ntn_info)).data_buff_size);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d data_buff_size = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_ntn_setup_pipe_cmd\0".as_ptr()) as *const u8), (222 as i32), (*(ntn_info)).data_buff_size);
                }
            }
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d tail_ptr_base_pa = 0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_ntn_setup_pipe_cmd\0".as_ptr()) as *const u8), (223 as i32), (((&raw mut (*(ntn_info)).ntn_reg_base_ptr_pa)) as *mut u64));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d tail_ptr_base_pa = 0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_ntn_setup_pipe_cmd\0".as_ptr()) as *const u8), (223 as i32), (((&raw mut (*(ntn_info)).ntn_reg_base_ptr_pa)) as *mut u64));
                }
            }
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d db_mode = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_ntn_setup_pipe_cmd\0".as_ptr()) as *const u8), (224 as i32), (((*(ntn_info)).db_mode) as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d db_mode = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_ntn_setup_pipe_cmd\0".as_ptr()) as *const u8), (224 as i32), (((*(ntn_info)).db_mode) as i32));
                }
            }
        }
    }
    if (((*(ipa3_ctx)).ipa_hw_type) >= ((((14 as i32)) as u32))) {
        (cmd).size = (((28u64)) as u32);
    } else {
        (cmd).size = (((25u64)) as u32);
    }
    (cmd).base = dma_alloc_coherent((*(ipa3_ctx)).uc_pdev, (((cmd).size) as u64), (((&raw mut (cmd).phys_base)) as *mut u64), (3264 as u32));
    if (((cmd).base) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d fail to get DMA memory.\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_ntn_setup_pipe_cmd\0".as_ptr()) as *const u8), (232 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to get DMA memory.\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_ntn_setup_pipe_cmd\0".as_ptr()) as *const u8), (232 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to get DMA memory.\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_ntn_setup_pipe_cmd\0".as_ptr()) as *const u8), (232 as i32));
                    }
                }
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    if (((*(ipa3_ctx)).ipa_hw_type) >= ((((14 as i32)) as u32))) {
        cmd_data_v4_0 = (((cmd).base) as *mut IpaHwOffloadSetUpCmdData_t_v4_0);
        core::ptr::write_unaligned(((&raw mut (*(cmd_data_v4_0)).protocol)) as *mut u32, (((5 as i32)) as u32));
        Ntn_params = (((&raw mut (*(((&raw mut (*(cmd_data_v4_0)).SetupCh_params)) as *mut uc_channel_setup_cmd_hw)).ntn_params)) as *mut uc_channel_setup_cmd_hw_ntn);
    } else {
        cmd_data = (((cmd).base) as *mut IpaHwOffloadSetUpCmdData_t);
        core::ptr::write_unaligned(((&raw mut (*(cmd_data)).protocol)) as *mut u8, (((5 as i32)) as u8));
        Ntn_params = (((&raw mut (*(((&raw mut (*(cmd_data)).SetupCh_params)) as *mut uc_channel_setup_cmd_hw)).ntn_params)) as *mut uc_channel_setup_cmd_hw_ntn);
    }
    if (*(ntn_info)).smmu_enabled {
        core::ptr::write_unaligned(((&raw mut (*(Ntn_params)).ring_base_pa)) as *mut u32, (((*(ntn_info)).ring_base_iova) as u32));
        core::ptr::write_unaligned(((&raw mut (*(Ntn_params)).buff_pool_base_pa)) as *mut u32, (((*(ntn_info)).buff_pool_base_iova) as u32));
    } else {
        core::ptr::write_unaligned(((&raw mut (*(Ntn_params)).ring_base_pa)) as *mut u32, (((*(ntn_info)).ring_base_pa) as u32));
        core::ptr::write_unaligned(((&raw mut (*(Ntn_params)).buff_pool_base_pa)) as *mut u32, (((*(ntn_info)).buff_pool_base_pa) as u32));
    }
    core::ptr::write_unaligned(((&raw mut (*(Ntn_params)).ntn_ring_size)) as *mut u16, (((*(ntn_info)).ntn_ring_size) as u16));
    core::ptr::write_unaligned(((&raw mut (*(Ntn_params)).num_buffers)) as *mut u16, (((*(ntn_info)).num_buffers) as u16));
    core::ptr::write_unaligned(((&raw mut (*(Ntn_params)).ntn_reg_base_ptr_pa)) as *mut u32, (((*(ntn_info)).ntn_reg_base_ptr_pa) as u32));
    core::ptr::write_unaligned(((&raw mut (*(Ntn_params)).data_buff_size)) as *mut u16, (((*(ntn_info)).data_buff_size) as u16));
    core::ptr::write_unaligned(((&raw mut (*(Ntn_params)).db_mode)) as *mut u8, (*(ntn_info)).db_mode);
    core::ptr::write_unaligned(((&raw mut (*(Ntn_params)).ipa_pipe_number)) as *mut u8, ((ipa_ep_idx) as u8));
    core::ptr::write_unaligned(((&raw mut (*(Ntn_params)).dir)) as *mut u8, dir);
    result = ipa3_uc_send_cmd((((cmd).phys_base) as u32), (((193 as i32)) as u32), (((192 as i32)) as u32), ((0 as i32)) != 0, (((3000 as i32)) as u64));
    if (result) != 0 {
        result = ((14 as i32)).wrapping_neg();
    }
    dma_free_coherent((*(ipa3_ctx)).uc_pdev, (((cmd).size) as u64), (cmd).base, (cmd).phys_base);
    return result;
}

// source line 275
unsafe extern "C" fn ipa3_smmu_map_uc_ntn_pipes(mut params: *mut ipa_ntn_setup_info, mut map: bool) -> i32 {
    let mut smmu_domain: *mut iommu_domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
    let mut result: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut iova: u64 = 0 as u64;
    let mut pa: u64 = 0 as u64;
    let mut iova_p: u64 = 0 as u64;
    let mut pa_p: u64 = 0 as u64;
    let mut size_p: u32 = 0 as u32;
    let mut map_unmap_once: bool = false;
    let mut __x: u64 = 0 as u64;
    let mut __x__1: u64 = 0 as u64;
    let mut __x__2: u64 = 0 as u64;
    let mut __x__3: u64 = 0 as u64;
    let mut __y: u64 = 0 as u64;
    let mut __x__4: u64 = 0 as u64;
    '__lbl_fail: {
        '__lbl_fail_map_ring: {
            '__lbl_fail_map_buffer_smmu_disabled: {
                '__lbl_fail_map_buffer_smmu_enabled: {
                    '__lbl_fail_map_data_buff_smmu_disabled: {
                        '__lbl_fail_map_data_buff_smmu_enabled: {
                            result = (0 as i32);
                            if (((((*(params)).data_buff_size) as u64)) > ((4096 as u64))) {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d invalid data buff size\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (289 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid data buff size\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (289 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid data buff size\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (289 as i32));
                                            }
                                        }
                                    }
                                }
                                return ((22 as i32)).wrapping_neg();
                            }
                            map_unmap_once = (((((((map) as i32)) != 0) && (((((*(ipa3_ctx)).uc_ntn_ctx).smmu_mapped) == ((0 as u32)))))) || ((((!(map))) && (((((*(ipa3_ctx)).uc_ntn_ctx).smmu_mapped) == ((((1 as i32)) as u32)))))));
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d  %s uC regs, smmu_mapped %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (298 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), ((*(ipa3_ctx)).uc_ntn_ctx).smmu_mapped);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d  %s uC regs, smmu_mapped %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (298 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), ((*(ipa3_ctx)).uc_ntn_ctx).smmu_mapped);
                                        }
                                    }
                                }
                            }
                            if map_unmap_once {
                                result = ipa3_smmu_map_peer_reg({ let mut __x: u64 = (*(params)).ntn_reg_base_ptr_pa;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }, map, (((3 as i32)) as u32));
                                if (result) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d failed to %s uC regs %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (306 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to %s uC regs %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (306 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to %s uC regs %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (306 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                                                }
                                            }
                                        }
                                    }
                                    break '__lbl_fail;
                                }
                                ((*(ipa3_ctx)).uc_ntn_ctx).ntn_reg_base_ptr_pa_rd = { let mut __x__1: u64 = (*(params)).ntn_reg_base_ptr_pa;
((__x__1).wrapping_sub({ let __a: u64 = __x__1; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) };
                                {
                                    (0 as i32);
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d  %s ntn_reg_base_ptr_pa regs 0X%0llx smmu_mapped %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (317 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), ((*(ipa3_ctx)).uc_ntn_ctx).ntn_reg_base_ptr_pa_rd, ((*(ipa3_ctx)).uc_ntn_ctx).smmu_mapped);
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d  %s ntn_reg_base_ptr_pa regs 0X%0llx smmu_mapped %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (317 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), ((*(ipa3_ctx)).uc_ntn_ctx).ntn_reg_base_ptr_pa_rd, ((*(ipa3_ctx)).uc_ntn_ctx).smmu_mapped);
                                            }
                                        }
                                    }
                                }
                            }
                            if map {
                                { let __lp = ((&raw mut ((*(ipa3_ctx)).uc_ntn_ctx).smmu_mapped)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                                {
                                    (0 as i32);
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d uc_ntn_ctx.smmu_mapped %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (323 as i32), ((*(ipa3_ctx)).uc_ntn_ctx).smmu_mapped);
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d uc_ntn_ctx.smmu_mapped %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (323 as i32), ((*(ipa3_ctx)).uc_ntn_ctx).smmu_mapped);
                                            }
                                        }
                                    }
                                }
                            } else {
                                if ((((*(ipa3_ctx)).uc_ntn_ctx).smmu_mapped) == ((0 as u32))) {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d Invalid smmu_mapped %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (327 as i32), ((*(ipa3_ctx)).uc_ntn_ctx).smmu_mapped) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid smmu_mapped %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (327 as i32), ((*(ipa3_ctx)).uc_ntn_ctx).smmu_mapped);
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid smmu_mapped %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (327 as i32), ((*(ipa3_ctx)).uc_ntn_ctx).smmu_mapped);
                                                }
                                            }
                                        }
                                    }
                                    break '__lbl_fail;
                                } else {
                                    { let __lp = ((&raw mut ((*(ipa3_ctx)).uc_ntn_ctx).smmu_mapped)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                                    {
                                        (0 as i32);
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d uc_ntn_ctx.smmu_mapped %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (332 as i32), ((*(ipa3_ctx)).uc_ntn_ctx).smmu_mapped);
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d uc_ntn_ctx.smmu_mapped %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (332 as i32), ((*(ipa3_ctx)).uc_ntn_ctx).smmu_mapped);
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            if (*(params)).smmu_enabled {
                                {
                                    (0 as i32);
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d smmu is enabled on EMAC\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (337 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d smmu is enabled on EMAC\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (337 as i32));
                                            }
                                        }
                                    }
                                }
                                result = ipa3_smmu_map_peer_buff((*(params)).ring_base_iova, (*(params)).ntn_ring_size, map, (*(params)).ring_base_sgt, (((3 as i32)) as u32));
                                if (result) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d failed to %s ntn ring %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (343 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to %s ntn ring %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (343 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to %s ntn ring %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (343 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                                                }
                                            }
                                        }
                                    }
                                    break '__lbl_fail_map_ring;
                                }
                                result = ipa3_smmu_map_peer_buff((*(params)).buff_pool_base_iova, (((*(params)).num_buffers).wrapping_mul((((4 as i32)) as u32))), map, (*(params)).buff_pool_base_sgt, (((3 as i32)) as u32));
                                if (result) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d failed to %s pool buffs %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (352 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to %s pool buffs %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (352 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to %s pool buffs %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (352 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                                                }
                                            }
                                        }
                                    }
                                    break '__lbl_fail_map_buffer_smmu_enabled;
                                }
                            } else {
                                {
                                    (0 as i32);
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d smmu is disabled on EMAC\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (356 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d smmu is disabled on EMAC\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (356 as i32));
                                            }
                                        }
                                    }
                                }
                                result = ipa3_smmu_map_peer_buff((*(params)).ring_base_pa, (*(params)).ntn_ring_size, map, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table), (((3 as i32)) as u32));
                                if (result) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d failed to %s ntn ring %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (361 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to %s ntn ring %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (361 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to %s ntn ring %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (361 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                                                }
                                            }
                                        }
                                    }
                                    break '__lbl_fail_map_ring;
                                }
                                result = ipa3_smmu_map_peer_buff((*(params)).buff_pool_base_pa, (((*(params)).num_buffers).wrapping_mul((((4 as i32)) as u32))), map, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table), (((3 as i32)) as u32));
                                if (result) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d failed to %s pool buffs %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (368 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to %s pool buffs %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (368 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to %s pool buffs %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (368 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                                                }
                                            }
                                        }
                                    }
                                    break '__lbl_fail_map_buffer_smmu_disabled;
                                }
                            }
                            if (*((((&raw mut (*(ipa3_ctx)).s1_bypass_arr)) as *mut bool)).wrapping_offset(((0 as i32)) as isize)) {
                                {
                                    (0 as i32);
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d AP SMMU is set to s1 bypass\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (374 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d AP SMMU is set to s1 bypass\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (374 as i32));
                                            }
                                        }
                                    }
                                }
                                return (0 as i32);
                            }
                            smmu_domain = ipa3_get_smmu_domain();
                            if (!(!(smmu_domain).is_null())) {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d invalid smmu domain\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (380 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid smmu domain\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (380 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid smmu domain\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (380 as i32));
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
                                    if !(((((i) as u32)) < ((*(params)).num_buffers))) { break '__kf_loop_1; }
                                    iova = ((*((*(params)).data_buff_list).wrapping_offset((i) as isize))).iova;
                                    pa = ((*((*(params)).data_buff_list).wrapping_offset((i) as isize))).pa;
                                    {
                                        iova_p = { let mut __x__2: u64 = iova;
((__x__2).wrapping_sub({ let __a: u64 = __x__2; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) };
                                        pa_p = { let mut __x__3: u64 = pa;
((__x__3).wrapping_sub({ let __a: u64 = __x__3; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) };
                                        size_p = (({ let mut __y: u64 = (4096 as u64);
(({ let __a: u64 = (((((((((*(params)).data_buff_size) as u64)).wrapping_add(pa))).wrapping_sub(pa_p))).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) as u32);
                                    }
                                    {
                                        (0 as i32);
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %s 0x%llx to 0x%pa size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (390 as i32), (if (((map) as i32)) != 0 { ((b"mapping\0".as_ptr()) as *mut u8) } else { ((b"unmapping\0".as_ptr()) as *mut u8) }), iova_p, (((&raw mut (pa_p))) as *mut u64), size_p);
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %s 0x%llx to 0x%pa size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (390 as i32), (if (((map) as i32)) != 0 { ((b"mapping\0".as_ptr()) as *mut u8) } else { ((b"unmapping\0".as_ptr()) as *mut u8) }), iova_p, (((&raw mut (pa_p))) as *mut u64), size_p);
                                                }
                                            }
                                        }
                                    }
                                    if map {
                                        result = ipa3_iommu_map(smmu_domain, iova_p, pa_p, ((size_p) as u64), (3 as i32));
                                        if (result) != 0 {
                                            { {
}
_printk(((b"\x013ipa %s:%d Fail to map 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (395 as i32), iova) };
                                            if !(ipa3_ctx).is_null() {
                                                {
                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Fail to map 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (395 as i32), iova);
                                                    }
                                                }
                                                {
                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Fail to map 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (395 as i32), iova);
                                                    }
                                                }
                                            }
                                        }
                                    } else {
                                        result = ((iommu_unmap(smmu_domain, iova_p, ((size_p) as u64))) as i32);
                                        if ((((result) as u32)) != ((*(params)).data_buff_size)) {
                                            { {
}
_printk(((b"\x013ipa %s:%d Fail to unmap 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (399 as i32), iova) };
                                            if !(ipa3_ctx).is_null() {
                                                {
                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Fail to unmap 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (399 as i32), iova);
                                                    }
                                                }
                                                {
                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Fail to unmap 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_uc_ntn_pipes\0".as_ptr()) as *const u8), (399 as i32), iova);
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    if (result) != 0 {
                                        if (*(params)).smmu_enabled {
                                            break '__lbl_fail_map_data_buff_smmu_enabled;
                                        } else {
                                            break '__lbl_fail_map_data_buff_smmu_disabled;
                                        }
                                    }
                                }
                            }
                            return (0 as i32);
                        } // label: fail_map_data_buff_smmu_enabled
                        ipa3_smmu_map_peer_buff((*(params)).buff_pool_base_iova, (((*(params)).num_buffers).wrapping_mul((((4 as i32)) as u32))), (!(map)), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table), (((3 as i32)) as u32));
                        break '__lbl_fail_map_buffer_smmu_enabled;
                    } // label: fail_map_data_buff_smmu_disabled
                    ipa3_smmu_map_peer_buff((*(params)).buff_pool_base_pa, (((*(params)).num_buffers).wrapping_mul((((4 as i32)) as u32))), (!(map)), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table), (((3 as i32)) as u32));
                    break '__lbl_fail_map_buffer_smmu_disabled;
                } // label: fail_map_buffer_smmu_enabled
                ipa3_smmu_map_peer_buff((*(params)).ring_base_iova, (*(params)).ntn_ring_size, (!(map)), (*(params)).ring_base_sgt, (((3 as i32)) as u32));
                break '__lbl_fail_map_ring;
            } // label: fail_map_buffer_smmu_disabled
            ipa3_smmu_map_peer_buff((*(params)).ring_base_pa, (*(params)).ntn_ring_size, (!(map)), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table), (((3 as i32)) as u32));
        } // label: fail_map_ring
        ipa3_smmu_map_peer_reg({ let mut __x__4: u64 = (*(params)).ntn_reg_base_ptr_pa;
((__x__4).wrapping_sub({ let __a: u64 = __x__4; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }, (!(map)), (((3 as i32)) as u32));
    } // label: fail
    return result;
    0 as i32
}

// source line 436
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_setup_uc_ntn_pipes(mut r#in: *mut ipa_ntn_conn_in_params, mut notify: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u64)>, mut r#priv: *mut core::ffi::c_void, mut hdr_len: u8, mut outp: *mut ipa_ntn_conn_out_params) -> i32 {
    let mut ep_ul: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut ep_dl: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut ipa_ep_idx_ul: i32 = 0 as i32;
    let mut ipa_ep_idx_dl: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    let mut is_vlan_mode: bool = false;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__2: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_fail: {
        '__lbl_fail_smmu_unmap_ul: {
            '__lbl_fail_disable_dp_ul: {
                '__lbl_fail_smmu_unmap_dl: {
                    '__lbl_fail_disable_dp_dl: {
                        result = (0 as i32);
                        if ((r#in) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ntn_conn_in_params))) {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d invalid input\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (448 as i32)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid input\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (448 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid input\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (448 as i32));
                                        }
                                    }
                                }
                            }
                            return ((22 as i32)).wrapping_neg();
                        }
                        ipa_ep_idx_ul = ipa_get_ep_mapping(((*(r#in)).ul).client);
                        if ((((ipa_ep_idx_ul) == (((1 as i32)).wrapping_neg()))) || (((((ipa_ep_idx_ul) as u32)) >= (ipa3_get_max_num_pipes())))) {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d fail to alloc UL EP ipa_ep_idx_ul=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (456 as i32), ipa_ep_idx_ul) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to alloc UL EP ipa_ep_idx_ul=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (456 as i32), ipa_ep_idx_ul);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to alloc UL EP ipa_ep_idx_ul=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (456 as i32), ipa_ep_idx_ul);
                                        }
                                    }
                                }
                            }
                            return ((14 as i32)).wrapping_neg();
                        }
                        ipa_ep_idx_dl = ipa_get_ep_mapping(((*(r#in)).dl).client);
                        if ((((ipa_ep_idx_dl) == (((1 as i32)).wrapping_neg()))) || (((((ipa_ep_idx_dl) as u32)) >= (ipa3_get_max_num_pipes())))) {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d fail to alloc DL EP ipa_ep_idx_dl=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (464 as i32), ipa_ep_idx_dl) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to alloc DL EP ipa_ep_idx_dl=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (464 as i32), ipa_ep_idx_dl);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to alloc DL EP ipa_ep_idx_dl=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (464 as i32), ipa_ep_idx_dl);
                                        }
                                    }
                                }
                            }
                            return ((14 as i32)).wrapping_neg();
                        }
                        ep_ul = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx_ul) as isize))) as *mut ipa3_ep_context);
                        ep_dl = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx_dl) as isize))) as *mut ipa3_ep_context);
                        if ((((*(ep_ul)).valid) != 0) || (((*(ep_dl)).valid) != 0)) {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d EP already allocated ul:%d dl:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (473 as i32), (*(ep_ul)).valid, (*(ep_dl)).valid) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d EP already allocated ul:%d dl:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (473 as i32), (*(ep_ul)).valid, (*(ep_dl)).valid);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d EP already allocated ul:%d dl:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (473 as i32), (*(ep_ul)).valid, (*(ep_dl)).valid);
                                        }
                                    }
                                }
                            }
                            return ((14 as i32)).wrapping_neg();
                        }
                        memset(((ep_ul) as *mut core::ffi::c_void), (0 as i32), (472 as u64));
                        memset(((ep_dl) as *mut core::ffi::c_void), (0 as i32), (472 as u64));
                        {
                            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_ntn.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_ntn.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_ntn.c\0".as_ptr()) as *mut u8) });
                            (log_info).line = (480 as i32);
                            (log_info).r#type = (((1 as i32)) as u32);
                            (log_info).id_string = ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8);
                            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                        }
                        (*(ep_ul)).valid = (1 as i32);
                        (*(ep_ul)).client = ((*(r#in)).ul).client;
                        (*(ep_ul)).client_notify = notify;
                        (*(ep_ul)).r#priv = r#priv;
                        memset((((((&raw mut (*(ep_ul)).cfg)) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (0 as i32), (192u64));
                        (((*(ep_ul)).cfg).nat).nat_en = (((1 as i32)) as u32);
                        (((*(ep_ul)).cfg).hdr).hdr_len = ((hdr_len) as u32);
                        (((*(ep_ul)).cfg).mode).mode = (0 as u32);
                        result = ipa_is_vlan_mode((0 as u32), (((&raw mut (is_vlan_mode))) as *mut bool));
                        if is_vlan_mode {
                            (((*(ep_ul)).cfg).hdr).hdr_ofst_metadata_valid = (((1 as i32)) as u32);
                            (((*(ep_ul)).cfg).hdr).hdr_ofst_metadata = (((14 as i32)) as u32);
                            (((*(ep_ul)).cfg).hdr).hdr_metadata_reg_valid = (0 as u32);
                        }
                        if (ipa3_cfg_ep(((ipa_ep_idx_ul) as u32), (((((&raw mut (*(ep_ul)).cfg)) as *mut ipa_ep_cfg)) as *const ipa_ep_cfg))) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d fail to setup ul pipe cfg\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (501 as i32)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to setup ul pipe cfg\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (501 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to setup ul pipe cfg\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (501 as i32));
                                        }
                                    }
                                }
                            }
                            result = ((14 as i32)).wrapping_neg();
                            break '__lbl_fail;
                        }
                        result = ipa3_smmu_map_uc_ntn_pipes((((&raw mut (*(r#in)).ul)) as *mut ipa_ntn_setup_info), ((1 as i32)) != 0);
                        if (result) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d failed to map SMMU for UL %d\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (508 as i32), result) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to map SMMU for UL %d\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (508 as i32), result);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to map SMMU for UL %d\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (508 as i32), result);
                                        }
                                    }
                                }
                            }
                            break '__lbl_fail;
                        }
                        result = ipa3_enable_data_path(((ipa_ep_idx_ul) as u32));
                        if (result) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d Enable data path failed res=%d pipe=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (515 as i32), result, ipa_ep_idx_ul) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Enable data path failed res=%d pipe=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (515 as i32), result, ipa_ep_idx_ul);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Enable data path failed res=%d pipe=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (515 as i32), result, ipa_ep_idx_ul);
                                        }
                                    }
                                }
                            }
                            result = ((14 as i32)).wrapping_neg();
                            break '__lbl_fail_smmu_unmap_ul;
                        }
                        if (ipa3_uc_send_ntn_setup_pipe_cmd((((&raw mut (*(r#in)).ul)) as *mut ipa_ntn_setup_info), (((2 as i32)) as u8))) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d fail to send cmd to uc for ul pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (521 as i32)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to send cmd to uc for ul pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (521 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to send cmd to uc for ul pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (521 as i32));
                                        }
                                    }
                                }
                            }
                            result = ((14 as i32)).wrapping_neg();
                            break '__lbl_fail_disable_dp_ul;
                        }
                        ipa3_install_dflt_flt_rules(((ipa_ep_idx_ul) as u32));
                        (*(outp)).ul_uc_db_iomem = ((((*(ipa3_ctx)).mmio) as *mut u8).wrapping_offset((ipahal_get_reg_mn_ofst((((66 as i32)) as u32), (((1 as i32)) as u32), (((3 as i32)) as u32))) as isize) as *mut core::ffi::c_void);
                        { let __lp = ((&raw mut (*(ep_ul)).uc_offload_state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client %d (ep: %d) connected\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (532 as i32), ((*(r#in)).ul).client, ipa_ep_idx_ul);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client %d (ep: %d) connected\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (532 as i32), ((*(r#in)).ul).client, ipa_ep_idx_ul);
                                    }
                                }
                            }
                        }
                        (*(ep_dl)).valid = (1 as i32);
                        (*(ep_dl)).client = ((*(r#in)).dl).client;
                        memset((((((&raw mut (*(ep_dl)).cfg)) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (0 as i32), (192u64));
                        (((*(ep_dl)).cfg).nat).nat_en = (0 as u32);
                        (((*(ep_dl)).cfg).hdr).hdr_len = ((hdr_len) as u32);
                        (((*(ep_dl)).cfg).mode).mode = (0 as u32);
                        if (ipa3_cfg_ep(((ipa_ep_idx_dl) as u32), (((((&raw mut (*(ep_dl)).cfg)) as *mut ipa_ep_cfg)) as *const ipa_ep_cfg))) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d fail to setup dl pipe cfg\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (543 as i32)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to setup dl pipe cfg\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (543 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to setup dl pipe cfg\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (543 as i32));
                                        }
                                    }
                                }
                            }
                            result = ((14 as i32)).wrapping_neg();
                            break '__lbl_fail_disable_dp_ul;
                        }
                        result = ipa3_smmu_map_uc_ntn_pipes((((&raw mut (*(r#in)).dl)) as *mut ipa_ntn_setup_info), ((1 as i32)) != 0);
                        if (result) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d failed to map SMMU for DL %d\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (550 as i32), result) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to map SMMU for DL %d\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (550 as i32), result);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to map SMMU for DL %d\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (550 as i32), result);
                                        }
                                    }
                                }
                            }
                            break '__lbl_fail_disable_dp_ul;
                        }
                        result = ipa3_enable_data_path(((ipa_ep_idx_dl) as u32));
                        if (result) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d Enable data path failed res=%d pipe=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (557 as i32), result, ipa_ep_idx_dl) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Enable data path failed res=%d pipe=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (557 as i32), result, ipa_ep_idx_dl);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Enable data path failed res=%d pipe=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (557 as i32), result, ipa_ep_idx_dl);
                                        }
                                    }
                                }
                            }
                            result = ((14 as i32)).wrapping_neg();
                            break '__lbl_fail_smmu_unmap_dl;
                        }
                        if (ipa3_uc_send_ntn_setup_pipe_cmd((((&raw mut (*(r#in)).dl)) as *mut ipa_ntn_setup_info), (((1 as i32)) as u8))) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d fail to send cmd to uc for dl pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (563 as i32)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to send cmd to uc for dl pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (563 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to send cmd to uc for dl pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (563 as i32));
                                        }
                                    }
                                }
                            }
                            result = ((14 as i32)).wrapping_neg();
                            break '__lbl_fail_disable_dp_dl;
                        }
                        (*(outp)).dl_uc_db_iomem = ((((*(ipa3_ctx)).mmio) as *mut u8).wrapping_offset((ipahal_get_reg_mn_ofst((((66 as i32)) as u32), (((1 as i32)) as u32), (((4 as i32)) as u32))) as isize) as *mut core::ffi::c_void);
                        { let __lp = ((&raw mut (*(ep_dl)).uc_offload_state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
                        {
                            (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_ntn.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_ntn.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_ntn.c\0".as_ptr()) as *mut u8) });
                            (log_info__1).line = (573 as i32);
                            (log_info__1).r#type = (((1 as i32)) as u32);
                            (log_info__1).id_string = ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8);
                            ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
                        }
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client %d (ep: %d) connected\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (575 as i32), ((*(r#in)).dl).client, ipa_ep_idx_dl);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client %d (ep: %d) connected\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8), (575 as i32), ((*(r#in)).dl).client, ipa_ep_idx_dl);
                                    }
                                }
                            }
                        }
                        return (0 as i32);
                    } // label: fail_disable_dp_dl
                    ipa3_disable_data_path(((ipa_ep_idx_dl) as u32));
                } // label: fail_smmu_unmap_dl
                ipa3_smmu_map_uc_ntn_pipes((((&raw mut (*(r#in)).dl)) as *mut ipa_ntn_setup_info), ((0 as i32)) != 0);
            } // label: fail_disable_dp_ul
            ipa3_disable_data_path(((ipa_ep_idx_ul) as u32));
        } // label: fail_smmu_unmap_ul
        ipa3_smmu_map_uc_ntn_pipes((((&raw mut (*(r#in)).ul)) as *mut ipa_ntn_setup_info), ((0 as i32)) != 0);
    } // label: fail
    {
        (log_info__2).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_ntn.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_ntn.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_ntn.c\0".as_ptr()) as *mut u8) });
        (log_info__2).line = (588 as i32);
        (log_info__2).r#type = (((1 as i32)) as u32);
        (log_info__2).id_string = ((b"ipa3_setup_uc_ntn_pipes\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info__2))) as *mut ipa_active_client_logging_info));
    }
    return result;
    0 as i32
}

// source line 597
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_tear_down_uc_offload_pipes(mut ipa_ep_idx_ul: i32, mut ipa_ep_idx_dl: i32, mut params: *mut ipa_ntn_conn_in_params) -> i32 {
    let mut cmd: ipa_mem_buffer = core::mem::zeroed::<ipa_mem_buffer>();
    let mut ep_ul: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut ep_dl: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut cmd_data: *mut IpaHwOffloadCommonChCmdData_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut IpaHwOffloadCommonChCmdData_t);
    let mut cmd_data_v4_0: *mut IpaHwOffloadCommonChCmdData_t_v4_0 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut IpaHwOffloadCommonChCmdData_t_v4_0);
    let mut tear: *mut uc_channel_teardown_cmd_hw_ntn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut uc_channel_teardown_cmd_hw_ntn);
    let mut result: i32 = 0 as i32;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_fail: {
        result = (0 as i32);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ep_ul = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_tear_down_uc_offload_pipes\0".as_ptr()) as *const u8), (607 as i32), ipa_ep_idx_ul);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ep_ul = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_tear_down_uc_offload_pipes\0".as_ptr()) as *const u8), (607 as i32), ipa_ep_idx_ul);
                    }
                }
            }
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ep_dl = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_tear_down_uc_offload_pipes\0".as_ptr()) as *const u8), (608 as i32), ipa_ep_idx_dl);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ep_dl = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_tear_down_uc_offload_pipes\0".as_ptr()) as *const u8), (608 as i32), ipa_ep_idx_dl);
                    }
                }
            }
        }
        if ((((ipa_ep_idx_ul) == (((1 as i32)).wrapping_neg()))) || (((ipa_ep_idx_ul) >= ((31 as i32))))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d ipa_ep_idx_ul %d invalid\n\0".as_ptr()) as *const u8), ((b"ipa3_tear_down_uc_offload_pipes\0".as_ptr()) as *const u8), (613 as i32), ipa_ep_idx_ul) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa_ep_idx_ul %d invalid\n\0".as_ptr()) as *const u8), ((b"ipa3_tear_down_uc_offload_pipes\0".as_ptr()) as *const u8), (613 as i32), ipa_ep_idx_ul);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa_ep_idx_ul %d invalid\n\0".as_ptr()) as *const u8), ((b"ipa3_tear_down_uc_offload_pipes\0".as_ptr()) as *const u8), (613 as i32), ipa_ep_idx_ul);
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        if ((((ipa_ep_idx_dl) == (((1 as i32)).wrapping_neg()))) || (((ipa_ep_idx_dl) >= ((31 as i32))))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d ep ipa_ep_idx_dl %d invalid\n\0".as_ptr()) as *const u8), ((b"ipa3_tear_down_uc_offload_pipes\0".as_ptr()) as *const u8), (620 as i32), ipa_ep_idx_dl) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ep ipa_ep_idx_dl %d invalid\n\0".as_ptr()) as *const u8), ((b"ipa3_tear_down_uc_offload_pipes\0".as_ptr()) as *const u8), (620 as i32), ipa_ep_idx_dl);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ep ipa_ep_idx_dl %d invalid\n\0".as_ptr()) as *const u8), ((b"ipa3_tear_down_uc_offload_pipes\0".as_ptr()) as *const u8), (620 as i32), ipa_ep_idx_dl);
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        ep_ul = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx_ul) as isize))) as *mut ipa3_ep_context);
        ep_dl = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx_dl) as isize))) as *mut ipa3_ep_context);
        if (((((((*(ep_ul)).uc_offload_state) as u64)) != ((1 as u64)))) || ((((((*(ep_dl)).uc_offload_state) as u64)) != ((1 as u64))))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d channel bad state: ul %d dl %d\n\0".as_ptr()) as *const u8), ((b"ipa3_tear_down_uc_offload_pipes\0".as_ptr()) as *const u8), (630 as i32), (*(ep_ul)).uc_offload_state, (*(ep_dl)).uc_offload_state) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d channel bad state: ul %d dl %d\n\0".as_ptr()) as *const u8), ((b"ipa3_tear_down_uc_offload_pipes\0".as_ptr()) as *const u8), (630 as i32), (*(ep_ul)).uc_offload_state, (*(ep_dl)).uc_offload_state);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d channel bad state: ul %d dl %d\n\0".as_ptr()) as *const u8), ((b"ipa3_tear_down_uc_offload_pipes\0".as_ptr()) as *const u8), (630 as i32), (*(ep_ul)).uc_offload_state, (*(ep_dl)).uc_offload_state);
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        atomic_set((((&raw mut (*(ep_ul)).disconnect_in_progress)) as *mut atomic_t), (1 as i32));
        atomic_set((((&raw mut (*(ep_dl)).disconnect_in_progress)) as *mut atomic_t), (1 as i32));
        if (((*(ipa3_ctx)).ipa_hw_type) >= ((((14 as i32)) as u32))) {
            (cmd).size = (((8u64)) as u32);
        } else {
            (cmd).size = (((5u64)) as u32);
        }
        (cmd).base = dma_alloc_coherent((*(ipa3_ctx)).uc_pdev, (((cmd).size) as u64), (((&raw mut (cmd).phys_base)) as *mut u64), (3264 as u32));
        if (((cmd).base) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to get DMA memory.\n\0".as_ptr()) as *const u8), ((b"ipa3_tear_down_uc_offload_pipes\0".as_ptr()) as *const u8), (644 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to get DMA memory.\n\0".as_ptr()) as *const u8), ((b"ipa3_tear_down_uc_offload_pipes\0".as_ptr()) as *const u8), (644 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to get DMA memory.\n\0".as_ptr()) as *const u8), ((b"ipa3_tear_down_uc_offload_pipes\0".as_ptr()) as *const u8), (644 as i32));
                        }
                    }
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_ntn.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_ntn.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_ntn.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (648 as i32);
            (log_info).r#type = (((1 as i32)) as u32);
            (log_info).id_string = ((b"ipa3_tear_down_uc_offload_pipes\0".as_ptr()) as *const u8);
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        if (((*(ipa3_ctx)).ipa_hw_type) >= ((((14 as i32)) as u32))) {
            cmd_data_v4_0 = (((cmd).base) as *mut IpaHwOffloadCommonChCmdData_t_v4_0);
            core::ptr::write_unaligned(((&raw mut (*(cmd_data_v4_0)).protocol)) as *mut u32, (((5 as i32)) as u32));
            tear = (((&raw mut (*(((&raw mut (*(cmd_data_v4_0)).CommonCh_params)) as *mut uc_channel_teardown_cmd_hw)).ntn_params)) as *mut uc_channel_teardown_cmd_hw_ntn);
        } else {
            cmd_data = (((cmd).base) as *mut IpaHwOffloadCommonChCmdData_t);
            core::ptr::write_unaligned(((&raw mut (*(cmd_data)).protocol)) as *mut u8, (((5 as i32)) as u8));
            tear = (((&raw mut (*(((&raw mut (*(cmd_data)).CommonCh_params)) as *mut uc_channel_teardown_cmd_hw)).ntn_params)) as *mut uc_channel_teardown_cmd_hw_ntn);
        }
        ipa3_disable_data_path(((ipa_ep_idx_dl) as u32));
        memset((((((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx_dl) as isize))) as *mut ipa3_ep_context)) as *mut core::ffi::c_void), (0 as i32), (480u64));
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d dl client (ep: %d) disconnected\n\0".as_ptr()) as *const u8), ((b"ipa3_tear_down_uc_offload_pipes\0".as_ptr()) as *const u8), (668 as i32), ipa_ep_idx_dl);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d dl client (ep: %d) disconnected\n\0".as_ptr()) as *const u8), ((b"ipa3_tear_down_uc_offload_pipes\0".as_ptr()) as *const u8), (668 as i32), ipa_ep_idx_dl);
                    }
                }
            }
        }
        IpaHwNtnCommonChCmdParams_t::__bf_set_ipa_pipe_number((((&raw mut (*(tear)).params)) as *mut IpaHwNtnCommonChCmdParams_t), ((ipa_ep_idx_dl) as u32));
        result = ipa3_uc_send_cmd((((cmd).phys_base) as u32), (((194 as i32)) as u32), (((192 as i32)) as u32), ((0 as i32)) != 0, (((3000 as i32)) as u64));
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to tear down dl pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_tear_down_uc_offload_pipes\0".as_ptr()) as *const u8), (675 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to tear down dl pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_tear_down_uc_offload_pipes\0".as_ptr()) as *const u8), (675 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to tear down dl pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_tear_down_uc_offload_pipes\0".as_ptr()) as *const u8), (675 as i32));
                        }
                    }
                }
            }
            result = ((14 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        result = ipa3_smmu_map_uc_ntn_pipes((((&raw mut (*(params)).dl)) as *mut ipa_ntn_setup_info), ((0 as i32)) != 0);
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d failed to unmap SMMU for DL %d\n\0".as_ptr()) as *const u8), ((b"ipa3_tear_down_uc_offload_pipes\0".as_ptr()) as *const u8), (683 as i32), result) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to unmap SMMU for DL %d\n\0".as_ptr()) as *const u8), ((b"ipa3_tear_down_uc_offload_pipes\0".as_ptr()) as *const u8), (683 as i32), result);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to unmap SMMU for DL %d\n\0".as_ptr()) as *const u8), ((b"ipa3_tear_down_uc_offload_pipes\0".as_ptr()) as *const u8), (683 as i32), result);
                        }
                    }
                }
            }
            break '__lbl_fail;
        }
        ipa3_disable_data_path(((ipa_ep_idx_ul) as u32));
        IpaHwNtnCommonChCmdParams_t::__bf_set_ipa_pipe_number((((&raw mut (*(tear)).params)) as *mut IpaHwNtnCommonChCmdParams_t), ((ipa_ep_idx_ul) as u32));
        result = ipa3_uc_send_cmd((((cmd).phys_base) as u32), (((194 as i32)) as u32), (((192 as i32)) as u32), ((0 as i32)) != 0, (((3000 as i32)) as u64));
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to tear down ul pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_tear_down_uc_offload_pipes\0".as_ptr()) as *const u8), (696 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to tear down ul pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_tear_down_uc_offload_pipes\0".as_ptr()) as *const u8), (696 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to tear down ul pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_tear_down_uc_offload_pipes\0".as_ptr()) as *const u8), (696 as i32));
                        }
                    }
                }
            }
            result = ((14 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        result = ipa3_smmu_map_uc_ntn_pipes((((&raw mut (*(params)).ul)) as *mut ipa_ntn_setup_info), ((0 as i32)) != 0);
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d failed to unmap SMMU for UL %d\n\0".as_ptr()) as *const u8), ((b"ipa3_tear_down_uc_offload_pipes\0".as_ptr()) as *const u8), (704 as i32), result) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to unmap SMMU for UL %d\n\0".as_ptr()) as *const u8), ((b"ipa3_tear_down_uc_offload_pipes\0".as_ptr()) as *const u8), (704 as i32), result);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to unmap SMMU for UL %d\n\0".as_ptr()) as *const u8), ((b"ipa3_tear_down_uc_offload_pipes\0".as_ptr()) as *const u8), (704 as i32), result);
                        }
                    }
                }
            }
            break '__lbl_fail;
        }
        ipa3_delete_dflt_flt_rules(((ipa_ep_idx_ul) as u32));
        memset((((((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx_ul) as isize))) as *mut ipa3_ep_context)) as *mut core::ffi::c_void), (0 as i32), (480u64));
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ul client (ep: %d) disconnected\n\0".as_ptr()) as *const u8), ((b"ipa3_tear_down_uc_offload_pipes\0".as_ptr()) as *const u8), (710 as i32), ipa_ep_idx_ul);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ul client (ep: %d) disconnected\n\0".as_ptr()) as *const u8), ((b"ipa3_tear_down_uc_offload_pipes\0".as_ptr()) as *const u8), (710 as i32), ipa_ep_idx_ul);
                    }
                }
            }
        }
    } // label: fail
    dma_free_coherent((*(ipa3_ctx)).uc_pdev, (((cmd).size) as u64), (cmd).base, (cmd).phys_base);
    {
        (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_ntn.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_ntn.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_ntn.c\0".as_ptr()) as *mut u8) });
        (log_info__1).line = (714 as i32);
        (log_info__1).r#type = (((1 as i32)) as u32);
        (log_info__1).id_string = ((b"ipa3_tear_down_uc_offload_pipes\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
    }
    return result;
    0 as i32
}

