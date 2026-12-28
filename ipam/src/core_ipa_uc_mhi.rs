// ===========================================================================
// LAYER 1: Module Core Logic — ipa_uc_mhi
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_uc_mhi.c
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
    #[unsafe(no_mangle)]
    pub static mut ipa3_uc_mhi_ctx: *mut ipa3_uc_mhi_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_uc_mhi_ctx);
}
pub use __globals::ipa3_uc_mhi_ctx;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_uc_mhi_print_stats: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_uc_mhi_print_stats ; .previous");

// source line 487
unsafe extern "C" fn ipa3_uc_mhi_response_hdlr(mut uc_sram_mmio: *mut IpaHwSharedMemCommonMapping_t, mut uc_status: *mut u32) -> i32 {
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d responseOp=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_response_hdlr\0".as_ptr()) as *const u8), (490 as i32), ((core::ptr::read_unaligned(((&raw mut (*(uc_sram_mmio)).responseOp)) as *const u8)) as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d responseOp=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_response_hdlr\0".as_ptr()) as *const u8), (490 as i32), ((core::ptr::read_unaligned(((&raw mut (*(uc_sram_mmio)).responseOp)) as *const u8)) as i32));
                }
            }
        }
    }
    if ((((((core::ptr::read_unaligned(((&raw mut (*(uc_sram_mmio)).responseOp)) as *const u8)) as i32)) == ((((*(ipa3_uc_mhi_ctx)).expected_responseOp) as i32)))) && (((core::ptr::read_unaligned(((&raw mut (*(uc_sram_mmio)).responseParams)) as *const u32)) == ((*(ipa3_uc_mhi_ctx)).expected_responseParams)))) {
        (*(uc_status)) = (0 as u32);
        return (0 as i32);
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 500
unsafe extern "C" fn ipa3_uc_mhi_event_hdlr(mut uc_sram_mmio: *mut IpaHwSharedMemCommonMapping_t) {
    if ((((core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).eventOp)) as *const u8)) as i32)) == ((32 as i32))) {
        let mut evt: IpaHwMhiChannelErrorEventData_t = core::mem::zeroed::<IpaHwMhiChannelErrorEventData_t>();
        {
            { {
}
_printk(((b"\x013ipa %s:%d Channel error\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_event_hdlr\0".as_ptr()) as *const u8), (507 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Channel error\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_event_hdlr\0".as_ptr()) as *const u8), (507 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Channel error\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_event_hdlr\0".as_ptr()) as *const u8), (507 as i32));
                    }
                }
            }
        }
        (evt).raw32b = core::ptr::read_unaligned(((&raw mut (*(uc_sram_mmio)).eventParams)) as *const u32);
        {
            { {
}
_printk(((b"\x013ipa %s:%d errorType=%d channelHandle=%d reserved=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_event_hdlr\0".as_ptr()) as *const u8), (511 as i32), ((IpaHwMhiChannelErrorEventParams_t::__bf_get_errorType((((&raw mut (evt).params)) as *const IpaHwMhiChannelErrorEventParams_t))) as i32), ((IpaHwMhiChannelErrorEventParams_t::__bf_get_channelHandle((((&raw mut (evt).params)) as *const IpaHwMhiChannelErrorEventParams_t))) as i32), ((IpaHwMhiChannelErrorEventParams_t::__bf_get_reserved((((&raw mut (evt).params)) as *const IpaHwMhiChannelErrorEventParams_t))) as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d errorType=%d channelHandle=%d reserved=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_event_hdlr\0".as_ptr()) as *const u8), (511 as i32), ((IpaHwMhiChannelErrorEventParams_t::__bf_get_errorType((((&raw mut (evt).params)) as *const IpaHwMhiChannelErrorEventParams_t))) as i32), ((IpaHwMhiChannelErrorEventParams_t::__bf_get_channelHandle((((&raw mut (evt).params)) as *const IpaHwMhiChannelErrorEventParams_t))) as i32), ((IpaHwMhiChannelErrorEventParams_t::__bf_get_reserved((((&raw mut (evt).params)) as *const IpaHwMhiChannelErrorEventParams_t))) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d errorType=%d channelHandle=%d reserved=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_event_hdlr\0".as_ptr()) as *const u8), (511 as i32), ((IpaHwMhiChannelErrorEventParams_t::__bf_get_errorType((((&raw mut (evt).params)) as *const IpaHwMhiChannelErrorEventParams_t))) as i32), ((IpaHwMhiChannelErrorEventParams_t::__bf_get_channelHandle((((&raw mut (evt).params)) as *const IpaHwMhiChannelErrorEventParams_t))) as i32), ((IpaHwMhiChannelErrorEventParams_t::__bf_get_reserved((((&raw mut (evt).params)) as *const IpaHwMhiChannelErrorEventParams_t))) as i32));
                    }
                }
            }
        }
    } else {
        if ((((core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).eventOp)) as *const u8)) as i32)) == ((33 as i32))) {
            let mut evt: IpaHwMhiChannelWakeupEventData_t = core::mem::zeroed::<IpaHwMhiChannelWakeupEventData_t>();
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d WakeUp channel request\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_event_hdlr\0".as_ptr()) as *const u8), (516 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d WakeUp channel request\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_event_hdlr\0".as_ptr()) as *const u8), (516 as i32));
                        }
                    }
                }
            }
            (evt).raw32b = core::ptr::read_unaligned(((&raw mut (*(uc_sram_mmio)).eventParams)) as *const u32);
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d channelHandle=%d reserved=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_event_hdlr\0".as_ptr()) as *const u8), (519 as i32), ((IpaHwMhiChannelWakeupEventParams_t::__bf_get_channelHandle((((&raw mut (evt).params)) as *const IpaHwMhiChannelWakeupEventParams_t))) as i32), ((IpaHwMhiChannelWakeupEventParams_t::__bf_get_reserved((((&raw mut (evt).params)) as *const IpaHwMhiChannelWakeupEventParams_t))) as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d channelHandle=%d reserved=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_event_hdlr\0".as_ptr()) as *const u8), (519 as i32), ((IpaHwMhiChannelWakeupEventParams_t::__bf_get_channelHandle((((&raw mut (evt).params)) as *const IpaHwMhiChannelWakeupEventParams_t))) as i32), ((IpaHwMhiChannelWakeupEventParams_t::__bf_get_reserved((((&raw mut (evt).params)) as *const IpaHwMhiChannelWakeupEventParams_t))) as i32));
                        }
                    }
                }
            }
            (((*(ipa3_uc_mhi_ctx)).wakeup_request_cb).unwrap_unchecked())();
        }
    }
}

