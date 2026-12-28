// ===========================================================================
// LAYER 1: Module Core Logic — ipa_uc
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_uc.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_ipam_t17_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut uc_loaded_nb_lock: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut uc_loaded_notifier: blocking_notifier_head = unsafe { { let mut __init: blocking_notifier_head = core::mem::zeroed();
__init.rwsem.count.counter = (0 as i64);
__init.rwsem.owner.counter = (0 as i64);
__init.rwsem.osq.tail.counter = (0 as i32);
__init.rwsem.wait_lock.raw_lock.val.counter = (0 as i32);
__init.rwsem.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rwsem_waiter);
__init.head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut notifier_block);
__init } };
    pub static mut ipa_uc_holb_wq: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    #[unsafe(no_mangle)]
    pub static mut ipa3_uc_hdlrs: [ipa3_uc_hdlrs; 8] = unsafe { { let mut __init: [ipa3_uc_hdlrs; 8] = core::mem::zeroed();
__init[0].ipa_uc_loaded_hdlr = (Option::<unsafe extern "C" fn()>::None);
__init } };
    #[unsafe(no_mangle)]
    pub static mut ipa3_holb_enabled_work: work_struct = unsafe { { let mut __init: work_struct = core::mem::zeroed();
__init.data.counter = (((4503599625273344 as u64)) as i64);
__init.entry.next = (((&raw mut (ipa3_holb_enabled_work).entry)) as *mut list_head);
__init.entry.prev = (((&raw mut (ipa3_holb_enabled_work).entry)) as *mut list_head);
__init.func = Some(ipa3_deferred_holb_work);
__init } };
}
use __globals::uc_loaded_nb_lock;
use __globals::uc_loaded_notifier;
use __globals::ipa_uc_holb_wq;
pub use __globals::ipa3_uc_hdlrs;
pub use __globals::ipa3_holb_enabled_work;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_uc_state_check: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_uc_state_check ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_uc_loaded_check: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_uc_loaded_check ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_uc_holb_enabled_check: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_uc_holb_enabled_check ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_uc_register_ready_cb: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_uc_register_ready_cb ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_uc_unregister_ready_cb: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_uc_unregister_ready_cb ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_uc_load_notify: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_uc_load_notify ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_uc_bw_monitor: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_uc_bw_monitor ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_set_wlan_tx_info: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_set_wlan_tx_info ; .previous");

// source line 341
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_hw_error_str(mut err_type: u32) -> *const u8 {
    let mut str: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    match ((err_type) as i128) {
        0 => '__kf_sw_1: {
            str = ((b"IPA_HW_ERROR_NONE\0".as_ptr()) as *const u8);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            str = ((b"IPA_HW_INVALID_DOORBELL_ERROR\0".as_ptr()) as *const u8);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            str = ((b"IPA_HW_DMA_ERROR\0".as_ptr()) as *const u8);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            str = ((b"IPA_HW_FATAL_SYSTEM_ERROR\0".as_ptr()) as *const u8);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            str = ((b"IPA_HW_INVALID_OPCODE\0".as_ptr()) as *const u8);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            str = ((b"IPA_HW_INVALID_PARAMS\0".as_ptr()) as *const u8);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            str = ((b"IPA_HW_CONS_DISABLE_CMD_GSI_STOP_FAILURE\0".as_ptr()) as *const u8);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            str = ((b"IPA_HW_PROD_DISABLE_CMD_GSI_STOP_FAILURE\0".as_ptr()) as *const u8);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            str = ((b"IPA_HW_GSI_CH_NOT_EMPTY_FAILURE\0".as_ptr()) as *const u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            str = ((b"INVALID ipa_hw_errors type\0".as_ptr()) as *const u8);
        },
    }
    return str;
}

// source line 380
unsafe extern "C" fn ipa3_deferred_holb_work(mut work: *mut work_struct) {
    let mut res: i32 = 0 as i32;
    let mut poll_period: u32 = 0 as u32;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_fail_holb_enable: {
        poll_period = (((*(ipa3_ctx)).uc_ctx).holb_monitor).poll_period;
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (386 as i32);
            (log_info).r#type = (((1 as i32)) as u32);
            (log_info).id_string = ((b"ipa3_deferred_holb_work\0".as_ptr()) as *const u8);
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        res = ipa3_uc_enable_holb_monitor(poll_period);
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Failed to enable HOLB monitoring %d\n\0".as_ptr()) as *const u8), ((b"ipa3_deferred_holb_work\0".as_ptr()) as *const u8), (389 as i32), res) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to enable HOLB monitoring %d\n\0".as_ptr()) as *const u8), ((b"ipa3_deferred_holb_work\0".as_ptr()) as *const u8), (389 as i32), res);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to enable HOLB monitoring %d\n\0".as_ptr()) as *const u8), ((b"ipa3_deferred_holb_work\0".as_ptr()) as *const u8), (389 as i32), res);
                        }
                    }
                }
            }
            break '__lbl_fail_holb_enable;
        }
        if (!(((*(ipa3_ctx)).uc_ctx).uc_event_ring_valid)) {
            if (ipa3_uc_setup_event_ring()) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed to set uc event ring\n\0".as_ptr()) as *const u8), ((b"ipa3_deferred_holb_work\0".as_ptr()) as *const u8), (394 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to set uc event ring\n\0".as_ptr()) as *const u8), ((b"ipa3_deferred_holb_work\0".as_ptr()) as *const u8), (394 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to set uc event ring\n\0".as_ptr()) as *const u8), ((b"ipa3_deferred_holb_work\0".as_ptr()) as *const u8), (394 as i32));
                            }
                        }
                    }
                }
                break '__lbl_fail_holb_enable;
            }
        }
        if (((*((((&raw mut (ipa3_uc_hdlrs))) as *mut ipa3_uc_hdlrs)).wrapping_offset(((0 as i32)) as isize))).ipa_uc_holb_enabled_hdlr).is_some() {
            ((((*((((&raw mut (ipa3_uc_hdlrs))) as *mut ipa3_uc_hdlrs)).wrapping_offset(((0 as i32)) as isize))).ipa_uc_holb_enabled_hdlr).unwrap_unchecked())();
        }
    } // label: fail_holb_enable
    {
        (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
        (log_info__1).line = (404 as i32);
        (log_info__1).r#type = (((1 as i32)) as u32);
        (log_info__1).id_string = ((b"ipa3_deferred_holb_work\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
    }
}

// source line 408
unsafe extern "C" fn ipa3_uc_save_dbg_stats(mut size: u32) {
    let mut prot_id: u8 = 0 as u8;
    let mut addr_offset: u32 = 0 as u32;
    let mut mmio: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_unmap: {
        prot_id = (((((((255 as i32)) as u32)) & (((core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).responseParams_1)) as *const u32)) >> (((24 as i32)) as u32))))) as u8);
        addr_offset = (((((16777215 as i32)) as u32)) & (core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).responseParams_1)) as *const u32)));
        mmio = __ioremap_prot((((((*(ipa3_ctx)).ipa_wrapper_base).wrapping_add(addr_offset))) as u64), (100 as u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
        if ((mmio) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d unexpected NULL mmio\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_save_dbg_stats\0".as_ptr()) as *const u8), (422 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d unexpected NULL mmio\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_save_dbg_stats\0".as_ptr()) as *const u8), (422 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d unexpected NULL mmio\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_save_dbg_stats\0".as_ptr()) as *const u8), (422 as i32));
                        }
                    }
                }
            }
            return;
        }
        match ((((prot_id) as i32)) as i128) {
            1 => '__kf_sw_1: {
                if (!(!((((*(ipa3_ctx)).aqc_ctx).dbg_stats).uc_dbg_stats_mmio).is_null())) {
                    (((*(ipa3_ctx)).aqc_ctx).dbg_stats).uc_dbg_stats_size = ((size) as u16);
                    (((*(ipa3_ctx)).aqc_ctx).dbg_stats).uc_dbg_stats_ofst = addr_offset;
                    (((*(ipa3_ctx)).aqc_ctx).dbg_stats).uc_dbg_stats_mmio = mmio;
                } else {
                    break '__lbl_unmap;
                }
                break '__kf_sw_1;
            },
            9 => '__kf_sw_1: {
                if (!(!((((*(ipa3_ctx)).rtk_ctx).dbg_stats).uc_dbg_stats_mmio).is_null())) {
                    (((*(ipa3_ctx)).rtk_ctx).dbg_stats).uc_dbg_stats_size = ((size) as u16);
                    (((*(ipa3_ctx)).rtk_ctx).dbg_stats).uc_dbg_stats_ofst = addr_offset;
                    (((*(ipa3_ctx)).rtk_ctx).dbg_stats).uc_dbg_stats_mmio = mmio;
                } else {
                    break '__lbl_unmap;
                }
                break '__kf_sw_1;
            },
            10 => '__kf_sw_1: {
                if (!(!((((*(ipa3_ctx)).ntn_ctx).dbg_stats).uc_dbg_stats_mmio).is_null())) {
                    (((*(ipa3_ctx)).ntn_ctx).dbg_stats).uc_dbg_stats_size = ((size) as u16);
                    (((*(ipa3_ctx)).ntn_ctx).dbg_stats).uc_dbg_stats_ofst = addr_offset;
                    (((*(ipa3_ctx)).ntn_ctx).dbg_stats).uc_dbg_stats_mmio = mmio;
                } else {
                    break '__lbl_unmap;
                }
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                if (!(!((((*(ipa3_ctx)).wdi2_ctx).dbg_stats).uc_dbg_stats_mmio).is_null())) {
                    (((*(ipa3_ctx)).wdi2_ctx).dbg_stats).uc_dbg_stats_size = ((size) as u16);
                    (((*(ipa3_ctx)).wdi2_ctx).dbg_stats).uc_dbg_stats_ofst = addr_offset;
                    (((*(ipa3_ctx)).wdi2_ctx).dbg_stats).uc_dbg_stats_mmio = mmio;
                } else {
                    break '__lbl_unmap;
                }
                break '__kf_sw_1;
            },
            4 => '__kf_sw_1: {
                if (!(!((((*(ipa3_ctx)).wdi3_ctx).dbg_stats).uc_dbg_stats_mmio).is_null())) {
                    (((*(ipa3_ctx)).wdi3_ctx).dbg_stats).uc_dbg_stats_size = ((size) as u16);
                    (((*(ipa3_ctx)).wdi3_ctx).dbg_stats).uc_dbg_stats_ofst = addr_offset;
                    (((*(ipa3_ctx)).wdi3_ctx).dbg_stats).uc_dbg_stats_mmio = mmio;
                } else {
                    break '__lbl_unmap;
                }
                break '__kf_sw_1;
            },
            6 => '__kf_sw_1: {
                if (!(!((((*(ipa3_ctx)).mhip_ctx).dbg_stats).uc_dbg_stats_mmio).is_null())) {
                    (((*(ipa3_ctx)).mhip_ctx).dbg_stats).uc_dbg_stats_size = ((size) as u16);
                    (((*(ipa3_ctx)).mhip_ctx).dbg_stats).uc_dbg_stats_ofst = addr_offset;
                    (((*(ipa3_ctx)).mhip_ctx).dbg_stats).uc_dbg_stats_mmio = mmio;
                } else {
                    break '__lbl_unmap;
                }
                break '__kf_sw_1;
            },
            7 => '__kf_sw_1: {
                if (!(!((((*(ipa3_ctx)).usb_ctx).dbg_stats).uc_dbg_stats_mmio).is_null())) {
                    (((*(ipa3_ctx)).usb_ctx).dbg_stats).uc_dbg_stats_size = ((size) as u16);
                    (((*(ipa3_ctx)).usb_ctx).dbg_stats).uc_dbg_stats_ofst = addr_offset;
                    (((*(ipa3_ctx)).usb_ctx).dbg_stats).uc_dbg_stats_mmio = mmio;
                } else {
                    break '__lbl_unmap;
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d unknown protocols %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_save_dbg_stats\0".as_ptr()) as *const u8), (504 as i32), ((prot_id) as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d unknown protocols %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_save_dbg_stats\0".as_ptr()) as *const u8), (504 as i32), ((prot_id) as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d unknown protocols %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_save_dbg_stats\0".as_ptr()) as *const u8), (504 as i32), ((prot_id) as i32));
                            }
                        }
                    }
                }
                break '__lbl_unmap;
            },
        }
        return;
    } // label: unmap
    iounmap(((mmio) as *mut core::ffi::c_void));
}

// source line 512
unsafe extern "C" fn ipa3_log_evt_hdlr() {
    let mut i: i32 = 0 as i32;
    '__lbl_bad_uc_top_ofst: {
        if (!((((*(ipa3_ctx)).uc_ctx).uc_event_top_ofst) != 0)) {
            ((*(ipa3_ctx)).uc_ctx).uc_event_top_ofst = core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).eventParams)) as *const u32);
            if ((((((((*(ipa3_ctx)).uc_ctx).uc_event_top_ofst) as u64)).wrapping_add((80u64)))) >= ((((((((*((*(ipa3_ctx)).ctrl)).ipa_reg_base_ofst).wrapping_add(ipahal_get_reg_n_ofst((((64 as i32)) as u32), (0 as u32))))).wrapping_add((((*(ipa3_ctx)).smem_sz) as u32)))) as u64))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d uc_top 0x%x outside SRAM\n\0".as_ptr()) as *const u8), ((b"ipa3_log_evt_hdlr\0".as_ptr()) as *const u8), (526 as i32), ((*(ipa3_ctx)).uc_ctx).uc_event_top_ofst) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d uc_top 0x%x outside SRAM\n\0".as_ptr()) as *const u8), ((b"ipa3_log_evt_hdlr\0".as_ptr()) as *const u8), (526 as i32), ((*(ipa3_ctx)).uc_ctx).uc_event_top_ofst);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d uc_top 0x%x outside SRAM\n\0".as_ptr()) as *const u8), ((b"ipa3_log_evt_hdlr\0".as_ptr()) as *const u8), (526 as i32), ((*(ipa3_ctx)).uc_ctx).uc_event_top_ofst);
                            }
                        }
                    }
                }
                break '__lbl_bad_uc_top_ofst;
            }
            ((*(ipa3_ctx)).uc_ctx).uc_event_top_mmio = ((__ioremap_prot((((((*(ipa3_ctx)).ipa_wrapper_base).wrapping_add(((*(ipa3_ctx)).uc_ctx).uc_event_top_ofst))) as u64), (80u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init })) as *mut IpaHwEventLogInfoData_t);
            if (!(!(((*(ipa3_ctx)).uc_ctx).uc_event_top_mmio).is_null())) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d fail to ioremap uc top\n\0".as_ptr()) as *const u8), ((b"ipa3_log_evt_hdlr\0".as_ptr()) as *const u8), (535 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to ioremap uc top\n\0".as_ptr()) as *const u8), ((b"ipa3_log_evt_hdlr\0".as_ptr()) as *const u8), (535 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to ioremap uc top\n\0".as_ptr()) as *const u8), ((b"ipa3_log_evt_hdlr\0".as_ptr()) as *const u8), (535 as i32));
                            }
                        }
                    }
                }
                break '__lbl_bad_uc_top_ofst;
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
                    if (((*((((&raw mut (ipa3_uc_hdlrs))) as *mut ipa3_uc_hdlrs)).wrapping_offset((i) as isize))).ipa_uc_event_log_info_hdlr).is_some() {
                        ((((*((((&raw mut (ipa3_uc_hdlrs))) as *mut ipa3_uc_hdlrs)).wrapping_offset((i) as isize))).ipa_uc_event_log_info_hdlr).unwrap_unchecked())(((*(ipa3_ctx)).uc_ctx).uc_event_top_mmio);
                    }
                }
            }
        } else {
            if ((core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).eventParams)) as *const u32)) != (((*(ipa3_ctx)).uc_ctx).uc_event_top_ofst)) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d uc top ofst changed new=%u cur=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_log_evt_hdlr\0".as_ptr()) as *const u8), (550 as i32), core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).eventParams)) as *const u32), ((*(ipa3_ctx)).uc_ctx).uc_event_top_ofst) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d uc top ofst changed new=%u cur=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_log_evt_hdlr\0".as_ptr()) as *const u8), (550 as i32), core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).eventParams)) as *const u32), ((*(ipa3_ctx)).uc_ctx).uc_event_top_ofst);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d uc top ofst changed new=%u cur=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_log_evt_hdlr\0".as_ptr()) as *const u8), (550 as i32), core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).eventParams)) as *const u32), ((*(ipa3_ctx)).uc_ctx).uc_event_top_ofst);
                            }
                        }
                    }
                }
            }
        }
        return;
    } // label: bad_uc_top_ofst
    ((*(ipa3_ctx)).uc_ctx).uc_event_top_ofst = (0 as u32);
}