// source line 524
unsafe extern "C" fn ipa3_uc_mhi_event_log_info_hdlr(mut uc_event_top_mmio: *mut IpaHwEventLogInfoData_t) {
    let mut evt_info_ptr: *mut Ipa3HwEventInfoData_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut Ipa3HwEventInfoData_t);
    let mut size: u32 = 0 as u32;
    if ((((core::ptr::read_unaligned(((&raw mut (*(uc_event_top_mmio)).protocolMask)) as *const u32)) & ((((2 as i32)) as u32)))) == ((0 as u32))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d MHI feature missing 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_event_log_info_hdlr\0".as_ptr()) as *const u8), (533 as i32), core::ptr::read_unaligned(((&raw mut (*(uc_event_top_mmio)).protocolMask)) as *const u32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d MHI feature missing 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_event_log_info_hdlr\0".as_ptr()) as *const u8), (533 as i32), core::ptr::read_unaligned(((&raw mut (*(uc_event_top_mmio)).protocolMask)) as *const u32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d MHI feature missing 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_event_log_info_hdlr\0".as_ptr()) as *const u8), (533 as i32), core::ptr::read_unaligned(((&raw mut (*(uc_event_top_mmio)).protocolMask)) as *const u32));
                    }
                }
            }
        }
        return;
    }
    evt_info_ptr = (((&raw mut (*(uc_event_top_mmio)).statsInfo)) as *mut Ipa3HwEventInfoData_t);
    size = IpaHwFeatureInfoParams_t::__bf_get_size((((&raw mut ((*((((&raw mut (*(evt_info_ptr)).featureInfo)) as *mut Ipa3HwFeatureInfoData_t)).wrapping_offset(((1 as i32)) as isize))).params)) as *const IpaHwFeatureInfoParams_t));
    if ((((size) as u64)) != ((176u64))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d mhi stats sz invalid exp=%zu is=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_event_log_info_hdlr\0".as_ptr()) as *const u8), (542 as i32), (176u64), size) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d mhi stats sz invalid exp=%zu is=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_event_log_info_hdlr\0".as_ptr()) as *const u8), (542 as i32), (176u64), size);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d mhi stats sz invalid exp=%zu is=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_event_log_info_hdlr\0".as_ptr()) as *const u8), (542 as i32), (176u64), size);
                    }
                }
            }
        }
        return;
    }
    (*(ipa3_uc_mhi_ctx)).mhi_uc_stats_ofst = ((core::ptr::read_unaligned(((&raw mut (*(evt_info_ptr)).baseAddrOffset)) as *const u32)).wrapping_add(IpaHwFeatureInfoParams_t::__bf_get_offset((((&raw mut ((*((((&raw mut (*(evt_info_ptr)).featureInfo)) as *mut Ipa3HwFeatureInfoData_t)).wrapping_offset(((1 as i32)) as isize))).params)) as *const IpaHwFeatureInfoParams_t))));
    {
        { {
}
_printk(((b"\x013ipa %s:%d MHI stats ofst=0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_event_log_info_hdlr\0".as_ptr()) as *const u8), (549 as i32), (*(ipa3_uc_mhi_ctx)).mhi_uc_stats_ofst) };
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d MHI stats ofst=0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_event_log_info_hdlr\0".as_ptr()) as *const u8), (549 as i32), (*(ipa3_uc_mhi_ctx)).mhi_uc_stats_ofst);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d MHI stats ofst=0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_event_log_info_hdlr\0".as_ptr()) as *const u8), (549 as i32), (*(ipa3_uc_mhi_ctx)).mhi_uc_stats_ofst);
                }
            }
        }
    }
    if (((((((*(ipa3_uc_mhi_ctx)).mhi_uc_stats_ofst) as u64)).wrapping_add((176u64)))) >= ((((((((*((*(ipa3_ctx)).ctrl)).ipa_reg_base_ofst).wrapping_add(ipahal_get_reg_n_ofst((((64 as i32)) as u32), (0 as u32))))).wrapping_add((((*(ipa3_ctx)).smem_sz) as u32)))) as u64))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d uc_mhi_stats 0x%x outside SRAM\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_event_log_info_hdlr\0".as_ptr()) as *const u8), (556 as i32), (*(ipa3_uc_mhi_ctx)).mhi_uc_stats_ofst) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d uc_mhi_stats 0x%x outside SRAM\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_event_log_info_hdlr\0".as_ptr()) as *const u8), (556 as i32), (*(ipa3_uc_mhi_ctx)).mhi_uc_stats_ofst);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d uc_mhi_stats 0x%x outside SRAM\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_event_log_info_hdlr\0".as_ptr()) as *const u8), (556 as i32), (*(ipa3_uc_mhi_ctx)).mhi_uc_stats_ofst);
                    }
                }
            }
        }
        return;
    }
    (*(ipa3_uc_mhi_ctx)).mhi_uc_stats_mmio = ((__ioremap_prot((((((*(ipa3_ctx)).ipa_wrapper_base).wrapping_add((*(ipa3_uc_mhi_ctx)).mhi_uc_stats_ofst))) as u64), (176u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init })) as *mut IpaHwStatsMhiInfoData_t);
    if (!(!((*(ipa3_uc_mhi_ctx)).mhi_uc_stats_mmio).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d fail to ioremap uc mhi stats\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_event_log_info_hdlr\0".as_ptr()) as *const u8), (565 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to ioremap uc mhi stats\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_event_log_info_hdlr\0".as_ptr()) as *const u8), (565 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to ioremap uc mhi stats\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_event_log_info_hdlr\0".as_ptr()) as *const u8), (565 as i32));
                    }
                }
            }
        }
        return;
    }
}

// source line 570
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_mhi_init(mut ready_cb: Option<unsafe extern "C" fn()>, mut wakeup_request_cb: Option<unsafe extern "C" fn()>) -> i32 {
    let mut hdlrs: ipa3_uc_hdlrs = core::mem::zeroed::<ipa3_uc_hdlrs>();
    if !(ipa3_uc_mhi_ctx).is_null() {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Already initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_init\0".as_ptr()) as *const u8), (575 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Already initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_init\0".as_ptr()) as *const u8), (575 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Already initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_init\0".as_ptr()) as *const u8), (575 as i32));
                    }
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    ipa3_uc_mhi_ctx = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa3_uc_mhi_ctx);
    if (!(!(ipa3_uc_mhi_ctx).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d no mem\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_init\0".as_ptr()) as *const u8), (581 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d no mem\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_init\0".as_ptr()) as *const u8), (581 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d no mem\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_init\0".as_ptr()) as *const u8), (581 as i32));
                    }
                }
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    (*(ipa3_uc_mhi_ctx)).ready_cb = ready_cb;
    (*(ipa3_uc_mhi_ctx)).wakeup_request_cb = wakeup_request_cb;
    memset((((((&raw mut (hdlrs))) as *mut ipa3_uc_hdlrs)) as *mut core::ffi::c_void), (0 as i32), (40u64));
    (hdlrs).ipa_uc_loaded_hdlr = (*(ipa3_uc_mhi_ctx)).ready_cb;
    (hdlrs).ipa3_uc_response_hdlr = Some(ipa3_uc_mhi_response_hdlr);
    (hdlrs).ipa_uc_event_hdlr = Some(ipa3_uc_mhi_event_hdlr);
    (hdlrs).ipa_uc_event_log_info_hdlr = Some(ipa3_uc_mhi_event_log_info_hdlr);
    ipa3_uc_register_handlers((((1 as i32)) as u32), (((&raw mut (hdlrs))) as *mut ipa3_uc_hdlrs));
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Done\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_init\0".as_ptr()) as *const u8), (595 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Done\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_init\0".as_ptr()) as *const u8), (595 as i32));
                }
            }
        }
    }
    return (0 as i32);
}