// source line 560
unsafe extern "C" fn ipa3_event_ring_hdlr() {
    let mut ering_rp: u32 = 0 as u32;
    let mut offset: u32 = 0 as u32;
    let mut rp_va: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut bw_info: ipa_inform_wlan_bw = core::mem::zeroed::<ipa_inform_wlan_bw>();
    let mut e_b: *mut eventElement_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eventElement_t);
    let mut e_q: *mut eventElement_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eventElement_t);
    let mut e_h: *mut eventElement_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eventElement_t);
    let mut mul: i32 = (0 as i32);
    ering_rp = ipahal_read_reg_mn((((66 as i32)) as u32), (0 as u32), (((1 as i32)) as u32));
    offset = (((16u64)) as u32);
    ((*(ipa3_ctx)).uc_ctx).ering_rp = ering_rp;
    '__kf_loop_1: while ((((*(ipa3_ctx)).uc_ctx).ering_rp_local) != (ering_rp)) {
        rp_va = ((((((*(ipa3_ctx)).uc_ctx).event_ring).base) as *mut u8).wrapping_offset((((*(ipa3_ctx)).uc_ctx).ering_rp_local) as isize) as *mut core::ffi::c_void);
        if ((((core::ptr::read_unaligned(((&raw mut (*(((rp_va) as *mut eventElement_t))).Opcode)) as *const u8)) as i32)) == ((0 as i32))) {
            e_b = ((rp_va) as *mut eventElement_t);
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d prot(%d), index (%d) throughput (%llu)\n\0".as_ptr()) as *const u8), ((b"ipa3_event_ring_hdlr\0".as_ptr()) as *const u8), (582 as i32), ((core::ptr::read_unaligned(((&raw mut (*(e_b)).Protocol)) as *const u8)) as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(e_b)).Value)) as *mut EventParamFormat_t)).bw_param)) as *mut EventStructureBwMonitoring_t)).ThresholdIndex)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(e_b)).Value)) as *mut EventParamFormat_t)).bw_param)) as *mut EventStructureBwMonitoring_t)).throughput)) as *const u64));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d prot(%d), index (%d) throughput (%llu)\n\0".as_ptr()) as *const u8), ((b"ipa3_event_ring_hdlr\0".as_ptr()) as *const u8), (582 as i32), ((core::ptr::read_unaligned(((&raw mut (*(e_b)).Protocol)) as *const u8)) as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(e_b)).Value)) as *mut EventParamFormat_t)).bw_param)) as *mut EventStructureBwMonitoring_t)).ThresholdIndex)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(e_b)).Value)) as *mut EventParamFormat_t)).bw_param)) as *mut EventStructureBwMonitoring_t)).throughput)) as *const u64));
                        }
                    }
                }
            }
            memset((((((&raw mut (bw_info))) as *mut ipa_inform_wlan_bw)) as *mut core::ffi::c_void), (0 as i32), (16u64));
            (bw_info).index = ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(e_b)).Value)) as *mut EventParamFormat_t)).bw_param)) as *mut EventStructureBwMonitoring_t)).ThresholdIndex)) as *const u32)) as u8);
            mul = (200 as i32);
            (bw_info).throughput = ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(e_b)).Value)) as *mut EventParamFormat_t)).bw_param)) as *mut EventStructureBwMonitoring_t)).throughput)) as *const u64)).wrapping_mul(((mul) as u64)));
            if (ipa3_inform_wlan_bw((((&raw mut (bw_info))) as *mut ipa_inform_wlan_bw))) != 0 {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_event_ring_hdlr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed on index %d to wlan\n\0".as_ptr()) as *const u8), ((b"ipa3_event_ring_hdlr\0".as_ptr()) as *const u8), (592 as i32), (((bw_info).index) as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed on index %d to wlan\n\0".as_ptr()) as *const u8), ((b"ipa3_event_ring_hdlr\0".as_ptr()) as *const u8), (592 as i32), (((bw_info).index) as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed on index %d to wlan\n\0".as_ptr()) as *const u8), ((b"ipa3_event_ring_hdlr\0".as_ptr()) as *const u8), (592 as i32), (((bw_info).index) as i32));
                        }
                    }
                }
            }
        } else {
            if ((((core::ptr::read_unaligned(((&raw mut (*(((rp_va) as *mut eventElement_t))).Opcode)) as *const u8)) as i32)) == ((1 as i32))) {
                e_q = ((rp_va) as *mut eventElement_t);
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d got quota-notify %d reach(%d) usage (%llu)\n\0".as_ptr()) as *const u8), ((b"ipa3_event_ring_hdlr\0".as_ptr()) as *const u8), (599 as i32), ((core::ptr::read_unaligned(((&raw mut (*(e_q)).Protocol)) as *const u8)) as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(e_q)).Value)) as *mut EventParamFormat_t)).quota_param)) as *mut EventStructureQuotaMonitoring_t)).ThreasholdReached)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(e_q)).Value)) as *mut EventParamFormat_t)).quota_param)) as *mut EventStructureQuotaMonitoring_t)).usage)) as *const u64));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d got quota-notify %d reach(%d) usage (%llu)\n\0".as_ptr()) as *const u8), ((b"ipa3_event_ring_hdlr\0".as_ptr()) as *const u8), (599 as i32), ((core::ptr::read_unaligned(((&raw mut (*(e_q)).Protocol)) as *const u8)) as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(e_q)).Value)) as *mut EventParamFormat_t)).quota_param)) as *mut EventStructureQuotaMonitoring_t)).ThreasholdReached)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(e_q)).Value)) as *mut EventParamFormat_t)).quota_param)) as *mut EventStructureQuotaMonitoring_t)).usage)) as *const u64));
                            }
                        }
                    }
                }
                if (ipa_broadcast_wdi_quota_reach_ind((0 as u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(e_q)).Value)) as *mut EventParamFormat_t)).quota_param)) as *mut EventStructureQuotaMonitoring_t)).usage)) as *const u64))) != 0 {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_event_ring_hdlr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed on quota_reach for %d\n\0".as_ptr()) as *const u8), ((b"ipa3_event_ring_hdlr\0".as_ptr()) as *const u8), (603 as i32), ((core::ptr::read_unaligned(((&raw mut (*(e_q)).Protocol)) as *const u8)) as i32)) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed on quota_reach for %d\n\0".as_ptr()) as *const u8), ((b"ipa3_event_ring_hdlr\0".as_ptr()) as *const u8), (603 as i32), ((core::ptr::read_unaligned(((&raw mut (*(e_q)).Protocol)) as *const u8)) as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed on quota_reach for %d\n\0".as_ptr()) as *const u8), ((b"ipa3_event_ring_hdlr\0".as_ptr()) as *const u8), (603 as i32), ((core::ptr::read_unaligned(((&raw mut (*(e_q)).Protocol)) as *const u8)) as i32));
                            }
                        }
                    }
                }
            } else {
                if ((((core::ptr::read_unaligned(((&raw mut (*(((rp_va) as *mut eventElement_t))).Opcode)) as *const u8)) as i32)) == ((2 as i32))) {
                    e_h = ((rp_va) as *mut eventElement_t);
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d Bad Periph for Chan %d QTimer %u %u\n\0".as_ptr()) as *const u8), ((b"ipa3_event_ring_hdlr\0".as_ptr()) as *const u8), (610 as i32), ((EventStructureHolbMonitoring_t::__bf_get_ipaProdGsiChid((((&raw mut (*(((&raw mut (*(e_h)).Value)) as *mut EventParamFormat_t)).holb_notify_param)) as *const EventStructureHolbMonitoring_t))) as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(e_h)).Value)) as *mut EventParamFormat_t)).holb_notify_param)) as *mut EventStructureHolbMonitoring_t)).qTimerMSB)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(e_h)).Value)) as *mut EventParamFormat_t)).holb_notify_param)) as *mut EventStructureHolbMonitoring_t)).qTimerLSB)) as *const u32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Bad Periph for Chan %d QTimer %u %u\n\0".as_ptr()) as *const u8), ((b"ipa3_event_ring_hdlr\0".as_ptr()) as *const u8), (610 as i32), ((EventStructureHolbMonitoring_t::__bf_get_ipaProdGsiChid((((&raw mut (*(((&raw mut (*(e_h)).Value)) as *mut EventParamFormat_t)).holb_notify_param)) as *const EventStructureHolbMonitoring_t))) as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(e_h)).Value)) as *mut EventParamFormat_t)).holb_notify_param)) as *mut EventStructureHolbMonitoring_t)).qTimerMSB)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(e_h)).Value)) as *mut EventParamFormat_t)).holb_notify_param)) as *mut EventStructureHolbMonitoring_t)).qTimerLSB)) as *const u32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Bad Periph for Chan %d QTimer %u %u\n\0".as_ptr()) as *const u8), ((b"ipa3_event_ring_hdlr\0".as_ptr()) as *const u8), (610 as i32), ((EventStructureHolbMonitoring_t::__bf_get_ipaProdGsiChid((((&raw mut (*(((&raw mut (*(e_h)).Value)) as *mut EventParamFormat_t)).holb_notify_param)) as *const EventStructureHolbMonitoring_t))) as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(e_h)).Value)) as *mut EventParamFormat_t)).holb_notify_param)) as *mut EventStructureHolbMonitoring_t)).qTimerMSB)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(e_h)).Value)) as *mut EventParamFormat_t)).holb_notify_param)) as *mut EventStructureHolbMonitoring_t)).qTimerLSB)) as *const u32));
                                }
                            }
                        }
                    }
                    ipa3_uc_holb_event_log(((EventStructureHolbMonitoring_t::__bf_get_ipaProdGsiChid((((&raw mut (*(((&raw mut (*(e_h)).Value)) as *mut EventParamFormat_t)).holb_notify_param)) as *const EventStructureHolbMonitoring_t))) as u16), ((1 as i32)) != 0, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(e_h)).Value)) as *mut EventParamFormat_t)).holb_notify_param)) as *mut EventStructureHolbMonitoring_t)).qTimerLSB)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(e_h)).Value)) as *mut EventParamFormat_t)).holb_notify_param)) as *mut EventStructureHolbMonitoring_t)).qTimerMSB)) as *const u32));
                } else {
                    if ((((core::ptr::read_unaligned(((&raw mut (*(((rp_va) as *mut eventElement_t))).Opcode)) as *const u8)) as i32)) == ((3 as i32))) {
                        e_h = ((rp_va) as *mut eventElement_t);
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d Recovered Periph Chan %d QTimer %u %u\n\0".as_ptr()) as *const u8), ((b"ipa3_event_ring_hdlr\0".as_ptr()) as *const u8), (622 as i32), ((EventStructureHolbMonitoring_t::__bf_get_ipaProdGsiChid((((&raw mut (*(((&raw mut (*(e_h)).Value)) as *mut EventParamFormat_t)).holb_notify_param)) as *const EventStructureHolbMonitoring_t))) as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(e_h)).Value)) as *mut EventParamFormat_t)).holb_notify_param)) as *mut EventStructureHolbMonitoring_t)).qTimerMSB)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(e_h)).Value)) as *mut EventParamFormat_t)).holb_notify_param)) as *mut EventStructureHolbMonitoring_t)).qTimerLSB)) as *const u32)) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Recovered Periph Chan %d QTimer %u %u\n\0".as_ptr()) as *const u8), ((b"ipa3_event_ring_hdlr\0".as_ptr()) as *const u8), (622 as i32), ((EventStructureHolbMonitoring_t::__bf_get_ipaProdGsiChid((((&raw mut (*(((&raw mut (*(e_h)).Value)) as *mut EventParamFormat_t)).holb_notify_param)) as *const EventStructureHolbMonitoring_t))) as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(e_h)).Value)) as *mut EventParamFormat_t)).holb_notify_param)) as *mut EventStructureHolbMonitoring_t)).qTimerMSB)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(e_h)).Value)) as *mut EventParamFormat_t)).holb_notify_param)) as *mut EventStructureHolbMonitoring_t)).qTimerLSB)) as *const u32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Recovered Periph Chan %d QTimer %u %u\n\0".as_ptr()) as *const u8), ((b"ipa3_event_ring_hdlr\0".as_ptr()) as *const u8), (622 as i32), ((EventStructureHolbMonitoring_t::__bf_get_ipaProdGsiChid((((&raw mut (*(((&raw mut (*(e_h)).Value)) as *mut EventParamFormat_t)).holb_notify_param)) as *const EventStructureHolbMonitoring_t))) as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(e_h)).Value)) as *mut EventParamFormat_t)).holb_notify_param)) as *mut EventStructureHolbMonitoring_t)).qTimerMSB)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(e_h)).Value)) as *mut EventParamFormat_t)).holb_notify_param)) as *mut EventStructureHolbMonitoring_t)).qTimerLSB)) as *const u32));
                                    }
                                }
                            }
                        }
                        ipa3_uc_holb_event_log(((EventStructureHolbMonitoring_t::__bf_get_ipaProdGsiChid((((&raw mut (*(((&raw mut (*(e_h)).Value)) as *mut EventParamFormat_t)).holb_notify_param)) as *const EventStructureHolbMonitoring_t))) as u16), ((0 as i32)) != 0, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(e_h)).Value)) as *mut EventParamFormat_t)).holb_notify_param)) as *mut EventStructureHolbMonitoring_t)).qTimerLSB)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(e_h)).Value)) as *mut EventParamFormat_t)).holb_notify_param)) as *mut EventStructureHolbMonitoring_t)).qTimerMSB)) as *const u32));
                    }
                }
            }
        }
        { let __lp = ((&raw mut ((*(ipa3_ctx)).uc_ctx).ering_rp_local)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(offset); *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*(ipa3_ctx)).uc_ctx).ering_rp_local)) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = (((*(ipa3_ctx)).uc_ctx).event_ring).size; if __b == 0 { core::hint::unreachable_unchecked() } __old % __b }; *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*(ipa3_ctx)).uc_ctx).ering_wp_local)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(offset); *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*(ipa3_ctx)).uc_ctx).ering_wp_local)) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = (((*(ipa3_ctx)).uc_ctx).event_ring).size; if __b == 0 { core::hint::unreachable_unchecked() } __old % __b }; *__lp = __nv; __nv };
        ipahal_write_reg_mn((((66 as i32)) as u32), (0 as u32), (0 as u32), ((*(ipa3_ctx)).uc_ctx).ering_wp_local);
    }
}

// source line 648
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_state_check() -> i32 {
    if (!(((*(ipa3_ctx)).uc_ctx).uc_inited)) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d uC interface not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_state_check\0".as_ptr()) as *const u8), (651 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d uC interface not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_state_check\0".as_ptr()) as *const u8), (651 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d uC interface not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_state_check\0".as_ptr()) as *const u8), (651 as i32));
                    }
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (!(((*(ipa3_ctx)).uc_ctx).uc_loaded)) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d uC is not loaded\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_state_check\0".as_ptr()) as *const u8), (656 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d uC is not loaded\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_state_check\0".as_ptr()) as *const u8), (656 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d uC is not loaded\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_state_check\0".as_ptr()) as *const u8), (656 as i32));
                    }
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if ((*(ipa3_ctx)).uc_ctx).uc_failed {
        {
            { {
}
_printk(((b"\x013ipa %s:%d uC has failed its last command\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_state_check\0".as_ptr()) as *const u8), (661 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d uC has failed its last command\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_state_check\0".as_ptr()) as *const u8), (661 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d uC has failed its last command\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_state_check\0".as_ptr()) as *const u8), (661 as i32));
                    }
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 674
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_loaded_check() -> i32 {
    return ((((*(ipa3_ctx)).uc_ctx).uc_loaded) as i32);
}

// source line 685
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_holb_enabled_check() -> i32 {
    return ((((*(ipa3_ctx)).uc_ctx).uc_holb_enabled) as i32);
}

// source line 702
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_register_ready_cb(mut nb: *mut notifier_block) -> i32 {
    let mut rc: i32 = 0 as i32;
    mutex_lock((((&raw mut (uc_loaded_nb_lock))) as *mut mutex));
    rc = blocking_notifier_chain_register((((&raw mut (uc_loaded_notifier))) as *mut blocking_notifier_head), nb);
    if (((!((rc) != 0))) && ((((((*(ipa3_ctx)).uc_ctx).uc_loaded) as i32)) != 0)) {
        (((*(nb)).notifier_call).unwrap_unchecked())(nb, (0 as u64), ((ipa3_ctx) as *mut core::ffi::c_void));
    }
    mutex_unlock((((&raw mut (uc_loaded_nb_lock))) as *mut mutex));
    return rc;
}

// source line 729
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_unregister_ready_cb(mut nb: *mut notifier_block) -> i32 {
    return blocking_notifier_chain_unregister((((&raw mut (uc_loaded_notifier))) as *mut blocking_notifier_head), nb);
}

// source line 735
unsafe extern "C" fn ipa3_uc_event_handler(mut interrupt: u32, mut private_data: *mut core::ffi::c_void, mut interrupt_data: *mut core::ffi::c_void) {
    let mut evt: IpaHwErrorEventData_t = core::mem::zeroed::<IpaHwErrorEventData_t>();
    let mut feature: u8 = 0 as u8;
    { let mut __ret_warn_on: i32 = (((!((!(((private_data) != (((ipa3_ctx) as *mut core::ffi::c_void)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_uc_78();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (744 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_uc_event_handler\0".as_ptr()) as *const u8);
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d uC evt opcode=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_event_handler\0".as_ptr()) as *const u8), (747 as i32), ((core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).eventOp)) as *const u8)) as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d uC evt opcode=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_event_handler\0".as_ptr()) as *const u8), (747 as i32), ((core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).eventOp)) as *const u8)) as i32));
                }
            }
        }
    }
    feature = ((((((core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).eventOp)) as *const u8)) as i32)) >> (((5 as i32)) as u32))) as u8);
    if ((((feature) as i32)) >= ((8 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Invalid feature %u for event %u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_event_handler\0".as_ptr()) as *const u8), (754 as i32), ((feature) as i32), ((core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).eventOp)) as *const u8)) as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid feature %u for event %u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_event_handler\0".as_ptr()) as *const u8), (754 as i32), ((feature) as i32), ((core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).eventOp)) as *const u8)) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid feature %u for event %u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_event_handler\0".as_ptr()) as *const u8), (754 as i32), ((feature) as i32), ((core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).eventOp)) as *const u8)) as i32));
                    }
                }
            }
        }
        {
            let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (755 as i32);
            (log_info).r#type = (((1 as i32)) as u32);
            (log_info).id_string = ((b"ipa3_uc_event_handler\0".as_ptr()) as *const u8);
            ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        return;
    }
    if (((*((((&raw mut (ipa3_uc_hdlrs))) as *mut ipa3_uc_hdlrs)).wrapping_offset((feature) as isize))).ipa_uc_event_hdlr).is_some() {
        ((((*((((&raw mut (ipa3_uc_hdlrs))) as *mut ipa3_uc_hdlrs)).wrapping_offset((feature) as isize))).ipa_uc_event_hdlr).unwrap_unchecked())(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio);
    }
    if ((((core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).eventOp)) as *const u8)) as i32)) == ((1 as i32))) {
        IpaHwErrorEventData_t::__fld_set_raw32b((((&raw mut (evt))) as *mut IpaHwErrorEventData_t), core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).eventParams)) as *const u32));
        {
            { {
}
_printk(((b"\x013ipa %s:%d uC Error, evt errorType = %s\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_event_handler\0".as_ptr()) as *const u8), (768 as i32), ipa_hw_error_str(IpaHwErrorEventParams_t::__bf_get_errorType((((&raw mut (evt).params)) as *const IpaHwErrorEventParams_t)))) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d uC Error, evt errorType = %s\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_event_handler\0".as_ptr()) as *const u8), (768 as i32), ipa_hw_error_str(IpaHwErrorEventParams_t::__bf_get_errorType((((&raw mut (evt).params)) as *const IpaHwErrorEventParams_t))));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d uC Error, evt errorType = %s\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_event_handler\0".as_ptr()) as *const u8), (768 as i32), ipa_hw_error_str(IpaHwErrorEventParams_t::__bf_get_errorType((((&raw mut (evt).params)) as *const IpaHwErrorEventParams_t))));
                    }
                }
            }
        }
        ((*(ipa3_ctx)).uc_ctx).uc_failed = ((1 as i32)) != 0;
        ((*(ipa3_ctx)).uc_ctx).uc_error_type = IpaHwErrorEventParams_t::__bf_get_errorType((((&raw mut (evt).params)) as *const IpaHwErrorEventParams_t));
        ((*(ipa3_ctx)).uc_ctx).uc_error_timestamp = ipahal_read_reg((((13 as i32)) as u32));
        if (!((*(ipa3_ctx)).is_device_crashed)) {
            ipa_assert();
        }
    } else {
        if ((((core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).eventOp)) as *const u8)) as i32)) == ((2 as i32))) {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d uC evt log info ofst=0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_event_handler\0".as_ptr()) as *const u8), (779 as i32), core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).eventParams)) as *const u32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d uC evt log info ofst=0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_event_handler\0".as_ptr()) as *const u8), (779 as i32), core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).eventParams)) as *const u32));
                        }
                    }
                }
            }
            ipa3_log_evt_hdlr();
        } else {
            if ((((core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).eventOp)) as *const u8)) as i32)) == ((3 as i32))) {
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d uC evt log info ofst=0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_event_handler\0".as_ptr()) as *const u8), (784 as i32), core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).eventParams)) as *const u32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d uC evt log info ofst=0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_event_handler\0".as_ptr()) as *const u8), (784 as i32), core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).eventParams)) as *const u32));
                            }
                        }
                    }
                }
                ipa3_event_ring_hdlr();
            } else {
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d unsupported uC evt opcode=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_event_handler\0".as_ptr()) as *const u8), (788 as i32), ((core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).eventOp)) as *const u8)) as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d unsupported uC evt opcode=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_event_handler\0".as_ptr()) as *const u8), (788 as i32), ((core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).eventOp)) as *const u8)) as i32));
                            }
                        }
                    }
                }
            }
        }
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (790 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_uc_event_handler\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
}

// source line 794
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_panic_notifier(mut this: *mut notifier_block, mut event: u64, mut ptr: *mut core::ffi::c_void) -> i32 {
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
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d this=%pK evt=%lu ptr=%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_panic_notifier\0".as_ptr()) as *const u8), (800 as i32), this, event, ptr);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d this=%pK evt=%lu ptr=%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_panic_notifier\0".as_ptr()) as *const u8), (800 as i32), this, event, ptr);
                    }
                }
            }
        }
        result = ipa3_uc_state_check();
        if (result) != 0 {
            break '__lbl_fail;
        }
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (806 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_uc_panic_notifier\0".as_ptr()) as *const u8);
        if (ipa3_inc_client_enable_clks_no_block((((&raw mut (log_info))) as *mut ipa_active_client_logging_info))) != 0 {
            break '__lbl_fail;
        }
        core::ptr::write_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).cmdOp)) as *mut u8, (((4 as i32)) as u8));
        ((*(ipa3_ctx)).uc_ctx).pending_cmd = ((core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).cmdOp)) as *const u8)) as u32);
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        if (*(ipa3_ctx)).apply_rg10_wa {
            ipahal_write_reg_mn((((66 as i32)) as u32), (0 as u32), (((23 as i32)) as u32), (((1 as i32)) as u32));
        } else {
            ipahal_write_reg_n((((58 as i32)) as u32), (0 as u32), (((1 as i32)) as u32));
        }
        udelay((((100 as i32)) as u64));
        {
            (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
            (log_info__1).line = (826 as i32);
            (log_info__1).r#type = (((1 as i32)) as u32);
            (log_info__1).id_string = ((b"ipa3_uc_panic_notifier\0".as_ptr()) as *const u8);
            ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d err_fatal issued\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_panic_notifier\0".as_ptr()) as *const u8), (827 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d err_fatal issued\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_panic_notifier\0".as_ptr()) as *const u8), (827 as i32));
                    }
                }
            }
        }
    } // label: fail
    return (0 as i32);
    0 as i32
}

// source line 833
unsafe extern "C" fn ipa3_uc_response_hdlr(mut interrupt: u32, mut private_data: *mut core::ffi::c_void, mut interrupt_data: *mut core::ffi::c_void) {
    let mut uc_rsp: IpaHwCpuCmdCompletedResponseData_t = core::mem::zeroed::<IpaHwCpuCmdCompletedResponseData_t>();
    let mut feature: u8 = 0 as u8;
    let mut res: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    { let mut __ret_warn_on: i32 = (((!((!(((private_data) != (((ipa3_ctx) as *mut core::ffi::c_void)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_uc_79();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (843 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_uc_response_hdlr\0".as_ptr()) as *const u8);
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d uC rsp opcode=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_response_hdlr\0".as_ptr()) as *const u8), (845 as i32), ((core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).responseOp)) as *const u8)) as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d uC rsp opcode=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_response_hdlr\0".as_ptr()) as *const u8), (845 as i32), ((core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).responseOp)) as *const u8)) as i32));
                }
            }
        }
    }
    feature = ((((((core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).responseOp)) as *const u8)) as i32)) >> (((5 as i32)) as u32))) as u8);
    if ((((feature) as i32)) >= ((8 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Invalid feature %u for event %u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_response_hdlr\0".as_ptr()) as *const u8), (851 as i32), ((feature) as i32), ((core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).eventOp)) as *const u8)) as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid feature %u for event %u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_response_hdlr\0".as_ptr()) as *const u8), (851 as i32), ((feature) as i32), ((core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).eventOp)) as *const u8)) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid feature %u for event %u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_response_hdlr\0".as_ptr()) as *const u8), (851 as i32), ((feature) as i32), ((core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).eventOp)) as *const u8)) as i32));
                    }
                }
            }
        }
        {
            let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (852 as i32);
            (log_info).r#type = (((1 as i32)) as u32);
            (log_info).id_string = ((b"ipa3_uc_response_hdlr\0".as_ptr()) as *const u8);
            ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        return;
    }
    if (((*((((&raw mut (ipa3_uc_hdlrs))) as *mut ipa3_uc_hdlrs)).wrapping_offset((feature) as isize))).ipa3_uc_response_hdlr).is_some() {
        res = ((((*((((&raw mut (ipa3_uc_hdlrs))) as *mut ipa3_uc_hdlrs)).wrapping_offset((feature) as isize))).ipa3_uc_response_hdlr).unwrap_unchecked())(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio, (((&raw mut ((*(ipa3_ctx)).uc_ctx).uc_status)) as *mut u32));
        if ((res) == ((0 as i32))) {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d feature %d specific response handler\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_response_hdlr\0".as_ptr()) as *const u8), (863 as i32), ((feature) as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d feature %d specific response handler\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_response_hdlr\0".as_ptr()) as *const u8), (863 as i32), ((feature) as i32));
                        }
                    }
                }
            }
            complete_all((((&raw mut ((*(ipa3_ctx)).uc_ctx).uc_completion)) as *mut completion));
            {
                let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
                (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
                (log_info).line = (865 as i32);
                (log_info).r#type = (((1 as i32)) as u32);
                (log_info).id_string = ((b"ipa3_uc_response_hdlr\0".as_ptr()) as *const u8);
                ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
            }
            return;
        }
    }
    if ((((core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).responseOp)) as *const u8)) as i32)) == ((1 as i32))) {
        if ((*(ipa3_ctx)).uc_ctx).uc_loaded {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d uC resp op INIT_COMPLETED is unexpected\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_response_hdlr\0".as_ptr()) as *const u8), (875 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d uC resp op INIT_COMPLETED is unexpected\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_response_hdlr\0".as_ptr()) as *const u8), (875 as i32));
                        }
                    }
                }
            }
            {
                let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
                (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
                (log_info).line = (876 as i32);
                (log_info).r#type = (((1 as i32)) as u32);
                (log_info).id_string = ((b"ipa3_uc_response_hdlr\0".as_ptr()) as *const u8);
                ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
            }
            return;
        }
        mutex_lock((((&raw mut (uc_loaded_nb_lock))) as *mut mutex));
        ((*(ipa3_ctx)).uc_ctx).uc_loaded = ((1 as i32)) != 0;
        if ((*(ipa3_ctx)).uc_ctx).ipa_use_uc_holb_monitor {
            queue_work(ipa_uc_holb_wq, (((&raw mut (ipa3_holb_enabled_work))) as *mut work_struct));
        }
        blocking_notifier_call_chain((((&raw mut (uc_loaded_notifier))) as *mut blocking_notifier_head), (((1 as i32)) as u64), ((ipa3_ctx) as *mut core::ffi::c_void));
        mutex_unlock((((&raw mut (uc_loaded_nb_lock))) as *mut mutex));
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPA uC loaded\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_response_hdlr\0".as_ptr()) as *const u8), (892 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPA uC loaded\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_response_hdlr\0".as_ptr()) as *const u8), (892 as i32));
                    }
                }
            }
        }
        ipa3_proxy_clk_unvote();
        ipa_pc_qmp_enable();
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
                if (((*((((&raw mut (ipa3_uc_hdlrs))) as *mut ipa3_uc_hdlrs)).wrapping_offset((i) as isize))).ipa_uc_loaded_hdlr).is_some() {
                    ((((*((((&raw mut (ipa3_uc_hdlrs))) as *mut ipa3_uc_hdlrs)).wrapping_offset((i) as isize))).ipa_uc_loaded_hdlr).unwrap_unchecked())();
                }
            }
        }
    } else {
        if ((((core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).responseOp)) as *const u8)) as i32)) == ((2 as i32))) {
            IpaHwCpuCmdCompletedResponseData_t::__fld_set_raw32b((((&raw mut (uc_rsp))) as *mut IpaHwCpuCmdCompletedResponseData_t), core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).responseParams)) as *const u32));
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d uC cmd response opcode=%u status=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_response_hdlr\0".as_ptr()) as *const u8), (915 as i32), ((IpaHwCpuCmdCompletedResponseParams_t::__bf_get_originalCmdOp((((&raw mut (uc_rsp).params)) as *const IpaHwCpuCmdCompletedResponseParams_t))) as i32), ((IpaHwCpuCmdCompletedResponseParams_t::__bf_get_status((((&raw mut (uc_rsp).params)) as *const IpaHwCpuCmdCompletedResponseParams_t))) as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d uC cmd response opcode=%u status=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_response_hdlr\0".as_ptr()) as *const u8), (915 as i32), ((IpaHwCpuCmdCompletedResponseParams_t::__bf_get_originalCmdOp((((&raw mut (uc_rsp).params)) as *const IpaHwCpuCmdCompletedResponseParams_t))) as i32), ((IpaHwCpuCmdCompletedResponseParams_t::__bf_get_status((((&raw mut (uc_rsp).params)) as *const IpaHwCpuCmdCompletedResponseParams_t))) as i32));
                        }
                    }
                }
            }
            if ((IpaHwCpuCmdCompletedResponseParams_t::__bf_get_originalCmdOp((((&raw mut (uc_rsp).params)) as *const IpaHwCpuCmdCompletedResponseParams_t))) == (((*(ipa3_ctx)).uc_ctx).pending_cmd)) {
                ((*(ipa3_ctx)).uc_ctx).uc_status = IpaHwCpuCmdCompletedResponseParams_t::__bf_get_status((((&raw mut (uc_rsp).params)) as *const IpaHwCpuCmdCompletedResponseParams_t));
                if ((((IpaHwCpuCmdCompletedResponseParams_t::__bf_get_originalCmdOp((((&raw mut (uc_rsp).params)) as *const IpaHwCpuCmdCompletedResponseParams_t))) as i32)) == ((197 as i32))) {
                    ipa3_uc_save_dbg_stats(IpaHwCpuCmdCompletedResponseParams_t::__bf_get_responseData((((&raw mut (uc_rsp).params)) as *const IpaHwCpuCmdCompletedResponseParams_t)));
                }
                complete_all((((&raw mut ((*(ipa3_ctx)).uc_ctx).uc_completion)) as *mut completion));
            } else {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Expected cmd=%u rcvd cmd=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_response_hdlr\0".as_ptr()) as *const u8), (927 as i32), ((*(ipa3_ctx)).uc_ctx).pending_cmd, ((IpaHwCpuCmdCompletedResponseParams_t::__bf_get_originalCmdOp((((&raw mut (uc_rsp).params)) as *const IpaHwCpuCmdCompletedResponseParams_t))) as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Expected cmd=%u rcvd cmd=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_response_hdlr\0".as_ptr()) as *const u8), (927 as i32), ((*(ipa3_ctx)).uc_ctx).pending_cmd, ((IpaHwCpuCmdCompletedResponseParams_t::__bf_get_originalCmdOp((((&raw mut (uc_rsp).params)) as *const IpaHwCpuCmdCompletedResponseParams_t))) as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Expected cmd=%u rcvd cmd=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_response_hdlr\0".as_ptr()) as *const u8), (927 as i32), ((*(ipa3_ctx)).uc_ctx).pending_cmd, ((IpaHwCpuCmdCompletedResponseParams_t::__bf_get_originalCmdOp((((&raw mut (uc_rsp).params)) as *const IpaHwCpuCmdCompletedResponseParams_t))) as i32));
                            }
                        }
                    }
                }
            }
        } else {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Unsupported uC rsp opcode = %u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_response_hdlr\0".as_ptr()) as *const u8), (931 as i32), ((core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).responseOp)) as *const u8)) as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Unsupported uC rsp opcode = %u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_response_hdlr\0".as_ptr()) as *const u8), (931 as i32), ((core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).responseOp)) as *const u8)) as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Unsupported uC rsp opcode = %u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_response_hdlr\0".as_ptr()) as *const u8), (931 as i32), ((core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).responseOp)) as *const u8)) as i32));
                        }
                    }
                }
            }
        }
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (933 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_uc_response_hdlr\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
}