// source line 599
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_mhi_cleanup() {
    let mut null_hdlrs: ipa3_uc_hdlrs = { let mut __init: ipa3_uc_hdlrs = core::mem::zeroed();
__init.ipa_uc_loaded_hdlr = (Option::<unsafe extern "C" fn()>::None);
__init };
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Enter\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_cleanup\0".as_ptr()) as *const u8), (603 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Enter\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_cleanup\0".as_ptr()) as *const u8), (603 as i32));
                }
            }
        }
    }
    if (!(!(ipa3_uc_mhi_ctx).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d ipa3_uc_mhi_ctx is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_cleanup\0".as_ptr()) as *const u8), (606 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa3_uc_mhi_ctx is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_cleanup\0".as_ptr()) as *const u8), (606 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa3_uc_mhi_ctx is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_cleanup\0".as_ptr()) as *const u8), (606 as i32));
                    }
                }
            }
        }
        return;
    }
    ipa3_uc_register_handlers((((1 as i32)) as u32), (((&raw mut (null_hdlrs))) as *mut ipa3_uc_hdlrs));
    kfree(((ipa3_uc_mhi_ctx) as *const core::ffi::c_void));
    ipa3_uc_mhi_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_uc_mhi_ctx);
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Done\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_cleanup\0".as_ptr()) as *const u8), (613 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Done\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_cleanup\0".as_ptr()) as *const u8), (613 as i32));
                }
            }
        }
    }
}

// source line 616
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_mhi_init_engine(mut msi: *mut ipa_mhi_msi_info, mut mmio_addr: u32, mut host_ctrl_addr: u32, mut host_data_addr: u32, mut first_ch_idx: u32, mut first_evt_idx: u32) -> i32 {
    let mut res: i32 = 0 as i32;
    let mut mem: ipa_mem_buffer = core::mem::zeroed::<ipa_mem_buffer>();
    let mut init_cmd_data: *mut IpaHwMhiInitCmdData_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut IpaHwMhiInitCmdData_t);
    let mut msi_cmd: *mut IpaHwMhiMsiCmdData_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut IpaHwMhiMsiCmdData_t);
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_disable_clks: {
        if (!(!(ipa3_uc_mhi_ctx).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_init_engine\0".as_ptr()) as *const u8), (626 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_init_engine\0".as_ptr()) as *const u8), (626 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_init_engine\0".as_ptr()) as *const u8), (626 as i32));
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (630 as i32);
            (log_info).r#type = (((1 as i32)) as u32);
            (log_info).id_string = ((b"ipa3_uc_mhi_init_engine\0".as_ptr()) as *const u8);
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        res = ipa3_uc_update_hw_flags((0 as u32));
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d ipa3_uc_update_hw_flags failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_init_engine\0".as_ptr()) as *const u8), (634 as i32), res) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa3_uc_update_hw_flags failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_init_engine\0".as_ptr()) as *const u8), (634 as i32), res);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa3_uc_update_hw_flags failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_init_engine\0".as_ptr()) as *const u8), (634 as i32), res);
                        }
                    }
                }
            }
            break '__lbl_disable_clks;
        }
        (mem).size = (((24u64)) as u32);
        (mem).base = dma_alloc_coherent((*(ipa3_ctx)).pdev, (((mem).size) as u64), (((&raw mut (mem).phys_base)) as *mut u64), (3264 as u32));
        if (!(!((mem).base).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to alloc DMA buff of size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_init_engine\0".as_ptr()) as *const u8), (642 as i32), (mem).size) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to alloc DMA buff of size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_init_engine\0".as_ptr()) as *const u8), (642 as i32), (mem).size);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to alloc DMA buff of size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_init_engine\0".as_ptr()) as *const u8), (642 as i32), (mem).size);
                        }
                    }
                }
            }
            res = ((12 as i32)).wrapping_neg();
            break '__lbl_disable_clks;
        }
        init_cmd_data = (((mem).base) as *mut IpaHwMhiInitCmdData_t);
        (*(init_cmd_data)).msiAddress = (*(msi)).addr_low;
        (*(init_cmd_data)).mmioBaseAddress = mmio_addr;
        (*(init_cmd_data)).deviceMhiCtrlBaseAddress = host_ctrl_addr;
        (*(init_cmd_data)).deviceMhiDataBaseAddress = host_data_addr;
        (*(init_cmd_data)).firstChannelIndex = first_ch_idx;
        (*(init_cmd_data)).firstEventRingIndex = first_evt_idx;
        res = ipa3_uc_send_cmd((((mem).phys_base) as u32), (((32 as i32)) as u32), (0 as u32), ((0 as i32)) != 0, (((300 as i32)) as u64));
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d ipa3_uc_send_cmd failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_init_engine\0".as_ptr()) as *const u8), (656 as i32), res) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa3_uc_send_cmd failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_init_engine\0".as_ptr()) as *const u8), (656 as i32), res);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa3_uc_send_cmd failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_init_engine\0".as_ptr()) as *const u8), (656 as i32), res);
                        }
                    }
                }
            }
            dma_free_coherent((*(ipa3_ctx)).pdev, (((mem).size) as u64), (mem).base, (mem).phys_base);
            break '__lbl_disable_clks;
        }
        dma_free_coherent((*(ipa3_ctx)).pdev, (((mem).size) as u64), (mem).base, (mem).phys_base);
        (mem).size = (((16u64)) as u32);
        (mem).base = dma_alloc_coherent((*(ipa3_ctx)).pdev, (((mem).size) as u64), (((&raw mut (mem).phys_base)) as *mut u64), (3264 as u32));
        if (!(!((mem).base).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to alloc DMA buff of size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_init_engine\0".as_ptr()) as *const u8), (668 as i32), (mem).size) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to alloc DMA buff of size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_init_engine\0".as_ptr()) as *const u8), (668 as i32), (mem).size);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to alloc DMA buff of size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_init_engine\0".as_ptr()) as *const u8), (668 as i32), (mem).size);
                        }
                    }
                }
            }
            res = ((12 as i32)).wrapping_neg();
            break '__lbl_disable_clks;
        }
        msi_cmd = (((mem).base) as *mut IpaHwMhiMsiCmdData_t);
        (*(msi_cmd)).msiAddress_hi = (*(msi)).addr_hi;
        (*(msi_cmd)).msiAddress_low = (*(msi)).addr_low;
        (*(msi_cmd)).msiData = (*(msi)).data;
        (*(msi_cmd)).msiMask = (*(msi)).mask;
        res = ipa3_uc_send_cmd((((mem).phys_base) as u32), (((34 as i32)) as u32), (0 as u32), ((0 as i32)) != 0, (((300 as i32)) as u64));
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d ipa3_uc_send_cmd failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_init_engine\0".as_ptr()) as *const u8), (681 as i32), res) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa3_uc_send_cmd failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_init_engine\0".as_ptr()) as *const u8), (681 as i32), res);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa3_uc_send_cmd failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_init_engine\0".as_ptr()) as *const u8), (681 as i32), res);
                        }
                    }
                }
            }
            dma_free_coherent((*(ipa3_ctx)).pdev, (((mem).size) as u64), (mem).base, (mem).phys_base);
            break '__lbl_disable_clks;
        }
        dma_free_coherent((*(ipa3_ctx)).pdev, (((mem).size) as u64), (mem).base, (mem).phys_base);
        res = (0 as i32);
    } // label: disable_clks
    {
        (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *mut u8) });
        (log_info__1).line = (692 as i32);
        (log_info__1).r#type = (((1 as i32)) as u32);
        (log_info__1).id_string = ((b"ipa3_uc_mhi_init_engine\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
    }
    return res;
    0 as i32
}