// source line 937
unsafe extern "C" fn ipa3_uc_wigig_misc_int_handler(mut interrupt: u32, mut private_data: *mut core::ffi::c_void, mut interrupt_data: *mut core::ffi::c_void) {
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_uc_wigig_misc_int_handler\0".as_ptr()) as *const u8), (941 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_uc_wigig_misc_int_handler\0".as_ptr()) as *const u8), (941 as i32));
                }
            }
        }
    }
    { let mut __ret_warn_on: i32 = (((!((!(((private_data) != (((ipa3_ctx) as *mut core::ffi::c_void)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_uc_80();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    if (((*(ipa3_ctx)).uc_wigig_ctx).misc_notify_cb).is_some() {
        ((((*(ipa3_ctx)).uc_wigig_ctx).misc_notify_cb).unwrap_unchecked())(((*(ipa3_ctx)).uc_wigig_ctx).r#priv);
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_wigig_misc_int_handler\0".as_ptr()) as *const u8), (949 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_wigig_misc_int_handler\0".as_ptr()) as *const u8), (949 as i32));
                }
            }
        }
    }
}

// source line 952
unsafe extern "C" fn ipa3_uc_send_cmd_64b_param(mut cmd_lo: u32, mut cmd_hi: u32, mut opcode: u32, mut expected_status: u32, mut polling_mode: bool, mut timeout_jiffies: u64) -> i32 {
    let mut index: i32 = 0 as i32;
    let mut uc_rsp: IpaHwCpuCmdCompletedResponseData_t = core::mem::zeroed::<IpaHwCpuCmdCompletedResponseData_t>();
    let mut flags: u64 = 0 as u64;
    let mut retries: i32 = 0 as i32;
    let mut uc_error_type: u32 = 0 as u32;
    let mut uc_sram_ptr: *mut IpaHwSharedMemCommonMapping_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut IpaHwSharedMemCommonMapping_t);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                flags = (0 as u64);
                retries = (0 as i32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: send_cmd_lock
            1 => {
                {
                    if (*(ipa3_ctx)).apply_rg10_wa {
                        {
                            (1 as i32);
                            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*(ipa3_ctx)).uc_ctx).uc_spinlock)) as *mut spinlock)));
                        }
                        {
                        }
                        {
                        }
                    } else {
                        mutex_lock((((&raw mut ((*(ipa3_ctx)).uc_ctx).uc_lock)) as *mut mutex));
                    }
                }
                if (ipa3_uc_state_check()) != 0 {
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d uC send command aborted\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_cmd_64b_param\0".as_ptr()) as *const u8), (965 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d uC send command aborted\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_cmd_64b_param\0".as_ptr()) as *const u8), (965 as i32));
                                }
                            }
                        }
                    }
                    {
                        if (*(ipa3_ctx)).apply_rg10_wa {
                            spin_unlock_irqrestore((((&raw mut ((*(ipa3_ctx)).uc_ctx).uc_spinlock)) as *mut spinlock), flags);
                        } else {
                            mutex_unlock((((&raw mut ((*(ipa3_ctx)).uc_ctx).uc_lock)) as *mut mutex));
                        }
                    }
                    return ((9 as i32)).wrapping_neg();
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: send_cmd
            2 => {
                if (*(ipa3_ctx)).apply_rg10_wa {
                    if (!(polling_mode)) {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Overriding mode to polling mode\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_cmd_64b_param\0".as_ptr()) as *const u8), (972 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Overriding mode to polling mode\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_cmd_64b_param\0".as_ptr()) as *const u8), (972 as i32));
                                }
                            }
                        }
                    }
                    polling_mode = ((1 as i32)) != 0;
                } else {
                    init_completion((((&raw mut ((*(ipa3_ctx)).uc_ctx).uc_completion)) as *mut completion));
                }
                core::ptr::write_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).cmdParams)) as *mut u32, cmd_lo);
                core::ptr::write_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).cmdParams_hi)) as *mut u32, cmd_hi);
                core::ptr::write_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).cmdOp)) as *mut u8, ((opcode) as u8));
                ((*(ipa3_ctx)).uc_ctx).pending_cmd = opcode;
                core::ptr::write_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).responseOp)) as *mut u8, (0 as u8));
                core::ptr::write_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).responseParams)) as *mut u32, (0 as u32));
                ((*(ipa3_ctx)).uc_ctx).uc_status = (0 as u32);
                {
                    {
                    }
                    core::arch::asm!("dsb st", options(nostack));
                }
                if (*(ipa3_ctx)).apply_rg10_wa {
                    ipahal_write_reg_mn((((66 as i32)) as u32), (0 as u32), (((23 as i32)) as u32), (((1 as i32)) as u32));
                } else {
                    ipahal_write_reg_n((((58 as i32)) as u32), (0 as u32), (((1 as i32)) as u32));
                }
                if polling_mode {
                    uc_sram_ptr = ((*(ipa3_ctx)).uc_ctx).uc_sram_mmio;
                    {
                        index = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
                            if !(((index) < ((10000 as i32)))) { break '__kf_loop_1; }
                            if ((((core::ptr::read_unaligned(((&raw mut (*(uc_sram_ptr)).responseOp)) as *const u8)) as i32)) == ((2 as i32))) {
                                IpaHwCpuCmdCompletedResponseData_t::__fld_set_raw32b((((&raw mut (uc_rsp))) as *mut IpaHwCpuCmdCompletedResponseData_t), core::ptr::read_unaligned(((&raw mut (*(uc_sram_ptr)).responseParams)) as *const u32));
                                if ((IpaHwCpuCmdCompletedResponseParams_t::__bf_get_originalCmdOp((((&raw mut (uc_rsp).params)) as *const IpaHwCpuCmdCompletedResponseParams_t))) == (((*(ipa3_ctx)).uc_ctx).pending_cmd)) {
                                    ((*(ipa3_ctx)).uc_ctx).uc_status = IpaHwCpuCmdCompletedResponseParams_t::__bf_get_status((((&raw mut (uc_rsp).params)) as *const IpaHwCpuCmdCompletedResponseParams_t));
                                    break '__kf_loop_1;
                                }
                            }
                            if (*(ipa3_ctx)).apply_rg10_wa {
                                udelay((((100 as i32)) as u64));
                            } else {
                                usleep_range((((100 as i32)) as u64), (((100 as i32)) as u64));
                            }
                        }
                    }
                    if ((index) == ((10000 as i32))) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d uC max polling retries reached\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_cmd_64b_param\0".as_ptr()) as *const u8), (1018 as i32)) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d uC max polling retries reached\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_cmd_64b_param\0".as_ptr()) as *const u8), (1018 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d uC max polling retries reached\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_cmd_64b_param\0".as_ptr()) as *const u8), (1018 as i32));
                                    }
                                }
                            }
                        }
                        if ((*(ipa3_ctx)).uc_ctx).uc_failed {
                            uc_error_type = ((*(ipa3_ctx)).uc_ctx).uc_error_type;
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d uC reported on Error, errorType = %s\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_cmd_64b_param\0".as_ptr()) as *const u8), (1022 as i32), ipa_hw_error_str(uc_error_type)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d uC reported on Error, errorType = %s\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_cmd_64b_param\0".as_ptr()) as *const u8), (1022 as i32), ipa_hw_error_str(uc_error_type));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d uC reported on Error, errorType = %s\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_cmd_64b_param\0".as_ptr()) as *const u8), (1022 as i32), ipa_hw_error_str(uc_error_type));
                                        }
                                    }
                                }
                            }
                        }
                        {
                            if (*(ipa3_ctx)).apply_rg10_wa {
                                spin_unlock_irqrestore((((&raw mut ((*(ipa3_ctx)).uc_ctx).uc_spinlock)) as *mut spinlock), flags);
                            } else {
                                mutex_unlock((((&raw mut ((*(ipa3_ctx)).uc_ctx).uc_lock)) as *mut mutex));
                            }
                        }
                        ipa_assert();
                    }
                } else {
                    if ((wait_for_completion_timeout((((&raw mut ((*(ipa3_ctx)).uc_ctx).uc_completion)) as *mut completion), timeout_jiffies)) == ((0 as u64))) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d uC timed out\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_cmd_64b_param\0".as_ptr()) as *const u8), (1031 as i32)) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d uC timed out\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_cmd_64b_param\0".as_ptr()) as *const u8), (1031 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d uC timed out\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_cmd_64b_param\0".as_ptr()) as *const u8), (1031 as i32));
                                    }
                                }
                            }
                        }
                        if ((*(ipa3_ctx)).uc_ctx).uc_failed {
                            uc_error_type = ((*(ipa3_ctx)).uc_ctx).uc_error_type;
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d uC reported on Error, errorType = %s\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_cmd_64b_param\0".as_ptr()) as *const u8), (1035 as i32), ipa_hw_error_str(uc_error_type)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d uC reported on Error, errorType = %s\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_cmd_64b_param\0".as_ptr()) as *const u8), (1035 as i32), ipa_hw_error_str(uc_error_type));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d uC reported on Error, errorType = %s\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_cmd_64b_param\0".as_ptr()) as *const u8), (1035 as i32), ipa_hw_error_str(uc_error_type));
                                        }
                                    }
                                }
                            }
                        }
                        {
                            if (*(ipa3_ctx)).apply_rg10_wa {
                                spin_unlock_irqrestore((((&raw mut ((*(ipa3_ctx)).uc_ctx).uc_spinlock)) as *mut spinlock), flags);
                            } else {
                                mutex_unlock((((&raw mut ((*(ipa3_ctx)).uc_ctx).uc_lock)) as *mut mutex));
                            }
                        }
                        ipa_assert();
                    }
                }
                if ((((*(ipa3_ctx)).uc_ctx).uc_status) != (expected_status)) {
                    if ((((((((((*(ipa3_ctx)).uc_ctx).uc_status) == ((((7 as i32)) as u32)))) || (((((*(ipa3_ctx)).uc_ctx).uc_status) == ((((6 as i32)) as u32)))))) || (((((*(ipa3_ctx)).uc_ctx).uc_status) == ((((9 as i32)) as u32)))))) || (((((*(ipa3_ctx)).uc_ctx).uc_status) == ((((10 as i32)) as u32))))) {
                        { let __old = retries; let __nv = (__old).wrapping_add(1); retries = __nv; __old };
                        if ((retries) == ((10 as i32))) {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d Failed after %d tries\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_cmd_64b_param\0".as_ptr()) as *const u8), (1054 as i32), retries) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed after %d tries\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_cmd_64b_param\0".as_ptr()) as *const u8), (1054 as i32), retries);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed after %d tries\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_cmd_64b_param\0".as_ptr()) as *const u8), (1054 as i32), retries);
                                        }
                                    }
                                }
                            }
                            {
                                if (*(ipa3_ctx)).apply_rg10_wa {
                                    spin_unlock_irqrestore((((&raw mut ((*(ipa3_ctx)).uc_ctx).uc_spinlock)) as *mut spinlock), flags);
                                } else {
                                    mutex_unlock((((&raw mut ((*(ipa3_ctx)).uc_ctx).uc_lock)) as *mut mutex));
                                }
                            }
                            ipa_assert();
                        }
                        {
                            if (*(ipa3_ctx)).apply_rg10_wa {
                                spin_unlock_irqrestore((((&raw mut ((*(ipa3_ctx)).uc_ctx).uc_spinlock)) as *mut spinlock), flags);
                            } else {
                                mutex_unlock((((&raw mut ((*(ipa3_ctx)).uc_ctx).uc_lock)) as *mut mutex));
                            }
                        }
                        if ((((*(ipa3_ctx)).uc_ctx).uc_status) == ((((7 as i32)) as u32))) {
                            ipa3_inject_dma_task_for_gsi();
                        }
                        usleep_range((((1000 as i32)) as u64), (((2000 as i32)) as u64));
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                    if ((((*(ipa3_ctx)).uc_ctx).uc_status) == ((((8 as i32)) as u32))) {
                        { let __old = retries; let __nv = (__old).wrapping_add(1); retries = __nv; __old };
                        if ((retries) >= ((15 as i32))) {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d Failed after %d tries\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_cmd_64b_param\0".as_ptr()) as *const u8), (1073 as i32), retries) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed after %d tries\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_cmd_64b_param\0".as_ptr()) as *const u8), (1073 as i32), retries);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed after %d tries\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_cmd_64b_param\0".as_ptr()) as *const u8), (1073 as i32), retries);
                                        }
                                    }
                                }
                            }
                            {
                                if (*(ipa3_ctx)).apply_rg10_wa {
                                    spin_unlock_irqrestore((((&raw mut ((*(ipa3_ctx)).uc_ctx).uc_spinlock)) as *mut spinlock), flags);
                                } else {
                                    mutex_unlock((((&raw mut ((*(ipa3_ctx)).uc_ctx).uc_lock)) as *mut mutex));
                                }
                            }
                            return ((14 as i32)).wrapping_neg();
                        }
                        if (*(ipa3_ctx)).apply_rg10_wa {
                            udelay((((1500 as i32)) as u64));
                        } else {
                            usleep_range((((1000 as i32)) as u64), (((2000 as i32)) as u64));
                        }
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d uC cmd(%u): Received status %u, Expected status %u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_cmd_64b_param\0".as_ptr()) as *const u8), (1089 as i32), opcode, ((*(ipa3_ctx)).uc_ctx).uc_status, expected_status) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d uC cmd(%u): Received status %u, Expected status %u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_cmd_64b_param\0".as_ptr()) as *const u8), (1089 as i32), opcode, ((*(ipa3_ctx)).uc_ctx).uc_status, expected_status);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d uC cmd(%u): Received status %u, Expected status %u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_cmd_64b_param\0".as_ptr()) as *const u8), (1089 as i32), opcode, ((*(ipa3_ctx)).uc_ctx).uc_status, expected_status);
                                }
                            }
                        }
                    }
                    {
                        if (*(ipa3_ctx)).apply_rg10_wa {
                            spin_unlock_irqrestore((((&raw mut ((*(ipa3_ctx)).uc_ctx).uc_spinlock)) as *mut spinlock), flags);
                        } else {
                            mutex_unlock((((&raw mut ((*(ipa3_ctx)).uc_ctx).uc_lock)) as *mut mutex));
                        }
                    }
                    return ((14 as i32)).wrapping_neg();
                }
                {
                    if (*(ipa3_ctx)).apply_rg10_wa {
                        spin_unlock_irqrestore((((&raw mut ((*(ipa3_ctx)).uc_ctx).uc_spinlock)) as *mut spinlock), flags);
                    } else {
                        mutex_unlock((((&raw mut ((*(ipa3_ctx)).uc_ctx).uc_lock)) as *mut mutex));
                    }
                }
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d uC cmd %u send succeeded\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_cmd_64b_param\0".as_ptr()) as *const u8), (1096 as i32), opcode);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d uC cmd %u send succeeded\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_cmd_64b_param\0".as_ptr()) as *const u8), (1096 as i32), opcode);
                            }
                        }
                    }
                }
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 1106
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_interface_init() -> i32 {
    let mut result: i32 = 0 as i32;
    let mut phys_addr: u64 = 0 as u64;
    let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_remap_fail: {
        '__lbl_irq_fail0: {
            '__lbl_irq_fail1: {
                '__lbl_irq_fail2: {
                    '__lbl_irq_fail3: {
                        if ((*(ipa3_ctx)).uc_ctx).uc_inited {
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d uC interface already initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_interface_init\0".as_ptr()) as *const u8), (1112 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d uC interface already initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_interface_init\0".as_ptr()) as *const u8), (1112 as i32));
                                        }
                                    }
                                }
                            }
                            return (0 as i32);
                        }
                        {
                            __mutex_init((((&raw mut ((*(ipa3_ctx)).uc_ctx).uc_lock)) as *mut mutex), ((b"&ipa3_ctx->uc_ctx.uc_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                        }
                        {
                            __mutex_init((((&raw mut (((*(ipa3_ctx)).uc_ctx).holb_monitor).uc_holb_lock)) as *mut mutex), ((b"&ipa3_ctx->uc_ctx.holb_monitor.uc_holb_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
                        }
                        {
                            spinlock_check((((&raw mut ((*(ipa3_ctx)).uc_ctx).uc_spinlock)) as *mut spinlock));
                            (*((((&raw mut ((*(ipa3_ctx)).uc_ctx).uc_spinlock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                        }
                        phys_addr = (((((((((*(ipa3_ctx)).ipa_wrapper_base).wrapping_add((*((*(ipa3_ctx)).ctrl)).ipa_reg_base_ofst))).wrapping_add(ipahal_get_reg_n_ofst((((64 as i32)) as u32), (0 as u32))))).wrapping_add((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).uc_ofst))) as u64);
                        ((*(ipa3_ctx)).uc_ctx).uc_sram_mmio = ((__ioremap_prot(phys_addr, (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).uc_size) as u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init })) as *mut IpaHwSharedMemCommonMapping_t);
                        if (!(!(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio).is_null())) {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d Fail to ioremap IPA uC SRAM\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_interface_init\0".as_ptr()) as *const u8), (1127 as i32)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Fail to ioremap IPA uC SRAM\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_interface_init\0".as_ptr()) as *const u8), (1127 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Fail to ioremap IPA uC SRAM\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_interface_init\0".as_ptr()) as *const u8), (1127 as i32));
                                        }
                                    }
                                }
                            }
                            result = ((12 as i32)).wrapping_neg();
                            break '__lbl_remap_fail;
                        }
                        if (!((*(ipa3_ctx)).apply_rg10_wa)) {
                            result = ipa_add_interrupt_handler((((1 as i32)) as u32), Some(ipa3_uc_event_handler), ((1 as i32)) != 0, ((ipa3_ctx) as *mut core::ffi::c_void));
                            if (result) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d Fail to register for UC_IRQ0 event interrupt\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_interface_init\0".as_ptr()) as *const u8), (1137 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Fail to register for UC_IRQ0 event interrupt\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_interface_init\0".as_ptr()) as *const u8), (1137 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Fail to register for UC_IRQ0 event interrupt\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_interface_init\0".as_ptr()) as *const u8), (1137 as i32));
                                            }
                                        }
                                    }
                                }
                                result = ((14 as i32)).wrapping_neg();
                                break '__lbl_irq_fail0;
                            }
                            result = ipa_add_interrupt_handler((((2 as i32)) as u32), Some(ipa3_uc_response_hdlr), ((1 as i32)) != 0, ((ipa3_ctx) as *mut core::ffi::c_void));
                            if (result) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d fail to register for UC_IRQ1 rsp interrupt\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_interface_init\0".as_ptr()) as *const u8), (1146 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to register for UC_IRQ1 rsp interrupt\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_interface_init\0".as_ptr()) as *const u8), (1146 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to register for UC_IRQ1 rsp interrupt\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_interface_init\0".as_ptr()) as *const u8), (1146 as i32));
                                            }
                                        }
                                    }
                                }
                                result = ((14 as i32)).wrapping_neg();
                                break '__lbl_irq_fail1;
                            }
                            result = ipa_add_interrupt_handler((((3 as i32)) as u32), Some(ipa3_uc_wigig_misc_int_handler), ((1 as i32)) != 0, ((ipa3_ctx) as *mut core::ffi::c_void));
                            if (result) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d fail to register for UC_IRQ2 wigig misc interrupt\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_interface_init\0".as_ptr()) as *const u8), (1155 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to register for UC_IRQ2 wigig misc interrupt\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_interface_init\0".as_ptr()) as *const u8), (1155 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to register for UC_IRQ2 wigig misc interrupt\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_interface_init\0".as_ptr()) as *const u8), (1155 as i32));
                                            }
                                        }
                                    }
                                }
                                result = ((14 as i32)).wrapping_neg();
                                break '__lbl_irq_fail2;
                            }
                            if ((*(ipa3_ctx)).uc_ctx).ipa_use_uc_holb_monitor {
                                ipa_uc_holb_wq = { { let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_workqueue_noprof(((b"ipa_uc_holb_wq\0".as_ptr()) as *const u8), (((74 as i32)) as u32), (1 as i32));
    {
    }
} else {
    _res = alloc_workqueue_noprof(((b"ipa_uc_holb_wq\0".as_ptr()) as *const u8), (((74 as i32)) as u32), (1 as i32));
}
_res } };
                                if (!(!(ipa_uc_holb_wq).is_null())) {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d Failed to create ipa_uc_holb_wq\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_interface_init\0".as_ptr()) as *const u8), (1165 as i32)) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to create ipa_uc_holb_wq\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_interface_init\0".as_ptr()) as *const u8), (1165 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to create ipa_uc_holb_wq\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_interface_init\0".as_ptr()) as *const u8), (1165 as i32));
                                                }
                                            }
                                        }
                                    }
                                    result = ((14 as i32)).wrapping_neg();
                                    break '__lbl_irq_fail3;
                                }
                            }
                        }
                        ((*(ipa3_ctx)).uc_ctx).uc_inited = ((1 as i32)) != 0;
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPA uC interface is initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_interface_init\0".as_ptr()) as *const u8), (1174 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPA uC interface is initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_interface_init\0".as_ptr()) as *const u8), (1174 as i32));
                                    }
                                }
                            }
                        }
                        return (0 as i32);
                    } // label: irq_fail3
                    ipa3_remove_interrupt_handler((((3 as i32)) as u32));
                } // label: irq_fail2
                ipa3_remove_interrupt_handler((((2 as i32)) as u32));
            } // label: irq_fail1
            ipa3_remove_interrupt_handler((((1 as i32)) as u32));
        } // label: irq_fail0
        iounmap(((((*(ipa3_ctx)).uc_ctx).uc_sram_mmio) as *mut core::ffi::c_void));
    } // label: remap_fail
    return result;
    0 as i32
}

// source line 1200
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_load_notify() {
    let mut i: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    if (!((*(ipa3_ctx)).apply_rg10_wa)) {
        return;
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (1208 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_uc_load_notify\0".as_ptr()) as *const u8);
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    ((*(ipa3_ctx)).uc_ctx).uc_loaded = ((1 as i32)) != 0;
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPA uC loaded\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_load_notify\0".as_ptr()) as *const u8), (1210 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPA uC loaded\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_load_notify\0".as_ptr()) as *const u8), (1210 as i32));
                }
            }
        }
    }
    ipa3_proxy_clk_unvote();
    ipa3_init_interrupts();
    result = ipa_add_interrupt_handler((((1 as i32)) as u32), Some(ipa3_uc_event_handler), ((1 as i32)) != 0, ((ipa3_ctx) as *mut core::ffi::c_void));
    if (result) != 0 {
        { {
}
_printk(((b"\x013ipa %s:%d Fail to register for UC_IRQ0 rsp interrupt.\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_load_notify\0".as_ptr()) as *const u8), (1220 as i32)) };
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Fail to register for UC_IRQ0 rsp interrupt.\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_load_notify\0".as_ptr()) as *const u8), (1220 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Fail to register for UC_IRQ0 rsp interrupt.\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_load_notify\0".as_ptr()) as *const u8), (1220 as i32));
                }
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (ipa3_uc_hdlrs))) as *mut ipa3_uc_hdlrs)).wrapping_offset((i) as isize))).ipa_uc_loaded_hdlr).is_some() {
                ((((*((((&raw mut (ipa3_uc_hdlrs))) as *mut ipa3_uc_hdlrs)).wrapping_offset((i) as isize))).ipa_uc_loaded_hdlr).unwrap_unchecked())();
            }
        }
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (1226 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_uc_load_notify\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
}

// source line 1230
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_interface_destroy() {
    if ((*(ipa3_ctx)).uc_ctx).uc_inited {
        ipa3_remove_interrupt_handler((((3 as i32)) as u32));
        ipa3_remove_interrupt_handler((((2 as i32)) as u32));
        ipa3_remove_interrupt_handler((((1 as i32)) as u32));
        iounmap(((((*(ipa3_ctx)).uc_ctx).uc_sram_mmio) as *mut core::ffi::c_void));
        ((*(ipa3_ctx)).uc_ctx).uc_inited = ((0 as i32)) != 0;
    }
}

// source line 1259
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_send_cmd(mut cmd: u32, mut opcode: u32, mut expected_status: u32, mut polling_mode: bool, mut timeout_jiffies: u64) -> i32 {
    return ipa3_uc_send_cmd_64b_param(cmd, (0 as u32), opcode, expected_status, polling_mode, timeout_jiffies);
}

// source line 1274
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_register_handlers(mut feature: u32, mut hdlrs: *mut ipa3_uc_hdlrs) {
    let mut flags: u64 = (0 as u64);
    if (((((0 as u32)) > (feature))) || ((((((8 as i32)) as u32)) <= (feature)))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Feature %u is invalid, not registering hdlrs\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_register_handlers\0".as_ptr()) as *const u8), (1281 as i32), feature) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Feature %u is invalid, not registering hdlrs\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_register_handlers\0".as_ptr()) as *const u8), (1281 as i32), feature);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Feature %u is invalid, not registering hdlrs\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_register_handlers\0".as_ptr()) as *const u8), (1281 as i32), feature);
                    }
                }
            }
        }
        return;
    }
    {
        if (*(ipa3_ctx)).apply_rg10_wa {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*(ipa3_ctx)).uc_ctx).uc_spinlock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        } else {
            mutex_lock((((&raw mut ((*(ipa3_ctx)).uc_ctx).uc_lock)) as *mut mutex));
        }
    }
    (*((((&raw mut (ipa3_uc_hdlrs))) as *mut ipa3_uc_hdlrs)).wrapping_offset((feature) as isize)) = (*(hdlrs));
    {
        if (*(ipa3_ctx)).apply_rg10_wa {
            spin_unlock_irqrestore((((&raw mut ((*(ipa3_ctx)).uc_ctx).uc_spinlock)) as *mut spinlock), flags);
        } else {
            mutex_unlock((((&raw mut ((*(ipa3_ctx)).uc_ctx).uc_lock)) as *mut mutex));
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d uC handlers registered for feature %u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_register_handlers\0".as_ptr()) as *const u8), (1289 as i32), feature);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d uC handlers registered for feature %u\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_register_handlers\0".as_ptr()) as *const u8), (1289 as i32), feature);
                }
            }
        }
    }
}

// source line 1292
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_is_gsi_channel_empty(mut ipa_client: u32) -> i32 {
    let mut gsi_ep_info: *const ipa_gsi_ep_config = (core::ptr::null_mut::<core::ffi::c_void>() as *const ipa_gsi_ep_config);
    let mut cmd: IpaHwChkChEmptyCmdData_t = core::mem::zeroed::<IpaHwChkChEmptyCmdData_t>();
    let mut ret: i32 = 0 as i32;
    gsi_ep_info = ipa_get_gsi_ep_info(ipa_client);
    if (!(!(gsi_ep_info).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Failed getting GSI EP info for client=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_is_gsi_channel_empty\0".as_ptr()) as *const u8), (1301 as i32), ipa_client) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed getting GSI EP info for client=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_is_gsi_channel_empty\0".as_ptr()) as *const u8), (1301 as i32), ipa_client);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed getting GSI EP info for client=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_is_gsi_channel_empty\0".as_ptr()) as *const u8), (1301 as i32), ipa_client);
                    }
                }
            }
        }
        return (0 as i32);
    }
    if (ipa3_uc_state_check()) != 0 {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d uC cannot be used to validate ch emptiness clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_is_gsi_channel_empty\0".as_ptr()) as *const u8), (1307 as i32), ipa_client);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d uC cannot be used to validate ch emptiness clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_is_gsi_channel_empty\0".as_ptr()) as *const u8), (1307 as i32), ipa_client);
                    }
                }
            }
        }
        return (0 as i32);
    }
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (cmd).params)) as *mut IpaHwChkChEmptyCmdParams_t)).ee_n)) as *mut u8, (((*(gsi_ep_info)).ee) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (cmd).params)) as *mut IpaHwChkChEmptyCmdParams_t)).vir_ch_id)) as *mut u8, (((*(gsi_ep_info)).ipa_gsi_chan_num) as u8));
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d uC emptiness check for IPA GSI Channel %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_is_gsi_channel_empty\0".as_ptr()) as *const u8), (1315 as i32), (*(gsi_ep_info)).ipa_gsi_chan_num);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d uC emptiness check for IPA GSI Channel %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_is_gsi_channel_empty\0".as_ptr()) as *const u8), (1315 as i32), (*(gsi_ep_info)).ipa_gsi_chan_num);
                }
            }
        }
    }
    ret = ipa3_uc_send_cmd(IpaHwChkChEmptyCmdData_t::__fld_get_raw32b((((&raw mut (cmd))) as *const IpaHwChkChEmptyCmdData_t)), (((10 as i32)) as u32), (0 as u32), ((0 as i32)) != 0, (((3000 as i32)) as u64));
    return ret;
}

// source line 1328
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_enable_holb_monitor(mut polling_period: u32) -> i32 {
    let mut cmd: IpaEnableHolbMonitorCmdData_t = core::mem::zeroed::<IpaEnableHolbMonitorCmdData_t>();
    let mut ret: i32 = 0 as i32;
    core::ptr::write_unaligned(((&raw mut (*((IpaEnableHolbMonitorCmdData_t::__fld_ptr_params((((&raw mut (cmd))) as *mut IpaEnableHolbMonitorCmdData_t))) as *mut IpaEnableHolbMonitorParams_t)).holbMonitorPollingPeriod)) as *mut u32, polling_period);
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Sending uc CMD ENABLE_HOLB_MONITOR with polling_period (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_enable_holb_monitor\0".as_ptr()) as *const u8), (1336 as i32), polling_period);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Sending uc CMD ENABLE_HOLB_MONITOR with polling_period (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_enable_holb_monitor\0".as_ptr()) as *const u8), (1336 as i32), polling_period);
                }
            }
        }
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (1338 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_uc_enable_holb_monitor\0".as_ptr()) as *const u8);
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    ret = ipa3_uc_send_cmd(IpaEnableHolbMonitorCmdData_t::__fld_get_raw32b((((&raw mut (cmd))) as *const IpaEnableHolbMonitorCmdData_t)), (((17 as i32)) as u32), (0 as u32), ((0 as i32)) != 0, (((3000 as i32)) as u64));
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (1341 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_uc_enable_holb_monitor\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    return ret;
}

// source line 1351
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_add_holb_monitor(mut gsi_ch: u16, mut action_mask: u32, mut max_stuck_cnt: u32, mut ee: u8) -> i32 {
    let mut cmd: IpaAddHolbMonitorCmdData_t = core::mem::zeroed::<IpaAddHolbMonitorCmdData_t>();
    let mut ret: i32 = 0 as i32;
    IpaAddHolbMonitorParams_t::__bf_set_ipaProdGsiChid((((&raw mut (cmd).params)) as *mut IpaAddHolbMonitorParams_t), ((gsi_ch) as u32));
    IpaAddHolbMonitorParams_t::__bf_set_EE((((&raw mut (cmd).params)) as *mut IpaAddHolbMonitorParams_t), ((ee) as u32));
    IpaAddHolbMonitorParams_t::__bf_set_holbActionMask((((&raw mut (cmd).params)) as *mut IpaAddHolbMonitorParams_t), action_mask);
    IpaAddHolbMonitorParams_t::__bf_set_maxStuckSampleCnt((((&raw mut (cmd).params)) as *mut IpaAddHolbMonitorParams_t), max_stuck_cnt);
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Sending uc CMD ADD_HOLB_MONITOR\0".as_ptr()) as *const u8), ((b"ipa3_uc_add_holb_monitor\0".as_ptr()) as *const u8), (1362 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Sending uc CMD ADD_HOLB_MONITOR\0".as_ptr()) as *const u8), ((b"ipa3_uc_add_holb_monitor\0".as_ptr()) as *const u8), (1362 as i32));
                }
            }
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d CMD params gsi_chid (%d), mask (%d), max_stuck_cnt (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_add_holb_monitor\0".as_ptr()) as *const u8), (1364 as i32), ((gsi_ch) as i32), action_mask, max_stuck_cnt);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d CMD params gsi_chid (%d), mask (%d), max_stuck_cnt (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_add_holb_monitor\0".as_ptr()) as *const u8), (1364 as i32), ((gsi_ch) as i32), action_mask, max_stuck_cnt);
                }
            }
        }
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (1366 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_uc_add_holb_monitor\0".as_ptr()) as *const u8);
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    ret = ipa3_uc_send_cmd(IpaAddHolbMonitorCmdData_t::__fld_get_raw32b((((&raw mut (cmd))) as *const IpaAddHolbMonitorCmdData_t)), (((18 as i32)) as u32), (0 as u32), ((0 as i32)) != 0, (((3000 as i32)) as u64));
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (1369 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_uc_add_holb_monitor\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    return ret;
}

// source line 1380
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_del_holb_monitor(mut gsi_ch: u16, mut ee: u8) -> i32 {
    let mut cmd: IpaDelHolbMonitorCmdData_t = core::mem::zeroed::<IpaDelHolbMonitorCmdData_t>();
    let mut ret: i32 = 0 as i32;
    IpaDelHolbMonitorParams_t::__bf_set_ipaProdGsiChid((((&raw mut (cmd).params)) as *mut IpaDelHolbMonitorParams_t), ((gsi_ch) as u32));
    IpaDelHolbMonitorParams_t::__bf_set_EE((((&raw mut (cmd).params)) as *mut IpaDelHolbMonitorParams_t), ((ee) as u32));
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Sending uc IPA_CPU_2_HW_CMD_DEL_HOLB_MONITOR for gsi_ch %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_del_holb_monitor\0".as_ptr()) as *const u8), (1389 as i32), ((gsi_ch) as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Sending uc IPA_CPU_2_HW_CMD_DEL_HOLB_MONITOR for gsi_ch %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_del_holb_monitor\0".as_ptr()) as *const u8), (1389 as i32), ((gsi_ch) as i32));
                }
            }
        }
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (1391 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_uc_del_holb_monitor\0".as_ptr()) as *const u8);
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    ret = ipa3_uc_send_cmd(IpaDelHolbMonitorCmdData_t::__fld_get_raw32b((((&raw mut (cmd))) as *const IpaDelHolbMonitorCmdData_t)), (((19 as i32)) as u32), (0 as u32), ((0 as i32)) != 0, (((3000 as i32)) as u64));
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (1394 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_uc_del_holb_monitor\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    return ret;
}

// source line 1404
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_disable_holb_monitor() -> i32 {
    let mut ret: i32 = 0 as i32;
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Sending uc IPA_CPU_2_HW_CMD_DISABLE_HOLB_MONITOR\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_disable_holb_monitor\0".as_ptr()) as *const u8), (1408 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Sending uc IPA_CPU_2_HW_CMD_DISABLE_HOLB_MONITOR\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_disable_holb_monitor\0".as_ptr()) as *const u8), (1408 as i32));
                }
            }
        }
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (1410 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_uc_disable_holb_monitor\0".as_ptr()) as *const u8);
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    ret = ipa3_uc_send_cmd((0 as u32), (((20 as i32)) as u32), (0 as u32), ((0 as i32)) != 0, (((3000 as i32)) as u64));
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (1413 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_uc_disable_holb_monitor\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    return ret;
}

// source line 1428
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_notify_clk_state(mut enabled: bool) -> i32 {
    let mut opcode: u32 = 0 as u32;
    if (((*(ipa3_ctx)).ipa_hw_type) > ((((14 as i32)) as u32))) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d not supported past IPA v4.0\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_notify_clk_state\0".as_ptr()) as *const u8), (1433 as i32));
                }
            }
        }
        return (0 as i32);
    }
    if (ipa3_uc_state_check()) != 0 {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d uC interface will not notify the UC on clock state\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_notify_clk_state\0".as_ptr()) as *const u8), (1442 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d uC interface will not notify the UC on clock state\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_notify_clk_state\0".as_ptr()) as *const u8), (1442 as i32));
                    }
                }
            }
        }
        return (0 as i32);
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d uC clock %s notification\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_notify_clk_state\0".as_ptr()) as *const u8), (1446 as i32), (if (((enabled) as i32)) != 0 { ((b"UNGATE\0".as_ptr()) as *mut u8) } else { ((b"GATE\0".as_ptr()) as *mut u8) }));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d uC clock %s notification\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_notify_clk_state\0".as_ptr()) as *const u8), (1446 as i32), (if (((enabled) as i32)) != 0 { ((b"UNGATE\0".as_ptr()) as *mut u8) } else { ((b"GATE\0".as_ptr()) as *mut u8) }));
                }
            }
        }
    }
    opcode = (((if (((enabled) as i32)) != 0 { (6 as i32) } else { (5 as i32) })) as u32);
    return ipa3_uc_send_cmd((0 as u32), opcode, (0 as u32), ((1 as i32)) != 0, (0 as u64));
}

// source line 1460
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_update_hw_flags(mut flags: u32) -> i32 {
    let mut cmd: IpaHwUpdateFlagsCmdData_t = core::mem::zeroed::<IpaHwUpdateFlagsCmdData_t>();
    memset((((((&raw mut (cmd))) as *mut IpaHwUpdateFlagsCmdData_t)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    ((cmd).params).newFlags = flags;
    return ipa3_uc_send_cmd((cmd).raw32b, (((1 as i32)) as u32), (0 as u32), ((0 as i32)) != 0, (((300 as i32)) as u64));
}

// source line 1480
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_rg10_write_reg(mut reg: u32, mut n: u32, mut val: u32) {
    let mut ret: i32 = 0 as i32;
    let mut paddr: u32 = 0 as u32;
    if (!((*(ipa3_ctx)).apply_rg10_wa)) {
        ipahal_write_reg_n(reg, n, val);
        return;
    }
    paddr = (((*(ipa3_ctx)).ipa_wrapper_base).wrapping_add((*((*(ipa3_ctx)).ctrl)).ipa_reg_base_ofst));
    { let __old = paddr; let __nv = __old.wrapping_add(ipahal_get_reg_n_ofst(reg, n)); paddr = __nv; __nv };
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Sending uC cmd to reg write: addr=0x%x val=0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_rg10_write_reg\0".as_ptr()) as *const u8), (1494 as i32), paddr, val);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Sending uC cmd to reg write: addr=0x%x val=0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_rg10_write_reg\0".as_ptr()) as *const u8), (1494 as i32), paddr, val);
                }
            }
        }
    }
    ret = ipa3_uc_send_cmd_64b_param(paddr, val, (((9 as i32)) as u32), (0 as u32), ((1 as i32)) != 0, (0 as u64));
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d failed to send cmd to uC for reg write\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_rg10_write_reg\0".as_ptr()) as *const u8), (1498 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to send cmd to uC for reg write\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_rg10_write_reg\0".as_ptr()) as *const u8), (1498 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to send cmd to uC for reg write\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_rg10_write_reg\0".as_ptr()) as *const u8), (1498 as i32));
                    }
                }
            }
        }
        {
            __kabi_asm_ipam_ipa_uc_81();
            {
                {
                }
                core::hint::unreachable_unchecked();
            }
        }
    }
}