// source line 697
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_mhi_init_channel(mut ipa_ep_idx: i32, mut channelHandle: i32, mut contexArrayIndex: i32, mut channelDirection: i32) -> i32 {
    let mut res: i32 = 0 as i32;
    let mut init_cmd: IpaHwMhiInitChannelCmdData_t = core::mem::zeroed::<IpaHwMhiInitChannelCmdData_t>();
    let mut uc_rsp: IpaHwMhiChangeChannelStateResponseData_t = core::mem::zeroed::<IpaHwMhiChangeChannelStateResponseData_t>();
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_disable_clks: {
        if (!(!(ipa3_uc_mhi_ctx).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_init_channel\0".as_ptr()) as *const u8), (706 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_init_channel\0".as_ptr()) as *const u8), (706 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_init_channel\0".as_ptr()) as *const u8), (706 as i32));
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        if ((((ipa_ep_idx) < ((0 as i32)))) || (((((ipa_ep_idx) as u32)) >= ((*(ipa3_ctx)).ipa_num_pipes)))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Invalid ipa_ep_idx.\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_init_channel\0".as_ptr()) as *const u8), (711 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid ipa_ep_idx.\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_init_channel\0".as_ptr()) as *const u8), (711 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid ipa_ep_idx.\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_init_channel\0".as_ptr()) as *const u8), (711 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (715 as i32);
            (log_info).r#type = (((1 as i32)) as u32);
            (log_info).id_string = ((b"ipa3_uc_mhi_init_channel\0".as_ptr()) as *const u8);
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        memset((((((&raw mut (uc_rsp))) as *mut IpaHwMhiChangeChannelStateResponseData_t)) as *mut core::ffi::c_void), (0 as i32), (4u64));
        IpaHwMhiChangeChannelStateResponseParams_t::__bf_set_state((((&raw mut (uc_rsp).params)) as *mut IpaHwMhiChangeChannelStateResponseParams_t), (((2 as i32)) as u32));
        IpaHwMhiChangeChannelStateResponseParams_t::__bf_set_channelHandle((((&raw mut (uc_rsp).params)) as *mut IpaHwMhiChangeChannelStateResponseParams_t), ((channelHandle) as u32));
        (*(ipa3_uc_mhi_ctx)).expected_responseOp = (((32 as i32)) as u8);
        (*(ipa3_uc_mhi_ctx)).expected_responseParams = (uc_rsp).raw32b;
        memset((((((&raw mut (init_cmd))) as *mut IpaHwMhiInitChannelCmdData_t)) as *mut core::ffi::c_void), (0 as i32), (4u64));
        IpaHwMhiInitChannelCmdParams_t::__bf_set_channelHandle((((&raw mut (init_cmd).params)) as *mut IpaHwMhiInitChannelCmdParams_t), ((channelHandle) as u32));
        IpaHwMhiInitChannelCmdParams_t::__bf_set_contexArrayIndex((((&raw mut (init_cmd).params)) as *mut IpaHwMhiInitChannelCmdParams_t), ((contexArrayIndex) as u32));
        IpaHwMhiInitChannelCmdParams_t::__bf_set_bamPipeId((((&raw mut (init_cmd).params)) as *mut IpaHwMhiInitChannelCmdParams_t), ((ipa_ep_idx) as u32));
        IpaHwMhiInitChannelCmdParams_t::__bf_set_channelDirection((((&raw mut (init_cmd).params)) as *mut IpaHwMhiInitChannelCmdParams_t), ((channelDirection) as u32));
        res = ipa3_uc_send_cmd((init_cmd).raw32b, (((33 as i32)) as u32), (0 as u32), ((0 as i32)) != 0, (((300 as i32)) as u64));
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d ipa3_uc_send_cmd failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_init_channel\0".as_ptr()) as *const u8), (733 as i32), res) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa3_uc_send_cmd failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_init_channel\0".as_ptr()) as *const u8), (733 as i32), res);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa3_uc_send_cmd failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_init_channel\0".as_ptr()) as *const u8), (733 as i32), res);
                        }
                    }
                }
            }
            break '__lbl_disable_clks;
        }
        res = (0 as i32);
    } // label: disable_clks
    {
        (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *mut u8) });
        (log_info__1).line = (740 as i32);
        (log_info__1).r#type = (((1 as i32)) as u32);
        (log_info__1).id_string = ((b"ipa3_uc_mhi_init_channel\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
    }
    return res;
    0 as i32
}

// source line 745
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_mhi_reset_channel(mut channelHandle: i32) -> i32 {
    let mut cmd: IpaHwMhiChangeChannelStateCmdData_t = core::mem::zeroed::<IpaHwMhiChangeChannelStateCmdData_t>();
    let mut uc_rsp: IpaHwMhiChangeChannelStateResponseData_t = core::mem::zeroed::<IpaHwMhiChangeChannelStateResponseData_t>();
    let mut res: i32 = 0 as i32;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_disable_clks: {
        if (!(!(ipa3_uc_mhi_ctx).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_reset_channel\0".as_ptr()) as *const u8), (752 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_reset_channel\0".as_ptr()) as *const u8), (752 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_reset_channel\0".as_ptr()) as *const u8), (752 as i32));
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (755 as i32);
            (log_info).r#type = (((1 as i32)) as u32);
            (log_info).id_string = ((b"ipa3_uc_mhi_reset_channel\0".as_ptr()) as *const u8);
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        memset((((((&raw mut (uc_rsp))) as *mut IpaHwMhiChangeChannelStateResponseData_t)) as *mut core::ffi::c_void), (0 as i32), (4u64));
        IpaHwMhiChangeChannelStateResponseParams_t::__bf_set_state((((&raw mut (uc_rsp).params)) as *mut IpaHwMhiChangeChannelStateResponseParams_t), (0 as u32));
        IpaHwMhiChangeChannelStateResponseParams_t::__bf_set_channelHandle((((&raw mut (uc_rsp).params)) as *mut IpaHwMhiChangeChannelStateResponseParams_t), ((channelHandle) as u32));
        (*(ipa3_uc_mhi_ctx)).expected_responseOp = (((32 as i32)) as u8);
        (*(ipa3_uc_mhi_ctx)).expected_responseParams = (uc_rsp).raw32b;
        memset((((((&raw mut (cmd))) as *mut IpaHwMhiChangeChannelStateCmdData_t)) as *mut core::ffi::c_void), (0 as i32), (4u64));
        IpaHwMhiChangeChannelStateCmdParams_t::__bf_set_requestedState((((&raw mut (cmd).params)) as *mut IpaHwMhiChangeChannelStateCmdParams_t), (0 as u32));
        IpaHwMhiChangeChannelStateCmdParams_t::__bf_set_channelHandle((((&raw mut (cmd).params)) as *mut IpaHwMhiChangeChannelStateCmdParams_t), ((channelHandle) as u32));
        res = ipa3_uc_send_cmd((cmd).raw32b, (((35 as i32)) as u32), (0 as u32), ((0 as i32)) != 0, (((300 as i32)) as u64));
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d ipa3_uc_send_cmd failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_reset_channel\0".as_ptr()) as *const u8), (770 as i32), res) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa3_uc_send_cmd failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_reset_channel\0".as_ptr()) as *const u8), (770 as i32), res);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa3_uc_send_cmd failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_reset_channel\0".as_ptr()) as *const u8), (770 as i32), res);
                        }
                    }
                }
            }
            break '__lbl_disable_clks;
        }
        res = (0 as i32);
    } // label: disable_clks
    {
        (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *mut u8) });
        (log_info__1).line = (777 as i32);
        (log_info__1).r#type = (((1 as i32)) as u32);
        (log_info__1).id_string = ((b"ipa3_uc_mhi_reset_channel\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
    }
    return res;
    0 as i32
}

// source line 781
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_mhi_suspend_channel(mut channelHandle: i32) -> i32 {
    let mut cmd: IpaHwMhiChangeChannelStateCmdData_t = core::mem::zeroed::<IpaHwMhiChangeChannelStateCmdData_t>();
    let mut uc_rsp: IpaHwMhiChangeChannelStateResponseData_t = core::mem::zeroed::<IpaHwMhiChangeChannelStateResponseData_t>();
    let mut res: i32 = 0 as i32;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_disable_clks: {
        if (!(!(ipa3_uc_mhi_ctx).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_suspend_channel\0".as_ptr()) as *const u8), (788 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_suspend_channel\0".as_ptr()) as *const u8), (788 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_suspend_channel\0".as_ptr()) as *const u8), (788 as i32));
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (791 as i32);
            (log_info).r#type = (((1 as i32)) as u32);
            (log_info).id_string = ((b"ipa3_uc_mhi_suspend_channel\0".as_ptr()) as *const u8);
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        memset((((((&raw mut (uc_rsp))) as *mut IpaHwMhiChangeChannelStateResponseData_t)) as *mut core::ffi::c_void), (0 as i32), (4u64));
        IpaHwMhiChangeChannelStateResponseParams_t::__bf_set_state((((&raw mut (uc_rsp).params)) as *mut IpaHwMhiChangeChannelStateResponseParams_t), (((3 as i32)) as u32));
        IpaHwMhiChangeChannelStateResponseParams_t::__bf_set_channelHandle((((&raw mut (uc_rsp).params)) as *mut IpaHwMhiChangeChannelStateResponseParams_t), ((channelHandle) as u32));
        (*(ipa3_uc_mhi_ctx)).expected_responseOp = (((32 as i32)) as u8);
        (*(ipa3_uc_mhi_ctx)).expected_responseParams = (uc_rsp).raw32b;
        memset((((((&raw mut (cmd))) as *mut IpaHwMhiChangeChannelStateCmdData_t)) as *mut core::ffi::c_void), (0 as i32), (4u64));
        IpaHwMhiChangeChannelStateCmdParams_t::__bf_set_requestedState((((&raw mut (cmd).params)) as *mut IpaHwMhiChangeChannelStateCmdParams_t), (((3 as i32)) as u32));
        IpaHwMhiChangeChannelStateCmdParams_t::__bf_set_channelHandle((((&raw mut (cmd).params)) as *mut IpaHwMhiChangeChannelStateCmdParams_t), ((channelHandle) as u32));
        res = ipa3_uc_send_cmd((cmd).raw32b, (((35 as i32)) as u32), (0 as u32), ((0 as i32)) != 0, (((300 as i32)) as u64));
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d ipa3_uc_send_cmd failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_suspend_channel\0".as_ptr()) as *const u8), (806 as i32), res) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa3_uc_send_cmd failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_suspend_channel\0".as_ptr()) as *const u8), (806 as i32), res);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa3_uc_send_cmd failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_suspend_channel\0".as_ptr()) as *const u8), (806 as i32), res);
                        }
                    }
                }
            }
            break '__lbl_disable_clks;
        }
        res = (0 as i32);
    } // label: disable_clks
    {
        (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *mut u8) });
        (log_info__1).line = (813 as i32);
        (log_info__1).r#type = (((1 as i32)) as u32);
        (log_info__1).id_string = ((b"ipa3_uc_mhi_suspend_channel\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
    }
    return res;
    0 as i32
}

// source line 817
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_mhi_resume_channel(mut channelHandle: i32, mut LPTransitionRejected: bool) -> i32 {
    let mut cmd: IpaHwMhiChangeChannelStateCmdData_t = core::mem::zeroed::<IpaHwMhiChangeChannelStateCmdData_t>();
    let mut uc_rsp: IpaHwMhiChangeChannelStateResponseData_t = core::mem::zeroed::<IpaHwMhiChangeChannelStateResponseData_t>();
    let mut res: i32 = 0 as i32;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_disable_clks: {
        if (!(!(ipa3_uc_mhi_ctx).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_resume_channel\0".as_ptr()) as *const u8), (824 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_resume_channel\0".as_ptr()) as *const u8), (824 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_resume_channel\0".as_ptr()) as *const u8), (824 as i32));
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (827 as i32);
            (log_info).r#type = (((1 as i32)) as u32);
            (log_info).id_string = ((b"ipa3_uc_mhi_resume_channel\0".as_ptr()) as *const u8);
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        memset((((((&raw mut (uc_rsp))) as *mut IpaHwMhiChangeChannelStateResponseData_t)) as *mut core::ffi::c_void), (0 as i32), (4u64));
        IpaHwMhiChangeChannelStateResponseParams_t::__bf_set_state((((&raw mut (uc_rsp).params)) as *mut IpaHwMhiChangeChannelStateResponseParams_t), (((2 as i32)) as u32));
        IpaHwMhiChangeChannelStateResponseParams_t::__bf_set_channelHandle((((&raw mut (uc_rsp).params)) as *mut IpaHwMhiChangeChannelStateResponseParams_t), ((channelHandle) as u32));
        (*(ipa3_uc_mhi_ctx)).expected_responseOp = (((32 as i32)) as u8);
        (*(ipa3_uc_mhi_ctx)).expected_responseParams = (uc_rsp).raw32b;
        memset((((((&raw mut (cmd))) as *mut IpaHwMhiChangeChannelStateCmdData_t)) as *mut core::ffi::c_void), (0 as i32), (4u64));
        IpaHwMhiChangeChannelStateCmdParams_t::__bf_set_requestedState((((&raw mut (cmd).params)) as *mut IpaHwMhiChangeChannelStateCmdParams_t), (((2 as i32)) as u32));
        IpaHwMhiChangeChannelStateCmdParams_t::__bf_set_channelHandle((((&raw mut (cmd).params)) as *mut IpaHwMhiChangeChannelStateCmdParams_t), ((channelHandle) as u32));
        IpaHwMhiChangeChannelStateCmdParams_t::__bf_set_LPTransitionRejected((((&raw mut (cmd).params)) as *mut IpaHwMhiChangeChannelStateCmdParams_t), ((LPTransitionRejected) as u32));
        res = ipa3_uc_send_cmd((cmd).raw32b, (((35 as i32)) as u32), (0 as u32), ((0 as i32)) != 0, (((300 as i32)) as u64));
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d ipa3_uc_send_cmd failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_resume_channel\0".as_ptr()) as *const u8), (843 as i32), res) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa3_uc_send_cmd failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_resume_channel\0".as_ptr()) as *const u8), (843 as i32), res);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa3_uc_send_cmd failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_resume_channel\0".as_ptr()) as *const u8), (843 as i32), res);
                        }
                    }
                }
            }
            break '__lbl_disable_clks;
        }
        res = (0 as i32);
    } // label: disable_clks
    {
        (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *mut u8) });
        (log_info__1).line = (850 as i32);
        (log_info__1).r#type = (((1 as i32)) as u32);
        (log_info__1).id_string = ((b"ipa3_uc_mhi_resume_channel\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
    }
    return res;
    0 as i32
}