// source line 1513
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_memcpy(mut dest: u64, mut src: u64, mut len: i32) -> i32 {
    let mut res: i32 = 0 as i32;
    let mut mem: ipa_mem_buffer = core::mem::zeroed::<ipa_mem_buffer>();
    let mut cmd: *mut IpaHwMemCopyData_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut IpaHwMemCopyData_t);
    '__lbl_free_coherent: {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d dest 0x%pa src 0x%pa len %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_memcpy\0".as_ptr()) as *const u8), (1519 as i32), (((&raw mut (dest))) as *mut u64), (((&raw mut (src))) as *mut u64), len);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d dest 0x%pa src 0x%pa len %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_memcpy\0".as_ptr()) as *const u8), (1519 as i32), (((&raw mut (dest))) as *mut u64), (((&raw mut (src))) as *mut u64), len);
                    }
                }
            }
        }
        (mem).size = (((16u64)) as u32);
        (mem).base = dma_alloc_coherent((*(ipa3_ctx)).pdev, (((mem).size) as u64), (((&raw mut (mem).phys_base)) as *mut u64), (3264 as u32));
        if (!(!((mem).base).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to alloc DMA buff of size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_memcpy\0".as_ptr()) as *const u8), (1524 as i32), (mem).size) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to alloc DMA buff of size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_memcpy\0".as_ptr()) as *const u8), (1524 as i32), (mem).size);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to alloc DMA buff of size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_memcpy\0".as_ptr()) as *const u8), (1524 as i32), (mem).size);
                        }
                    }
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        cmd = (((mem).base) as *mut IpaHwMemCopyData_t);
        memset(((cmd) as *mut core::ffi::c_void), (0 as i32), (16u64));
        (*(cmd)).destination_addr = ((dest) as u32);
        (*(cmd)).dest_buffer_size = ((len) as u32);
        (*(cmd)).source_addr = ((src) as u32);
        (*(cmd)).source_buffer_size = ((len) as u32);
        res = ipa3_uc_send_cmd((((mem).phys_base) as u32), (((7 as i32)) as u32), (0 as u32), ((1 as i32)) != 0, (((3000 as i32)) as u64));
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d ipa3_uc_send_cmd failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_memcpy\0".as_ptr()) as *const u8), (1536 as i32), res) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa3_uc_send_cmd failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_memcpy\0".as_ptr()) as *const u8), (1536 as i32), res);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa3_uc_send_cmd failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_memcpy\0".as_ptr()) as *const u8), (1536 as i32), res);
                        }
                    }
                }
            }
            break '__lbl_free_coherent;
        }
        res = (0 as i32);
    } // label: free_coherent
    dma_free_coherent((*(ipa3_ctx)).pdev, (((mem).size) as u64), (mem).base, (mem).phys_base);
    return res;
    0 as i32
}

// source line 1546
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_send_remote_ipa_info(mut remote_addr: u32, mut mbox_n: u32) -> i32 {
    let mut res: i32 = 0 as i32;
    let mut cmd: ipa_mem_buffer = core::mem::zeroed::<ipa_mem_buffer>();
    let mut uc_info: *mut IpaHwDbAddrInfo_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut IpaHwDbAddrInfo_t);
    '__lbl_free_coherent: {
        (cmd).size = (((8u64)) as u32);
        (cmd).base = dma_alloc_coherent((*(ipa3_ctx)).uc_pdev, (((cmd).size) as u64), (((&raw mut (cmd).phys_base)) as *mut u64), (3264 as u32));
        if (((cmd).base) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
            return ((12 as i32)).wrapping_neg();
        }
        uc_info = (((cmd).base) as *mut IpaHwDbAddrInfo_t);
        core::ptr::write_unaligned(((&raw mut (*(uc_info)).remoteIPAAddr)) as *mut u32, remote_addr);
        core::ptr::write_unaligned(((&raw mut (*(uc_info)).mboxN)) as *mut u32, mbox_n);
        res = ipa3_uc_send_cmd((((cmd).phys_base) as u32), (((11 as i32)) as u32), (0 as u32), ((0 as i32)) != 0, (((3000 as i32)) as u64));
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to map 0x%x to mbox %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_remote_ipa_info\0".as_ptr()) as *const u8), (1569 as i32), core::ptr::read_unaligned(((&raw mut (*(uc_info)).remoteIPAAddr)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(uc_info)).mboxN)) as *const u32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to map 0x%x to mbox %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_remote_ipa_info\0".as_ptr()) as *const u8), (1569 as i32), core::ptr::read_unaligned(((&raw mut (*(uc_info)).remoteIPAAddr)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(uc_info)).mboxN)) as *const u32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to map 0x%x to mbox %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_remote_ipa_info\0".as_ptr()) as *const u8), (1569 as i32), core::ptr::read_unaligned(((&raw mut (*(uc_info)).remoteIPAAddr)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(uc_info)).mboxN)) as *const u32));
                        }
                    }
                }
            }
            break '__lbl_free_coherent;
        }
        res = (0 as i32);
    } // label: free_coherent
    dma_free_coherent((*(ipa3_ctx)).uc_pdev, (((cmd).size) as u64), (cmd).base, (cmd).phys_base);
    return res;
    0 as i32
}

// source line 1579
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_debug_stats_alloc(mut cmdinfo: IpaHwOffloadStatsAllocCmdData_t) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut cmd: ipa_mem_buffer = core::mem::zeroed::<ipa_mem_buffer>();
    let mut command: u32 = 0 as u32;
    let mut cmd_data: *mut IpaHwOffloadStatsAllocCmdData_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut IpaHwOffloadStatsAllocCmdData_t);
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_cleanup: {
        (cmd).size = (((14u64)) as u32);
        (cmd).base = dma_alloc_coherent((*(ipa3_ctx)).uc_pdev, (((cmd).size) as u64), (((&raw mut (cmd).phys_base)) as *mut u64), (3264 as u32));
        if (((cmd).base) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
            result = ((12 as i32)).wrapping_neg();
            return result;
        }
        cmd_data = (((cmd).base) as *mut IpaHwOffloadStatsAllocCmdData_t);
        memcpy(((cmd_data) as *mut core::ffi::c_void), (((((&raw mut (cmdinfo))) as *mut IpaHwOffloadStatsAllocCmdData_t)) as *const core::ffi::c_void), (14u64));
        command = (((197 as i32)) as u32);
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (1599 as i32);
            (log_info).r#type = (((1 as i32)) as u32);
            (log_info).id_string = ((b"ipa3_uc_debug_stats_alloc\0".as_ptr()) as *const u8);
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        result = ipa3_uc_send_cmd((((cmd).phys_base) as u32), command, (((192 as i32)) as u32), ((0 as i32)) != 0, (((6000 as i32)) as u64));
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to alloc offload stats\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_debug_stats_alloc\0".as_ptr()) as *const u8), (1606 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to alloc offload stats\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_debug_stats_alloc\0".as_ptr()) as *const u8), (1606 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to alloc offload stats\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_debug_stats_alloc\0".as_ptr()) as *const u8), (1606 as i32));
                        }
                    }
                }
            }
            break '__lbl_cleanup;
        }
        result = (0 as i32);
    } // label: cleanup
    dma_free_coherent((*(ipa3_ctx)).uc_pdev, (((cmd).size) as u64), (cmd).base, (cmd).phys_base);
    {
        (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
        (log_info__1).line = (1614 as i32);
        (log_info__1).r#type = (((1 as i32)) as u32);
        (log_info__1).id_string = ((b"ipa3_uc_debug_stats_alloc\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_debug_stats_alloc\0".as_ptr()) as *const u8), (1615 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_debug_stats_alloc\0".as_ptr()) as *const u8), (1615 as i32));
                }
            }
        }
    }
    return result;
    0 as i32
}

// source line 1619
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_debug_stats_dealloc(mut prot_id: u32) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut command: u32 = 0 as u32;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_cleanup: {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d protocol %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_debug_stats_dealloc\0".as_ptr()) as *const u8), (1624 as i32), prot_id);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d protocol %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_debug_stats_dealloc\0".as_ptr()) as *const u8), (1624 as i32), prot_id);
                    }
                }
            }
        }
        command = (((198 as i32)) as u32);
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (1627 as i32);
            (log_info).r#type = (((1 as i32)) as u32);
            (log_info).id_string = ((b"ipa3_uc_debug_stats_dealloc\0".as_ptr()) as *const u8);
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        result = ipa3_uc_send_cmd(prot_id, command, (((192 as i32)) as u32), ((0 as i32)) != 0, (((3000 as i32)) as u64));
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to dealloc offload stats\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_debug_stats_dealloc\0".as_ptr()) as *const u8), (1635 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to dealloc offload stats\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_debug_stats_dealloc\0".as_ptr()) as *const u8), (1635 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to dealloc offload stats\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_debug_stats_dealloc\0".as_ptr()) as *const u8), (1635 as i32));
                        }
                    }
                }
            }
            break '__lbl_cleanup;
        }
        match ((prot_id) as i128) {
            1 => '__kf_sw_1: {
                iounmap((((((*(ipa3_ctx)).aqc_ctx).dbg_stats).uc_dbg_stats_mmio) as *mut core::ffi::c_void));
                (((*(ipa3_ctx)).aqc_ctx).dbg_stats).uc_dbg_stats_mmio = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                break '__kf_sw_1;
            },
            9 => '__kf_sw_1: {
                iounmap((((((*(ipa3_ctx)).rtk_ctx).dbg_stats).uc_dbg_stats_mmio) as *mut core::ffi::c_void));
                (((*(ipa3_ctx)).rtk_ctx).dbg_stats).uc_dbg_stats_mmio = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                break '__kf_sw_1;
            },
            10 => '__kf_sw_1: {
                iounmap((((((*(ipa3_ctx)).ntn_ctx).dbg_stats).uc_dbg_stats_mmio) as *mut core::ffi::c_void));
                (((*(ipa3_ctx)).ntn_ctx).dbg_stats).uc_dbg_stats_mmio = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                iounmap((((((*(ipa3_ctx)).wdi2_ctx).dbg_stats).uc_dbg_stats_mmio) as *mut core::ffi::c_void));
                (((*(ipa3_ctx)).wdi2_ctx).dbg_stats).uc_dbg_stats_mmio = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                break '__kf_sw_1;
            },
            4 => '__kf_sw_1: {
                iounmap((((((*(ipa3_ctx)).wdi3_ctx).dbg_stats).uc_dbg_stats_mmio) as *mut core::ffi::c_void));
                (((*(ipa3_ctx)).wdi3_ctx).dbg_stats).uc_dbg_stats_mmio = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d unknown protocols %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_debug_stats_dealloc\0".as_ptr()) as *const u8), (1660 as i32), prot_id) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d unknown protocols %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_debug_stats_dealloc\0".as_ptr()) as *const u8), (1660 as i32), prot_id);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d unknown protocols %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_debug_stats_dealloc\0".as_ptr()) as *const u8), (1660 as i32), prot_id);
                            }
                        }
                    }
                }
            },
        }
        result = (0 as i32);
    } // label: cleanup
    {
        (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
        (log_info__1).line = (1664 as i32);
        (log_info__1).r#type = (((1 as i32)) as u32);
        (log_info__1).id_string = ((b"ipa3_uc_debug_stats_dealloc\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_debug_stats_dealloc\0".as_ptr()) as *const u8), (1665 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_debug_stats_dealloc\0".as_ptr()) as *const u8), (1665 as i32));
                }
            }
        }
    }
    return result;
    0 as i32
}

// source line 1669
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_setup_event_ring() -> i32 {
    let mut res: i32 = 0 as i32;
    let mut cmd: ipa_mem_buffer = core::mem::zeroed::<ipa_mem_buffer>();
    let mut ring: *mut ipa_mem_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_mem_buffer);
    let mut ring_info: *mut IpaSetupEventRingCmdData_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut IpaSetupEventRingCmdData_t);
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_free_cmd: {
        res = (0 as i32);
        ring = (((&raw mut ((*(ipa3_ctx)).uc_ctx).event_ring)) as *mut ipa_mem_buffer);
        (*(ring)).size = (((160 as u64)) as u32);
        (*(ring)).base = dma_alloc_coherent((*(ipa3_ctx)).uc_pdev, (((*(ring)).size) as u64), (((&raw mut (*(ring)).phys_base)) as *mut u64), (3264 as u32));
        if (((*(ring)).base) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
            return ((12 as i32)).wrapping_neg();
        }
        (cmd).size = (((24u64)) as u32);
        (cmd).base = dma_alloc_coherent((*(ipa3_ctx)).uc_pdev, (((cmd).size) as u64), (((&raw mut (cmd).phys_base)) as *mut u64), (3264 as u32));
        if (((cmd).base) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
            dma_free_coherent((*(ipa3_ctx)).uc_pdev, (((*(ring)).size) as u64), (*(ring)).base, (*(ring)).phys_base);
            return ((12 as i32)).wrapping_neg();
        }
        ring_info = (((cmd).base) as *mut IpaSetupEventRingCmdData_t);
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(ring_info)).event)) as *mut IpaSetupEventRingCmdParams_t)).ring_base_pa)) as *mut u32, (((((*(ring)).phys_base) & ((((4294967295 as u32)) as u64)))) as u32));
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(ring_info)).event)) as *mut IpaSetupEventRingCmdParams_t)).ring_base_pa_hi)) as *mut u32, (((((((*(ring)).phys_base) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32))) as u32));
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(ring_info)).event)) as *mut IpaSetupEventRingCmdParams_t)).ring_size)) as *mut u32, (((10 as i32)) as u32));
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (1698 as i32);
            (log_info).r#type = (((1 as i32)) as u32);
            (log_info).id_string = ((b"ipa3_uc_setup_event_ring\0".as_ptr()) as *const u8);
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        res = ipa3_uc_send_cmd((((cmd).phys_base) as u32), (((12 as i32)) as u32), (0 as u32), ((0 as i32)) != 0, (((3000 as i32)) as u64));
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d  faile to setup event ring 0x%x 0x%x, size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_setup_event_ring\0".as_ptr()) as *const u8), (1708 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(ring_info)).event)) as *mut IpaSetupEventRingCmdParams_t)).ring_base_pa)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(ring_info)).event)) as *mut IpaSetupEventRingCmdParams_t)).ring_base_pa_hi)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(ring_info)).event)) as *mut IpaSetupEventRingCmdParams_t)).ring_size)) as *const u32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d  faile to setup event ring 0x%x 0x%x, size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_setup_event_ring\0".as_ptr()) as *const u8), (1708 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(ring_info)).event)) as *mut IpaSetupEventRingCmdParams_t)).ring_base_pa)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(ring_info)).event)) as *mut IpaSetupEventRingCmdParams_t)).ring_base_pa_hi)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(ring_info)).event)) as *mut IpaSetupEventRingCmdParams_t)).ring_size)) as *const u32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d  faile to setup event ring 0x%x 0x%x, size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_setup_event_ring\0".as_ptr()) as *const u8), (1708 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(ring_info)).event)) as *mut IpaSetupEventRingCmdParams_t)).ring_base_pa)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(ring_info)).event)) as *mut IpaSetupEventRingCmdParams_t)).ring_base_pa_hi)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(ring_info)).event)) as *mut IpaSetupEventRingCmdParams_t)).ring_size)) as *const u32));
                        }
                    }
                }
            }
            break '__lbl_free_cmd;
        }
        ((*(ipa3_ctx)).uc_ctx).uc_event_ring_valid = ((1 as i32)) != 0;
        ((*(ipa3_ctx)).uc_ctx).ering_rp_local = (0 as u32);
        ((*(ipa3_ctx)).uc_ctx).ering_wp_local = (((((((*(ring)).size) as u64)).wrapping_sub((16u64)))) as u32);
        ipahal_write_reg_mn((((66 as i32)) as u32), (0 as u32), (((1 as i32)) as u32), (0 as u32));
        ipahal_write_reg_mn((((66 as i32)) as u32), (0 as u32), (0 as u32), ((*(ipa3_ctx)).uc_ctx).ering_wp_local);
        ((*(ipa3_ctx)).uc_ctx).ering_wp = ((*(ipa3_ctx)).uc_ctx).ering_wp_local;
        ((*(ipa3_ctx)).uc_ctx).ering_rp = (0 as u32);
    } // label: free_cmd
    dma_free_coherent((*(ipa3_ctx)).uc_pdev, (((cmd).size) as u64), (cmd).base, (cmd).phys_base);
    {
        (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
        (log_info__1).line = (1729 as i32);
        (log_info__1).r#type = (((1 as i32)) as u32);
        (log_info__1).id_string = ((b"ipa3_uc_setup_event_ring\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
    }
    return res;
    0 as i32
}

// source line 1733
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_quota_monitor(mut quota: u64) -> i32 {
    let mut ind: i32 = 0 as i32;
    let mut res: i32 = 0 as i32;
    let mut cmd: ipa_mem_buffer = core::mem::zeroed::<ipa_mem_buffer>();
    let mut quota_info: *mut IpaQuotaMonitoring_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut IpaQuotaMonitoring_t);
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_free_cmd: {
        res = (0 as i32);
        if (!(((*(ipa3_ctx)).fnr_info).valid)) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fnr_info not valid!\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_quota_monitor\0".as_ptr()) as *const u8), (1740 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fnr_info not valid!\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_quota_monitor\0".as_ptr()) as *const u8), (1740 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fnr_info not valid!\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_quota_monitor\0".as_ptr()) as *const u8), (1740 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        (cmd).size = (((30u64)) as u32);
        (cmd).base = dma_alloc_coherent((*(ipa3_ctx)).uc_pdev, (((cmd).size) as u64), (((&raw mut (cmd).phys_base)) as *mut u64), (3264 as u32));
        if (((cmd).base) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
            return ((12 as i32)).wrapping_neg();
        }
        quota_info = (((cmd).base) as *mut IpaQuotaMonitoring_t);
        core::ptr::write_unaligned(((&raw mut (*(quota_info)).protocol)) as *mut u32, (((4 as i32)) as u32));
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(quota_info)).params)) as *mut IpaQuotaMonitoringParams_t)).WdiQM)) as *mut IpaWdiQuotaMonitoringParams_t)).Quota)) as *mut u64, quota);
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(((&raw mut (*(quota_info)).params)) as *mut IpaQuotaMonitoringParams_t)).WdiQM)) as *mut IpaWdiQuotaMonitoringParams_t)).info)) as *mut IpaCommonMonitoringParams_t)).Num)) as *mut u8, (((4 as i32)) as u8));
        ind = ((((((*(ipa3_ctx)).fnr_info).hw_counter_offset) as i32)).wrapping_sub((1 as i32)));
        (*((((&raw mut (*(((&raw mut (*(((&raw mut (*(((&raw mut (*(quota_info)).params)) as *mut IpaQuotaMonitoringParams_t)).WdiQM)) as *mut IpaWdiQuotaMonitoringParams_t)).info)) as *mut IpaCommonMonitoringParams_t)).Offset)) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = (((((((((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_fnr_ofst) as u64)).wrapping_add((((16u64)).wrapping_mul(((ind) as u64)))))).wrapping_add((((8 as i32)) as u64)))) as u16);
        ind = ((((((((*(ipa3_ctx)).fnr_info).hw_counter_offset) as i32)).wrapping_add((2 as i32)))).wrapping_sub((1 as i32)));
        (*((((&raw mut (*(((&raw mut (*(((&raw mut (*(((&raw mut (*(quota_info)).params)) as *mut IpaQuotaMonitoringParams_t)).WdiQM)) as *mut IpaWdiQuotaMonitoringParams_t)).info)) as *mut IpaCommonMonitoringParams_t)).Offset)) as *mut u16)).wrapping_offset(((1 as i32)) as isize)) = (((((((((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_fnr_ofst) as u64)).wrapping_add((((16u64)).wrapping_mul(((ind) as u64)))))).wrapping_add((((8 as i32)) as u64)))) as u16);
        ind = ((((((*(ipa3_ctx)).fnr_info).sw_counter_offset) as i32)).wrapping_sub((1 as i32)));
        (*((((&raw mut (*(((&raw mut (*(((&raw mut (*(((&raw mut (*(quota_info)).params)) as *mut IpaQuotaMonitoringParams_t)).WdiQM)) as *mut IpaWdiQuotaMonitoringParams_t)).info)) as *mut IpaCommonMonitoringParams_t)).Offset)) as *mut u16)).wrapping_offset(((2 as i32)) as isize)) = (((((((((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_fnr_ofst) as u64)).wrapping_add((((16u64)).wrapping_mul(((ind) as u64)))))).wrapping_add((((8 as i32)) as u64)))) as u16);
        ind = ((((((((*(ipa3_ctx)).fnr_info).sw_counter_offset) as i32)).wrapping_add((2 as i32)))).wrapping_sub((1 as i32)));
        (*((((&raw mut (*(((&raw mut (*(((&raw mut (*(((&raw mut (*(quota_info)).params)) as *mut IpaQuotaMonitoringParams_t)).WdiQM)) as *mut IpaWdiQuotaMonitoringParams_t)).info)) as *mut IpaCommonMonitoringParams_t)).Offset)) as *mut u16)).wrapping_offset(((3 as i32)) as isize)) = (((((((((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_fnr_ofst) as u64)).wrapping_add((((16u64)).wrapping_mul(((ind) as u64)))))).wrapping_add((((8 as i32)) as u64)))) as u16);
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(((&raw mut (*(quota_info)).params)) as *mut IpaQuotaMonitoringParams_t)).WdiQM)) as *mut IpaWdiQuotaMonitoringParams_t)).info)) as *mut IpaCommonMonitoringParams_t)).Interval)) as *mut u8, (((5 as i32)) as u8));
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (1777 as i32);
            (log_info).r#type = (((1 as i32)) as u32);
            (log_info).id_string = ((b"ipa3_uc_quota_monitor\0".as_ptr()) as *const u8);
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        res = ipa3_uc_send_cmd((((cmd).phys_base) as u32), (((199 as i32)) as u32), (((192 as i32)) as u32), ((0 as i32)) != 0, (((3000 as i32)) as u64));
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d  faile to set quota %llu, number offset %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_quota_monitor\0".as_ptr()) as *const u8), (1786 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(quota_info)).params)) as *mut IpaQuotaMonitoringParams_t)).WdiQM)) as *mut IpaWdiQuotaMonitoringParams_t)).Quota)) as *const u64), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(((&raw mut (*(quota_info)).params)) as *mut IpaQuotaMonitoringParams_t)).WdiQM)) as *mut IpaWdiQuotaMonitoringParams_t)).info)) as *mut IpaCommonMonitoringParams_t)).Num)) as *const u8)) as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d  faile to set quota %llu, number offset %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_quota_monitor\0".as_ptr()) as *const u8), (1786 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(quota_info)).params)) as *mut IpaQuotaMonitoringParams_t)).WdiQM)) as *mut IpaWdiQuotaMonitoringParams_t)).Quota)) as *const u64), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(((&raw mut (*(quota_info)).params)) as *mut IpaQuotaMonitoringParams_t)).WdiQM)) as *mut IpaWdiQuotaMonitoringParams_t)).info)) as *mut IpaCommonMonitoringParams_t)).Num)) as *const u8)) as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d  faile to set quota %llu, number offset %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_quota_monitor\0".as_ptr()) as *const u8), (1786 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(quota_info)).params)) as *mut IpaQuotaMonitoringParams_t)).WdiQM)) as *mut IpaWdiQuotaMonitoringParams_t)).Quota)) as *const u64), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(((&raw mut (*(quota_info)).params)) as *mut IpaQuotaMonitoringParams_t)).WdiQM)) as *mut IpaWdiQuotaMonitoringParams_t)).info)) as *mut IpaCommonMonitoringParams_t)).Num)) as *const u8)) as i32));
                        }
                    }
                }
            }
            break '__lbl_free_cmd;
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d  offest1 %d offest2 %d offest3 %d offest4 %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_quota_monitor\0".as_ptr()) as *const u8), (1794 as i32), (((*((((&raw mut (*(((&raw mut (*(((&raw mut (*(((&raw mut (*(quota_info)).params)) as *mut IpaQuotaMonitoringParams_t)).WdiQM)) as *mut IpaWdiQuotaMonitoringParams_t)).info)) as *mut IpaCommonMonitoringParams_t)).Offset)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (*(((&raw mut (*(((&raw mut (*(((&raw mut (*(quota_info)).params)) as *mut IpaQuotaMonitoringParams_t)).WdiQM)) as *mut IpaWdiQuotaMonitoringParams_t)).info)) as *mut IpaCommonMonitoringParams_t)).Offset)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (*(((&raw mut (*(((&raw mut (*(((&raw mut (*(quota_info)).params)) as *mut IpaQuotaMonitoringParams_t)).WdiQM)) as *mut IpaWdiQuotaMonitoringParams_t)).info)) as *mut IpaCommonMonitoringParams_t)).Offset)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (*(((&raw mut (*(((&raw mut (*(((&raw mut (*(quota_info)).params)) as *mut IpaQuotaMonitoringParams_t)).WdiQM)) as *mut IpaWdiQuotaMonitoringParams_t)).info)) as *mut IpaCommonMonitoringParams_t)).Offset)) as *mut u16)).wrapping_offset(((3 as i32)) as isize))) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d  offest1 %d offest2 %d offest3 %d offest4 %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_quota_monitor\0".as_ptr()) as *const u8), (1794 as i32), (((*((((&raw mut (*(((&raw mut (*(((&raw mut (*(((&raw mut (*(quota_info)).params)) as *mut IpaQuotaMonitoringParams_t)).WdiQM)) as *mut IpaWdiQuotaMonitoringParams_t)).info)) as *mut IpaCommonMonitoringParams_t)).Offset)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (*(((&raw mut (*(((&raw mut (*(((&raw mut (*(quota_info)).params)) as *mut IpaQuotaMonitoringParams_t)).WdiQM)) as *mut IpaWdiQuotaMonitoringParams_t)).info)) as *mut IpaCommonMonitoringParams_t)).Offset)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (*(((&raw mut (*(((&raw mut (*(((&raw mut (*(quota_info)).params)) as *mut IpaQuotaMonitoringParams_t)).WdiQM)) as *mut IpaWdiQuotaMonitoringParams_t)).info)) as *mut IpaCommonMonitoringParams_t)).Offset)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (*(((&raw mut (*(((&raw mut (*(((&raw mut (*(quota_info)).params)) as *mut IpaQuotaMonitoringParams_t)).WdiQM)) as *mut IpaWdiQuotaMonitoringParams_t)).info)) as *mut IpaCommonMonitoringParams_t)).Offset)) as *mut u16)).wrapping_offset(((3 as i32)) as isize))) as i32));
                    }
                }
            }
        }
    } // label: free_cmd
    dma_free_coherent((*(ipa3_ctx)).uc_pdev, (((cmd).size) as u64), (cmd).base, (cmd).phys_base);
    {
        (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
        (log_info__1).line = (1798 as i32);
        (log_info__1).r#type = (((1 as i32)) as u32);
        (log_info__1).id_string = ((b"ipa3_uc_quota_monitor\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
    }
    return res;
    0 as i32
}

// source line 1803
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_uc_bw_monitor(mut info: *mut ipa_wdi_bw_info) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut ind: i32 = 0 as i32;
    let mut res: i32 = 0 as i32;
    let mut cmd: ipa_mem_buffer = core::mem::zeroed::<ipa_mem_buffer>();
    let mut bw_info: *mut IpaBwMonitoring_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut IpaBwMonitoring_t);
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_free_cmd: {
        res = (0 as i32);
        if (!(!(info).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        if (!(((*(ipa3_ctx)).fnr_info).valid)) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fnr_info not valid!\n\0".as_ptr()) as *const u8), ((b"ipa_uc_bw_monitor\0".as_ptr()) as *const u8), (1813 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fnr_info not valid!\n\0".as_ptr()) as *const u8), ((b"ipa_uc_bw_monitor\0".as_ptr()) as *const u8), (1813 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fnr_info not valid!\n\0".as_ptr()) as *const u8), ((b"ipa_uc_bw_monitor\0".as_ptr()) as *const u8), (1813 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(info)).num) > ((3 as i32))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d %d, support max %d bw monitor\n\0".as_ptr()) as *const u8), ((b"ipa_uc_bw_monitor\0".as_ptr()) as *const u8), (1820 as i32), (*(info)).num, (3 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %d, support max %d bw monitor\n\0".as_ptr()) as *const u8), ((b"ipa_uc_bw_monitor\0".as_ptr()) as *const u8), (1820 as i32), (*(info)).num, (3 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %d, support max %d bw monitor\n\0".as_ptr()) as *const u8), ((b"ipa_uc_bw_monitor\0".as_ptr()) as *const u8), (1820 as i32), (*(info)).num, (3 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        (cmd).size = (((48u64)) as u32);
        (cmd).base = dma_alloc_coherent((*(ipa3_ctx)).uc_pdev, (((cmd).size) as u64), (((&raw mut (cmd).phys_base)) as *mut u64), (3264 as u32));
        if (((cmd).base) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
            return ((12 as i32)).wrapping_neg();
        }
        bw_info = (((cmd).base) as *mut IpaBwMonitoring_t);
        core::ptr::write_unaligned(((&raw mut (*(bw_info)).protocol)) as *mut u32, (((4 as i32)) as u32));
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(bw_info)).params)) as *mut IpaBwMonitoringParams_t)).WdiBw)) as *mut IpaWdiBwMonitoringParams_t)).NumThresh)) as *mut u8, (((*(info)).num) as u8));
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(bw_info)).params)) as *mut IpaBwMonitoringParams_t)).WdiBw)) as *mut IpaWdiBwMonitoringParams_t)).Stop)) as *mut u8, (((*(info)).stop) as u8));
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d stop bw-monitor? %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_bw_monitor\0".as_ptr()) as *const u8), (1834 as i32), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(bw_info)).params)) as *mut IpaBwMonitoringParams_t)).WdiBw)) as *mut IpaWdiBwMonitoringParams_t)).Stop)) as *const u8)) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d stop bw-monitor? %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_bw_monitor\0".as_ptr()) as *const u8), (1834 as i32), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(bw_info)).params)) as *mut IpaBwMonitoringParams_t)).WdiBw)) as *mut IpaWdiBwMonitoringParams_t)).Stop)) as *const u8)) as i32));
                    }
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(info)).num))) { break '__kf_loop_1; }
                (*((((&raw mut (*(((&raw mut (*(((&raw mut (*(bw_info)).params)) as *mut IpaBwMonitoringParams_t)).WdiBw)) as *mut IpaWdiBwMonitoringParams_t)).BwThreshold)) as *mut u64)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(info)).threshold)) as *mut u64)).wrapping_offset((i) as isize));
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %d-st, %llu\n\0".as_ptr()) as *const u8), ((b"ipa_uc_bw_monitor\0".as_ptr()) as *const u8), (1838 as i32), i, (*((((&raw mut (*(((&raw mut (*(((&raw mut (*(bw_info)).params)) as *mut IpaBwMonitoringParams_t)).WdiBw)) as *mut IpaWdiBwMonitoringParams_t)).BwThreshold)) as *mut u64)).wrapping_offset((i) as isize)));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %d-st, %llu\n\0".as_ptr()) as *const u8), ((b"ipa_uc_bw_monitor\0".as_ptr()) as *const u8), (1838 as i32), i, (*((((&raw mut (*(((&raw mut (*(((&raw mut (*(bw_info)).params)) as *mut IpaBwMonitoringParams_t)).WdiBw)) as *mut IpaWdiBwMonitoringParams_t)).BwThreshold)) as *mut u64)).wrapping_offset((i) as isize)));
                            }
                        }
                    }
                }
            }
        }
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(((&raw mut (*(bw_info)).params)) as *mut IpaBwMonitoringParams_t)).WdiBw)) as *mut IpaWdiBwMonitoringParams_t)).info)) as *mut IpaCommonMonitoringParams_t)).Num)) as *mut u8, (((8 as i32)) as u8));
        ind = ((((((*(ipa3_ctx)).fnr_info).hw_counter_offset) as i32)).wrapping_sub((1 as i32)));
        (*((((&raw mut (*(((&raw mut (*(((&raw mut (*(((&raw mut (*(bw_info)).params)) as *mut IpaBwMonitoringParams_t)).WdiBw)) as *mut IpaWdiBwMonitoringParams_t)).info)) as *mut IpaCommonMonitoringParams_t)).Offset)) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = (((((((((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_fnr_ofst) as u64)).wrapping_add((((16u64)).wrapping_mul(((ind) as u64)))))).wrapping_add((((8 as i32)) as u64)))) as u16);
        ind = ((((((((*(ipa3_ctx)).fnr_info).hw_counter_offset) as i32)).wrapping_add((1 as i32)))).wrapping_sub((1 as i32)));
        (*((((&raw mut (*(((&raw mut (*(((&raw mut (*(((&raw mut (*(bw_info)).params)) as *mut IpaBwMonitoringParams_t)).WdiBw)) as *mut IpaWdiBwMonitoringParams_t)).info)) as *mut IpaCommonMonitoringParams_t)).Offset)) as *mut u16)).wrapping_offset(((1 as i32)) as isize)) = (((((((((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_fnr_ofst) as u64)).wrapping_add((((16u64)).wrapping_mul(((ind) as u64)))))).wrapping_add((((8 as i32)) as u64)))) as u16);
        ind = ((((((((*(ipa3_ctx)).fnr_info).hw_counter_offset) as i32)).wrapping_add((2 as i32)))).wrapping_sub((1 as i32)));
        (*((((&raw mut (*(((&raw mut (*(((&raw mut (*(((&raw mut (*(bw_info)).params)) as *mut IpaBwMonitoringParams_t)).WdiBw)) as *mut IpaWdiBwMonitoringParams_t)).info)) as *mut IpaCommonMonitoringParams_t)).Offset)) as *mut u16)).wrapping_offset(((2 as i32)) as isize)) = (((((((((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_fnr_ofst) as u64)).wrapping_add((((16u64)).wrapping_mul(((ind) as u64)))))).wrapping_add((((8 as i32)) as u64)))) as u16);
        ind = ((((((((*(ipa3_ctx)).fnr_info).hw_counter_offset) as i32)).wrapping_add((3 as i32)))).wrapping_sub((1 as i32)));
        (*((((&raw mut (*(((&raw mut (*(((&raw mut (*(((&raw mut (*(bw_info)).params)) as *mut IpaBwMonitoringParams_t)).WdiBw)) as *mut IpaWdiBwMonitoringParams_t)).info)) as *mut IpaCommonMonitoringParams_t)).Offset)) as *mut u16)).wrapping_offset(((3 as i32)) as isize)) = (((((((((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_fnr_ofst) as u64)).wrapping_add((((16u64)).wrapping_mul(((ind) as u64)))))).wrapping_add((((8 as i32)) as u64)))) as u16);
        ind = ((((((*(ipa3_ctx)).fnr_info).sw_counter_offset) as i32)).wrapping_sub((1 as i32)));
        (*((((&raw mut (*(((&raw mut (*(((&raw mut (*(((&raw mut (*(bw_info)).params)) as *mut IpaBwMonitoringParams_t)).WdiBw)) as *mut IpaWdiBwMonitoringParams_t)).info)) as *mut IpaCommonMonitoringParams_t)).Offset)) as *mut u16)).wrapping_offset(((4 as i32)) as isize)) = (((((((((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_fnr_ofst) as u64)).wrapping_add((((16u64)).wrapping_mul(((ind) as u64)))))).wrapping_add((((8 as i32)) as u64)))) as u16);
        ind = ((((((((*(ipa3_ctx)).fnr_info).sw_counter_offset) as i32)).wrapping_add((1 as i32)))).wrapping_sub((1 as i32)));
        (*((((&raw mut (*(((&raw mut (*(((&raw mut (*(((&raw mut (*(bw_info)).params)) as *mut IpaBwMonitoringParams_t)).WdiBw)) as *mut IpaWdiBwMonitoringParams_t)).info)) as *mut IpaCommonMonitoringParams_t)).Offset)) as *mut u16)).wrapping_offset(((5 as i32)) as isize)) = (((((((((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_fnr_ofst) as u64)).wrapping_add((((16u64)).wrapping_mul(((ind) as u64)))))).wrapping_add((((8 as i32)) as u64)))) as u16);
        ind = ((((((((*(ipa3_ctx)).fnr_info).sw_counter_offset) as i32)).wrapping_add((2 as i32)))).wrapping_sub((1 as i32)));
        (*((((&raw mut (*(((&raw mut (*(((&raw mut (*(((&raw mut (*(bw_info)).params)) as *mut IpaBwMonitoringParams_t)).WdiBw)) as *mut IpaWdiBwMonitoringParams_t)).info)) as *mut IpaCommonMonitoringParams_t)).Offset)) as *mut u16)).wrapping_offset(((6 as i32)) as isize)) = (((((((((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_fnr_ofst) as u64)).wrapping_add((((16u64)).wrapping_mul(((ind) as u64)))))).wrapping_add((((8 as i32)) as u64)))) as u16);
        ind = ((((((((*(ipa3_ctx)).fnr_info).sw_counter_offset) as i32)).wrapping_add((3 as i32)))).wrapping_sub((1 as i32)));
        (*((((&raw mut (*(((&raw mut (*(((&raw mut (*(((&raw mut (*(bw_info)).params)) as *mut IpaBwMonitoringParams_t)).WdiBw)) as *mut IpaWdiBwMonitoringParams_t)).info)) as *mut IpaCommonMonitoringParams_t)).Offset)) as *mut u16)).wrapping_offset(((7 as i32)) as isize)) = (((((((((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_fnr_ofst) as u64)).wrapping_add((((16u64)).wrapping_mul(((ind) as u64)))))).wrapping_add((((8 as i32)) as u64)))) as u16);
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(((&raw mut (*(bw_info)).params)) as *mut IpaBwMonitoringParams_t)).WdiBw)) as *mut IpaWdiBwMonitoringParams_t)).info)) as *mut IpaCommonMonitoringParams_t)).Interval)) as *mut u8, (((5 as i32)) as u8));
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (1885 as i32);
            (log_info).r#type = (((1 as i32)) as u32);
            (log_info).id_string = ((b"ipa_uc_bw_monitor\0".as_ptr()) as *const u8);
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        res = ipa3_uc_send_cmd((((cmd).phys_base) as u32), (((200 as i32)) as u32), (((192 as i32)) as u32), ((0 as i32)) != 0, (((3000 as i32)) as u64));
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d  faile to set bw %d level with %d coutners\n\0".as_ptr()) as *const u8), ((b"ipa_uc_bw_monitor\0".as_ptr()) as *const u8), (1895 as i32), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(bw_info)).params)) as *mut IpaBwMonitoringParams_t)).WdiBw)) as *mut IpaWdiBwMonitoringParams_t)).NumThresh)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(((&raw mut (*(bw_info)).params)) as *mut IpaBwMonitoringParams_t)).WdiBw)) as *mut IpaWdiBwMonitoringParams_t)).info)) as *mut IpaCommonMonitoringParams_t)).Num)) as *const u8)) as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d  faile to set bw %d level with %d coutners\n\0".as_ptr()) as *const u8), ((b"ipa_uc_bw_monitor\0".as_ptr()) as *const u8), (1895 as i32), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(bw_info)).params)) as *mut IpaBwMonitoringParams_t)).WdiBw)) as *mut IpaWdiBwMonitoringParams_t)).NumThresh)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(((&raw mut (*(bw_info)).params)) as *mut IpaBwMonitoringParams_t)).WdiBw)) as *mut IpaWdiBwMonitoringParams_t)).info)) as *mut IpaCommonMonitoringParams_t)).Num)) as *const u8)) as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d  faile to set bw %d level with %d coutners\n\0".as_ptr()) as *const u8), ((b"ipa_uc_bw_monitor\0".as_ptr()) as *const u8), (1895 as i32), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(bw_info)).params)) as *mut IpaBwMonitoringParams_t)).WdiBw)) as *mut IpaWdiBwMonitoringParams_t)).NumThresh)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(((&raw mut (*(bw_info)).params)) as *mut IpaBwMonitoringParams_t)).WdiBw)) as *mut IpaWdiBwMonitoringParams_t)).info)) as *mut IpaCommonMonitoringParams_t)).Num)) as *const u8)) as i32));
                        }
                    }
                }
            }
            break '__lbl_free_cmd;
        }
    } // label: free_cmd
    dma_free_coherent((*(ipa3_ctx)).uc_pdev, (((cmd).size) as u64), (cmd).base, (cmd).phys_base);
    {
        (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
        (log_info__1).line = (1901 as i32);
        (log_info__1).r#type = (((1 as i32)) as u32);
        (log_info__1).id_string = ((b"ipa_uc_bw_monitor\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
    }
    return res;
    0 as i32
}

// source line 1907
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_set_wlan_tx_info(mut info: *mut ipa_wdi_tx_info) -> i32 {
    let mut stats: ipa_flt_rt_stats = core::mem::zeroed::<ipa_flt_rt_stats>();
    let mut fnr_info: ipacm_fnr_info = core::mem::zeroed::<ipacm_fnr_info>();
    memset((((((&raw mut (fnr_info))) as *mut ipacm_fnr_info)) as *mut core::ffi::c_void), (0 as i32), (3u64));
    if (!(ipa_get_fnr_info((((&raw mut (fnr_info))) as *mut ipacm_fnr_info)))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d FNR counter haven't configured\n\0".as_ptr()) as *const u8), ((b"ipa3_set_wlan_tx_info\0".as_ptr()) as *const u8), (1914 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d FNR counter haven't configured\n\0".as_ptr()) as *const u8), ((b"ipa3_set_wlan_tx_info\0".as_ptr()) as *const u8), (1914 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d FNR counter haven't configured\n\0".as_ptr()) as *const u8), ((b"ipa3_set_wlan_tx_info\0".as_ptr()) as *const u8), (1914 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (stats))) as *mut ipa_flt_rt_stats)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    (stats).num_bytes = (*(info)).sta_tx;
    if (ipa_set_flt_rt_stats((((((fnr_info).sw_counter_offset) as i32)).wrapping_add((2 as i32))), stats)) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Failed to set stats to ul_wlan_tx %d\n\0".as_ptr()) as *const u8), ((b"ipa3_set_wlan_tx_info\0".as_ptr()) as *const u8), (1924 as i32), (((((fnr_info).sw_counter_offset) as i32)).wrapping_add((2 as i32)))) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to set stats to ul_wlan_tx %d\n\0".as_ptr()) as *const u8), ((b"ipa3_set_wlan_tx_info\0".as_ptr()) as *const u8), (1924 as i32), (((((fnr_info).sw_counter_offset) as i32)).wrapping_add((2 as i32))));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to set stats to ul_wlan_tx %d\n\0".as_ptr()) as *const u8), ((b"ipa3_set_wlan_tx_info\0".as_ptr()) as *const u8), (1924 as i32), (((((fnr_info).sw_counter_offset) as i32)).wrapping_add((2 as i32))));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (stats).num_bytes = (*(info)).ap_tx;
    if (ipa_set_flt_rt_stats((((((fnr_info).sw_counter_offset) as i32)).wrapping_add((3 as i32))), stats)) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Failed to set stats to dl_wlan_tx %d\n\0".as_ptr()) as *const u8), ((b"ipa3_set_wlan_tx_info\0".as_ptr()) as *const u8), (1932 as i32), (((((fnr_info).sw_counter_offset) as i32)).wrapping_add((3 as i32)))) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to set stats to dl_wlan_tx %d\n\0".as_ptr()) as *const u8), ((b"ipa3_set_wlan_tx_info\0".as_ptr()) as *const u8), (1932 as i32), (((((fnr_info).sw_counter_offset) as i32)).wrapping_add((3 as i32))));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to set stats to dl_wlan_tx %d\n\0".as_ptr()) as *const u8), ((b"ipa3_set_wlan_tx_info\0".as_ptr()) as *const u8), (1932 as i32), (((((fnr_info).sw_counter_offset) as i32)).wrapping_add((3 as i32))));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1940
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_send_enable_flow_control(mut gsi_chid: u16, mut redMarkerThreshold: u16) -> i32 {
    let mut res: i32 = 0 as i32;
    let mut cmd: IpaEnablePipeMonitorCmdData_t = core::mem::zeroed::<IpaEnablePipeMonitorCmdData_t>();
    IpaEnablePipeMonitorCmdParams_t::__bf_set_ipaProdGsiChid((((&raw mut (cmd).params)) as *mut IpaEnablePipeMonitorCmdParams_t), ((gsi_chid) as u32));
    IpaEnablePipeMonitorCmdParams_t::__bf_set_redMarkerThreshold((((&raw mut (cmd).params)) as *mut IpaEnablePipeMonitorCmdParams_t), ((redMarkerThreshold) as u32));
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (1950 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_uc_send_enable_flow_control\0".as_ptr()) as *const u8);
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    res = ipa3_uc_send_cmd(IpaEnablePipeMonitorCmdData_t::__fld_get_raw32b((((&raw mut (cmd))) as *const IpaEnablePipeMonitorCmdData_t)), (((13 as i32)) as u32), (0 as u32), ((0 as i32)) != 0, (((3000 as i32)) as u64));
    if (res) != 0 {
        { {
}
_printk(((b"\x013ipa %s:%d fail to enable flow ctrl for 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_enable_flow_control\0".as_ptr()) as *const u8), (1957 as i32), ((IpaEnablePipeMonitorCmdParams_t::__bf_get_ipaProdGsiChid((((&raw mut (cmd).params)) as *const IpaEnablePipeMonitorCmdParams_t))) as i32)) };
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to enable flow ctrl for 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_enable_flow_control\0".as_ptr()) as *const u8), (1957 as i32), ((IpaEnablePipeMonitorCmdParams_t::__bf_get_ipaProdGsiChid((((&raw mut (cmd).params)) as *const IpaEnablePipeMonitorCmdParams_t))) as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to enable flow ctrl for 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_enable_flow_control\0".as_ptr()) as *const u8), (1957 as i32), ((IpaEnablePipeMonitorCmdParams_t::__bf_get_ipaProdGsiChid((((&raw mut (cmd).params)) as *const IpaEnablePipeMonitorCmdParams_t))) as i32));
                }
            }
        }
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (1959 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_uc_send_enable_flow_control\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    return res;
}