// source line 854
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_mhi_stop_event_update_channel(mut channelHandle: i32) -> i32 {
    let mut cmd: IpaHwMhiStopEventUpdateData_t = core::mem::zeroed::<IpaHwMhiStopEventUpdateData_t>();
    let mut res: i32 = 0 as i32;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_disable_clks: {
        if (!(!(ipa3_uc_mhi_ctx).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_stop_event_update_channel\0".as_ptr()) as *const u8), (860 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_stop_event_update_channel\0".as_ptr()) as *const u8), (860 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_stop_event_update_channel\0".as_ptr()) as *const u8), (860 as i32));
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (863 as i32);
            (log_info).r#type = (((1 as i32)) as u32);
            (log_info).id_string = ((b"ipa3_uc_mhi_stop_event_update_channel\0".as_ptr()) as *const u8);
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        memset((((((&raw mut (cmd))) as *mut IpaHwMhiStopEventUpdateData_t)) as *mut core::ffi::c_void), (0 as i32), (4u64));
        IpaHwMhiStopEventUpdateDataParams_t::__bf_set_channelHandle((((&raw mut (cmd).params)) as *mut IpaHwMhiStopEventUpdateDataParams_t), ((channelHandle) as u32));
        (*(ipa3_uc_mhi_ctx)).expected_responseOp = (((37 as i32)) as u8);
        (*(ipa3_uc_mhi_ctx)).expected_responseParams = (cmd).raw32b;
        res = ipa3_uc_send_cmd((cmd).raw32b, (((37 as i32)) as u32), (0 as u32), ((0 as i32)) != 0, (((300 as i32)) as u64));
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d ipa3_uc_send_cmd failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_stop_event_update_channel\0".as_ptr()) as *const u8), (875 as i32), res) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa3_uc_send_cmd failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_stop_event_update_channel\0".as_ptr()) as *const u8), (875 as i32), res);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa3_uc_send_cmd failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_stop_event_update_channel\0".as_ptr()) as *const u8), (875 as i32), res);
                        }
                    }
                }
            }
            break '__lbl_disable_clks;
        }
        res = (0 as i32);
    } // label: disable_clks
    {
        (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *mut u8) });
        (log_info__1).line = (881 as i32);
        (log_info__1).r#type = (((1 as i32)) as u32);
        (log_info__1).id_string = ((b"ipa3_uc_mhi_stop_event_update_channel\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
    }
    return res;
    0 as i32
}

// source line 885
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_mhi_send_dl_ul_sync_info(mut cmd: *mut IpaHwMhiDlUlSyncCmdData_t) -> i32 {
    let mut res: i32 = 0 as i32;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_disable_clks: {
        if (!(!(ipa3_uc_mhi_ctx).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_send_dl_ul_sync_info\0".as_ptr()) as *const u8), (890 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_send_dl_ul_sync_info\0".as_ptr()) as *const u8), (890 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_send_dl_ul_sync_info\0".as_ptr()) as *const u8), (890 as i32));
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
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d isDlUlSyncEnabled=0x%x UlAccmVal=0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_send_dl_ul_sync_info\0".as_ptr()) as *const u8), (895 as i32), ((IpaHwMhiDlUlSyncCmdParams_t::__bf_get_isDlUlSyncEnabled((((&raw mut (*(cmd)).params)) as *const IpaHwMhiDlUlSyncCmdParams_t))) as i32), ((IpaHwMhiDlUlSyncCmdParams_t::__bf_get_UlAccmVal((((&raw mut (*(cmd)).params)) as *const IpaHwMhiDlUlSyncCmdParams_t))) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d isDlUlSyncEnabled=0x%x UlAccmVal=0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_send_dl_ul_sync_info\0".as_ptr()) as *const u8), (895 as i32), ((IpaHwMhiDlUlSyncCmdParams_t::__bf_get_isDlUlSyncEnabled((((&raw mut (*(cmd)).params)) as *const IpaHwMhiDlUlSyncCmdParams_t))) as i32), ((IpaHwMhiDlUlSyncCmdParams_t::__bf_get_UlAccmVal((((&raw mut (*(cmd)).params)) as *const IpaHwMhiDlUlSyncCmdParams_t))) as i32));
                    }
                }
            }
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ulMsiEventThreshold=0x%x dlMsiEventThreshold=0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_send_dl_ul_sync_info\0".as_ptr()) as *const u8), (898 as i32), ((IpaHwMhiDlUlSyncCmdParams_t::__bf_get_ulMsiEventThreshold((((&raw mut (*(cmd)).params)) as *const IpaHwMhiDlUlSyncCmdParams_t))) as i32), ((IpaHwMhiDlUlSyncCmdParams_t::__bf_get_dlMsiEventThreshold((((&raw mut (*(cmd)).params)) as *const IpaHwMhiDlUlSyncCmdParams_t))) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ulMsiEventThreshold=0x%x dlMsiEventThreshold=0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_send_dl_ul_sync_info\0".as_ptr()) as *const u8), (898 as i32), ((IpaHwMhiDlUlSyncCmdParams_t::__bf_get_ulMsiEventThreshold((((&raw mut (*(cmd)).params)) as *const IpaHwMhiDlUlSyncCmdParams_t))) as i32), ((IpaHwMhiDlUlSyncCmdParams_t::__bf_get_dlMsiEventThreshold((((&raw mut (*(cmd)).params)) as *const IpaHwMhiDlUlSyncCmdParams_t))) as i32));
                    }
                }
            }
        }
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (900 as i32);
            (log_info).r#type = (((1 as i32)) as u32);
            (log_info).id_string = ((b"ipa3_uc_mhi_send_dl_ul_sync_info\0".as_ptr()) as *const u8);
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        res = ipa3_uc_send_cmd((*(cmd)).raw32b, (((36 as i32)) as u32), (0 as u32), ((0 as i32)) != 0, (((300 as i32)) as u64));
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d ipa3_uc_send_cmd failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_send_dl_ul_sync_info\0".as_ptr()) as *const u8), (905 as i32), res) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa3_uc_send_cmd failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_send_dl_ul_sync_info\0".as_ptr()) as *const u8), (905 as i32), res);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa3_uc_send_cmd failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_send_dl_ul_sync_info\0".as_ptr()) as *const u8), (905 as i32), res);
                        }
                    }
                }
            }
            break '__lbl_disable_clks;
        }
        res = (0 as i32);
    } // label: disable_clks
    {
        (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc_mhi.c\0".as_ptr()) as *mut u8) });
        (log_info__1).line = (911 as i32);
        (log_info__1).r#type = (((1 as i32)) as u32);
        (log_info__1).id_string = ((b"ipa3_uc_mhi_send_dl_ul_sync_info\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
    }
    return res;
    0 as i32
}

// source line 915
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_mhi_print_stats(mut dbg_buff: *mut u8, mut size: i32) -> i32 {
    let mut nBytes: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    if (!(!((*(ipa3_uc_mhi_ctx)).mhi_uc_stats_mmio).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d MHI uc stats is not valid\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_print_stats\0".as_ptr()) as *const u8), (921 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d MHI uc stats is not valid\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_print_stats\0".as_ptr()) as *const u8), (921 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d MHI uc stats is not valid\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_mhi_print_stats\0".as_ptr()) as *const u8), (921 as i32));
                    }
                }
            }
        }
        return (0 as i32);
    }
    { let __old = nBytes; let __nv = __old.wrapping_add(scnprintf(((((dbg_buff).wrapping_offset((nBytes) as isize))) as *mut u8), ((((size).wrapping_sub(nBytes))) as u64), ((b"Common Stats:\n\0".as_ptr()) as *const u8))); nBytes = __nv; __nv };
    { let __old = nBytes; let __nv = __old.wrapping_add(scnprintf(((((dbg_buff).wrapping_offset((nBytes) as isize))) as *mut u8), ((((size).wrapping_sub(nBytes))) as u64), ((b"numULDLSync=0x%x\n\0".as_ptr()) as *const u8), ((*((*(ipa3_uc_mhi_ctx)).mhi_uc_stats_mmio)).mhiCmnStats).numULDLSync)); nBytes = __nv; __nv };
    { let __old = nBytes; let __nv = __old.wrapping_add(scnprintf(((((dbg_buff).wrapping_offset((nBytes) as isize))) as *mut u8), ((((size).wrapping_sub(nBytes))) as u64), ((b"numULTimerExpired=0x%x\n\0".as_ptr()) as *const u8), ((*((*(ipa3_uc_mhi_ctx)).mhi_uc_stats_mmio)).mhiCmnStats).numULTimerExpired)); nBytes = __nv; __nv };
    { let __old = nBytes; let __nv = __old.wrapping_add(scnprintf(((((dbg_buff).wrapping_offset((nBytes) as isize))) as *mut u8), ((((size).wrapping_sub(nBytes))) as u64), ((b"numChEvCtxWpRead=0x%x\n\0".as_ptr()) as *const u8), ((*((*(ipa3_uc_mhi_ctx)).mhi_uc_stats_mmio)).mhiCmnStats).numChEvCtxWpRead)); nBytes = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            { let __old = nBytes; let __nv = __old.wrapping_add(scnprintf(((((dbg_buff).wrapping_offset((nBytes) as isize))) as *mut u8), ((((size).wrapping_sub(nBytes))) as u64), ((b"Channel %d Stats:\n\0".as_ptr()) as *const u8), i)); nBytes = __nv; __nv };
            { let __old = nBytes; let __nv = __old.wrapping_add(scnprintf(((((dbg_buff).wrapping_offset((nBytes) as isize))) as *mut u8), ((((size).wrapping_sub(nBytes))) as u64), ((b"doorbellInt=0x%x\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*((*(ipa3_uc_mhi_ctx)).mhi_uc_stats_mmio)).mhiCnlStats)) as *mut IpaHwStatsMhiCnlInfoData_t)).wrapping_offset((i) as isize))).doorbellInt)); nBytes = __nv; __nv };
            { let __old = nBytes; let __nv = __old.wrapping_add(scnprintf(((((dbg_buff).wrapping_offset((nBytes) as isize))) as *mut u8), ((((size).wrapping_sub(nBytes))) as u64), ((b"reProccesed=0x%x\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*((*(ipa3_uc_mhi_ctx)).mhi_uc_stats_mmio)).mhiCnlStats)) as *mut IpaHwStatsMhiCnlInfoData_t)).wrapping_offset((i) as isize))).reProccesed)); nBytes = __nv; __nv };
            { let __old = nBytes; let __nv = __old.wrapping_add(scnprintf(((((dbg_buff).wrapping_offset((nBytes) as isize))) as *mut u8), ((((size).wrapping_sub(nBytes))) as u64), ((b"bamFifoFull=0x%x\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*((*(ipa3_uc_mhi_ctx)).mhi_uc_stats_mmio)).mhiCnlStats)) as *mut IpaHwStatsMhiCnlInfoData_t)).wrapping_offset((i) as isize))).bamFifoFull)); nBytes = __nv; __nv };
            { let __old = nBytes; let __nv = __old.wrapping_add(scnprintf(((((dbg_buff).wrapping_offset((nBytes) as isize))) as *mut u8), ((((size).wrapping_sub(nBytes))) as u64), ((b"bamFifoEmpty=0x%x\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*((*(ipa3_uc_mhi_ctx)).mhi_uc_stats_mmio)).mhiCnlStats)) as *mut IpaHwStatsMhiCnlInfoData_t)).wrapping_offset((i) as isize))).bamFifoEmpty)); nBytes = __nv; __nv };
            { let __old = nBytes; let __nv = __old.wrapping_add(scnprintf(((((dbg_buff).wrapping_offset((nBytes) as isize))) as *mut u8), ((((size).wrapping_sub(nBytes))) as u64), ((b"bamFifoUsageHigh=0x%x\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*((*(ipa3_uc_mhi_ctx)).mhi_uc_stats_mmio)).mhiCnlStats)) as *mut IpaHwStatsMhiCnlInfoData_t)).wrapping_offset((i) as isize))).bamFifoUsageHigh)); nBytes = __nv; __nv };
            { let __old = nBytes; let __nv = __old.wrapping_add(scnprintf(((((dbg_buff).wrapping_offset((nBytes) as isize))) as *mut u8), ((((size).wrapping_sub(nBytes))) as u64), ((b"bamFifoUsageLow=0x%x\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*((*(ipa3_uc_mhi_ctx)).mhi_uc_stats_mmio)).mhiCnlStats)) as *mut IpaHwStatsMhiCnlInfoData_t)).wrapping_offset((i) as isize))).bamFifoUsageLow)); nBytes = __nv; __nv };
            { let __old = nBytes; let __nv = __old.wrapping_add(scnprintf(((((dbg_buff).wrapping_offset((nBytes) as isize))) as *mut u8), ((((size).wrapping_sub(nBytes))) as u64), ((b"bamInt=0x%x\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*((*(ipa3_uc_mhi_ctx)).mhi_uc_stats_mmio)).mhiCnlStats)) as *mut IpaHwStatsMhiCnlInfoData_t)).wrapping_offset((i) as isize))).bamInt)); nBytes = __nv; __nv };
            { let __old = nBytes; let __nv = __old.wrapping_add(scnprintf(((((dbg_buff).wrapping_offset((nBytes) as isize))) as *mut u8), ((((size).wrapping_sub(nBytes))) as u64), ((b"ringFull=0x%x\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*((*(ipa3_uc_mhi_ctx)).mhi_uc_stats_mmio)).mhiCnlStats)) as *mut IpaHwStatsMhiCnlInfoData_t)).wrapping_offset((i) as isize))).ringFull)); nBytes = __nv; __nv };
            { let __old = nBytes; let __nv = __old.wrapping_add(scnprintf(((((dbg_buff).wrapping_offset((nBytes) as isize))) as *mut u8), ((((size).wrapping_sub(nBytes))) as u64), ((b"ringEmpty=0x%x\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*((*(ipa3_uc_mhi_ctx)).mhi_uc_stats_mmio)).mhiCnlStats)) as *mut IpaHwStatsMhiCnlInfoData_t)).wrapping_offset((i) as isize))).ringEmpty)); nBytes = __nv; __nv };
            { let __old = nBytes; let __nv = __old.wrapping_add(scnprintf(((((dbg_buff).wrapping_offset((nBytes) as isize))) as *mut u8), ((((size).wrapping_sub(nBytes))) as u64), ((b"ringUsageHigh=0x%x\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*((*(ipa3_uc_mhi_ctx)).mhi_uc_stats_mmio)).mhiCnlStats)) as *mut IpaHwStatsMhiCnlInfoData_t)).wrapping_offset((i) as isize))).ringUsageHigh)); nBytes = __nv; __nv };
            { let __old = nBytes; let __nv = __old.wrapping_add(scnprintf(((((dbg_buff).wrapping_offset((nBytes) as isize))) as *mut u8), ((((size).wrapping_sub(nBytes))) as u64), ((b"ringUsageLow=0x%x\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*((*(ipa3_uc_mhi_ctx)).mhi_uc_stats_mmio)).mhiCnlStats)) as *mut IpaHwStatsMhiCnlInfoData_t)).wrapping_offset((i) as isize))).ringUsageLow)); nBytes = __nv; __nv };
            { let __old = nBytes; let __nv = __old.wrapping_add(scnprintf(((((dbg_buff).wrapping_offset((nBytes) as isize))) as *mut u8), ((((size).wrapping_sub(nBytes))) as u64), ((b"delayedMsi=0x%x\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*((*(ipa3_uc_mhi_ctx)).mhi_uc_stats_mmio)).mhiCnlStats)) as *mut IpaHwStatsMhiCnlInfoData_t)).wrapping_offset((i) as isize))).delayedMsi)); nBytes = __nv; __nv };
            { let __old = nBytes; let __nv = __old.wrapping_add(scnprintf(((((dbg_buff).wrapping_offset((nBytes) as isize))) as *mut u8), ((((size).wrapping_sub(nBytes))) as u64), ((b"immediateMsi=0x%x\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*((*(ipa3_uc_mhi_ctx)).mhi_uc_stats_mmio)).mhiCnlStats)) as *mut IpaHwStatsMhiCnlInfoData_t)).wrapping_offset((i) as isize))).immediateMsi)); nBytes = __nv; __nv };
            { let __old = nBytes; let __nv = __old.wrapping_add(scnprintf(((((dbg_buff).wrapping_offset((nBytes) as isize))) as *mut u8), ((((size).wrapping_sub(nBytes))) as u64), ((b"thresholdMsi=0x%x\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*((*(ipa3_uc_mhi_ctx)).mhi_uc_stats_mmio)).mhiCnlStats)) as *mut IpaHwStatsMhiCnlInfoData_t)).wrapping_offset((i) as isize))).thresholdMsi)); nBytes = __nv; __nv };
            { let __old = nBytes; let __nv = __old.wrapping_add(scnprintf(((((dbg_buff).wrapping_offset((nBytes) as isize))) as *mut u8), ((((size).wrapping_sub(nBytes))) as u64), ((b"numSuspend=0x%x\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*((*(ipa3_uc_mhi_ctx)).mhi_uc_stats_mmio)).mhiCnlStats)) as *mut IpaHwStatsMhiCnlInfoData_t)).wrapping_offset((i) as isize))).numSuspend)); nBytes = __nv; __nv };
            { let __old = nBytes; let __nv = __old.wrapping_add(scnprintf(((((dbg_buff).wrapping_offset((nBytes) as isize))) as *mut u8), ((((size).wrapping_sub(nBytes))) as u64), ((b"numResume=0x%x\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*((*(ipa3_uc_mhi_ctx)).mhi_uc_stats_mmio)).mhiCnlStats)) as *mut IpaHwStatsMhiCnlInfoData_t)).wrapping_offset((i) as isize))).numResume)); nBytes = __nv; __nv };
            { let __old = nBytes; let __nv = __old.wrapping_add(scnprintf(((((dbg_buff).wrapping_offset((nBytes) as isize))) as *mut u8), ((((size).wrapping_sub(nBytes))) as u64), ((b"num_OOB=0x%x\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*((*(ipa3_uc_mhi_ctx)).mhi_uc_stats_mmio)).mhiCnlStats)) as *mut IpaHwStatsMhiCnlInfoData_t)).wrapping_offset((i) as isize))).num_OOB)); nBytes = __nv; __nv };
            { let __old = nBytes; let __nv = __old.wrapping_add(scnprintf(((((dbg_buff).wrapping_offset((nBytes) as isize))) as *mut u8), ((((size).wrapping_sub(nBytes))) as u64), ((b"num_OOB_timer_expiry=0x%x\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*((*(ipa3_uc_mhi_ctx)).mhi_uc_stats_mmio)).mhiCnlStats)) as *mut IpaHwStatsMhiCnlInfoData_t)).wrapping_offset((i) as isize))).num_OOB_timer_expiry)); nBytes = __nv; __nv };
            { let __old = nBytes; let __nv = __old.wrapping_add(scnprintf(((((dbg_buff).wrapping_offset((nBytes) as isize))) as *mut u8), ((((size).wrapping_sub(nBytes))) as u64), ((b"num_OOB_moderation_timer_start=0x%x\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*((*(ipa3_uc_mhi_ctx)).mhi_uc_stats_mmio)).mhiCnlStats)) as *mut IpaHwStatsMhiCnlInfoData_t)).wrapping_offset((i) as isize))).num_OOB_moderation_timer_start)); nBytes = __nv; __nv };
            { let __old = nBytes; let __nv = __old.wrapping_add(scnprintf(((((dbg_buff).wrapping_offset((nBytes) as isize))) as *mut u8), ((((size).wrapping_sub(nBytes))) as u64), ((b"num_db_mode_evt=0x%x\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*((*(ipa3_uc_mhi_ctx)).mhi_uc_stats_mmio)).mhiCnlStats)) as *mut IpaHwStatsMhiCnlInfoData_t)).wrapping_offset((i) as isize))).num_db_mode_evt)); nBytes = __nv; __nv };
        }
    }
    return nBytes;
}