// source line 1963
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_send_disable_flow_control() -> i32 {
    let mut res: i32 = 0 as i32;
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (1967 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_uc_send_disable_flow_control\0".as_ptr()) as *const u8);
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    res = ipa3_uc_send_cmd((0 as u32), (((15 as i32)) as u32), (0 as u32), ((0 as i32)) != 0, (((3000 as i32)) as u64));
    if (res) != 0 {
        { {
}
_printk(((b"\x013ipa %s:%d fail to disable flow control\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_disable_flow_control\0".as_ptr()) as *const u8), (1973 as i32)) };
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to disable flow control\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_disable_flow_control\0".as_ptr()) as *const u8), (1973 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to disable flow control\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_disable_flow_control\0".as_ptr()) as *const u8), (1973 as i32));
                }
            }
        }
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (1975 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_uc_send_disable_flow_control\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    return res;
}

// source line 1979
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_send_update_flow_control(mut bitmask: u32, mut add_delete: u8) -> i32 {
    let mut res: i32 = 0 as i32;
    if ((bitmask) == ((0 as u32))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Err update flow control, mask = 0\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_update_flow_control\0".as_ptr()) as *const u8), (1985 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Err update flow control, mask = 0\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_update_flow_control\0".as_ptr()) as *const u8), (1985 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Err update flow control, mask = 0\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_update_flow_control\0".as_ptr()) as *const u8), (1985 as i32));
                    }
                }
            }
        }
        return (0 as i32);
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (1989 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_uc_send_update_flow_control\0".as_ptr()) as *const u8);
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    res = ipa3_uc_send_cmd_64b_param(bitmask, ((add_delete) as u32), (((14 as i32)) as u32), (0 as u32), ((0 as i32)) != 0, (((3000 as i32)) as u64));
    if (res) != 0 {
        { {
}
_printk(((b"\x013ipa %s:%d fail flowCtrl update mask = 0x%x add_del = 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_update_flow_control\0".as_ptr()) as *const u8), (1996 as i32), bitmask, ((add_delete) as i32)) };
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail flowCtrl update mask = 0x%x add_del = 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_update_flow_control\0".as_ptr()) as *const u8), (1996 as i32), bitmask, ((add_delete) as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail flowCtrl update mask = 0x%x add_del = 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_send_update_flow_control\0".as_ptr()) as *const u8), (1996 as i32), bitmask, ((add_delete) as i32));
                }
            }
        }
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (1998 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_uc_send_update_flow_control\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    return res;
}

// source line 2008
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_add_dscp_vlan_pcp_map(mut map: *mut IpaDscpVlanPcpMap_t) -> i32 {
    let mut mem: ipa_mem_buffer = core::mem::zeroed::<ipa_mem_buffer>();
    let mut cmd: *mut IpaDscpVlanPcpMap_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut IpaDscpVlanPcpMap_t);
    let mut res: i32 = 0 as i32;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_free_coherent: {
        if (!(!(map).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d null argument (ie. map) passed\n\0".as_ptr()) as *const u8), ((b"ipa3_add_dscp_vlan_pcp_map\0".as_ptr()) as *const u8), (2016 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d null argument (ie. map) passed\n\0".as_ptr()) as *const u8), ((b"ipa3_add_dscp_vlan_pcp_map\0".as_ptr()) as *const u8), (2016 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d null argument (ie. map) passed\n\0".as_ptr()) as *const u8), ((b"ipa3_add_dscp_vlan_pcp_map\0".as_ptr()) as *const u8), (2016 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d map add attempt. num_vlan: %u\n\0".as_ptr()) as *const u8), ((b"ipa3_add_dscp_vlan_pcp_map\0".as_ptr()) as *const u8), (2020 as i32), ((core::ptr::read_unaligned(((&raw mut (*(map)).num_vlan)) as *const u8)) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d map add attempt. num_vlan: %u\n\0".as_ptr()) as *const u8), ((b"ipa3_add_dscp_vlan_pcp_map\0".as_ptr()) as *const u8), (2020 as i32), ((core::ptr::read_unaligned(((&raw mut (*(map)).num_vlan)) as *const u8)) as i32));
                    }
                }
            }
        }
        (mem).size = (((82u64)) as u32);
        (mem).base = dma_alloc_coherent((*(ipa3_ctx)).uc_pdev, (((mem).size) as u64), (((&raw mut (mem).phys_base)) as *mut u64), (3264 as u32));
        if (!(!((mem).base).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Fail to alloc DMA buff of size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_dscp_vlan_pcp_map\0".as_ptr()) as *const u8), (2029 as i32), (mem).size) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Fail to alloc DMA buff of size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_dscp_vlan_pcp_map\0".as_ptr()) as *const u8), (2029 as i32), (mem).size);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Fail to alloc DMA buff of size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_dscp_vlan_pcp_map\0".as_ptr()) as *const u8), (2029 as i32), (mem).size);
                        }
                    }
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        cmd = (((mem).base) as *mut IpaDscpVlanPcpMap_t);
        memcpy(((cmd) as *mut core::ffi::c_void), ((map) as *const core::ffi::c_void), (82u64));
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (2037 as i32);
            (log_info).r#type = (((1 as i32)) as u32);
            (log_info).id_string = ((b"ipa3_add_dscp_vlan_pcp_map\0".as_ptr()) as *const u8);
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        res = ipa3_uc_send_cmd((((mem).phys_base) as u32), (((21 as i32)) as u32), (0 as u32), ((1 as i32)) != 0, (((3000 as i32)) as u64));
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d ipa3_uc_send_cmd failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_dscp_vlan_pcp_map\0".as_ptr()) as *const u8), (2045 as i32), res) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa3_uc_send_cmd failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_dscp_vlan_pcp_map\0".as_ptr()) as *const u8), (2045 as i32), res);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa3_uc_send_cmd failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_dscp_vlan_pcp_map\0".as_ptr()) as *const u8), (2045 as i32), res);
                        }
                    }
                }
            }
            break '__lbl_free_coherent;
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d map add success\n\0".as_ptr()) as *const u8), ((b"ipa3_add_dscp_vlan_pcp_map\0".as_ptr()) as *const u8), (2049 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d map add success\n\0".as_ptr()) as *const u8), ((b"ipa3_add_dscp_vlan_pcp_map\0".as_ptr()) as *const u8), (2049 as i32));
                    }
                }
            }
        }
        res = (0 as i32);
    } // label: free_coherent
    dma_free_coherent((*(ipa3_ctx)).uc_pdev, (((mem).size) as u64), (mem).base, (mem).phys_base);
    {
        (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_uc.c\0".as_ptr()) as *mut u8) });
        (log_info__1).line = (2056 as i32);
        (log_info__1).r#type = (((1 as i32)) as u32);
        (log_info__1).id_string = ((b"ipa3_add_dscp_vlan_pcp_map\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
    }
    return res;
    0 as i32
}

