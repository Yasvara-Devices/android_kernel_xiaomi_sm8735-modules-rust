// ===========================================================================
// LAYER 1: Module Core Logic — ipa_wdi3_i
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_wdi3_i.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_setup_wlan_ctrl_ready_req: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_setup_wlan_ctrl_ready_req ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_conn_wdi3_pipes: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_conn_wdi3_pipes ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_disconn_wdi3_pipes: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_disconn_wdi3_pipes ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_enable_wdi3_pipes: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_enable_wdi3_pipes ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_disable_wdi3_pipes: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_disable_wdi3_pipes ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_enable_wdi3_opt_dpath: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_enable_wdi3_opt_dpath ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_disable_wdi3_opt_dpath: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_disable_wdi3_opt_dpath ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_check_wdi_opt_chn_empty: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_check_wdi_opt_chn_empty ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_get_outstanding_buffers_wdi3: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_get_outstanding_buffers_wdi3 ; .previous");

// source line 22
unsafe extern "C" fn ipa3_wdi3_gsi_evt_ring_err_cb(mut notify: *mut gsi_evt_err_notify) {
    match (((*(notify)).evt_id) as i128) {
        0 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Got GSI_EVT_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi3_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (26 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_EVT_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi3_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (26 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_EVT_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi3_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (26 as i32));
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
_printk(((b"\x013ipa %s:%d Got GSI_EVT_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi3_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (29 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_EVT_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi3_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (29 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_EVT_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi3_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (29 as i32));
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
_printk(((b"\x013ipa %s:%d Got GSI_EVT_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi3_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (32 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_EVT_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi3_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (32 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_EVT_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi3_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (32 as i32));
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
_printk(((b"\x013ipa %s:%d Got GSI_EVT_EVT_RING_EMPTY_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi3_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (35 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_EVT_EVT_RING_EMPTY_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi3_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (35 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_EVT_EVT_RING_EMPTY_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi3_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (35 as i32));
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
_printk(((b"\x013ipa %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi3_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (38 as i32), (*(notify)).evt_id) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi3_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (38 as i32), (*(notify)).evt_id);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi3_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (38 as i32), (*(notify)).evt_id);
                        }
                    }
                }
            }
        },
    }
    ipa_assert();
}

// source line 43
unsafe extern "C" fn ipa3_wdi3_gsi_chan_err_cb(mut notify: *mut gsi_chan_err_notify) {
    match (((*(notify)).evt_id) as i128) {
        0 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Got GSI_CHAN_INVALID_TRE_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi3_gsi_chan_err_cb\0".as_ptr()) as *const u8), (47 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_CHAN_INVALID_TRE_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi3_gsi_chan_err_cb\0".as_ptr()) as *const u8), (47 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_CHAN_INVALID_TRE_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi3_gsi_chan_err_cb\0".as_ptr()) as *const u8), (47 as i32));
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
_printk(((b"\x013ipa %s:%d Got GSI_CHAN_NON_ALLOCATED_EVT_ACCESS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi3_gsi_chan_err_cb\0".as_ptr()) as *const u8), (50 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_CHAN_NON_ALLOCATED_EVT_ACCESS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi3_gsi_chan_err_cb\0".as_ptr()) as *const u8), (50 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_CHAN_NON_ALLOCATED_EVT_ACCESS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi3_gsi_chan_err_cb\0".as_ptr()) as *const u8), (50 as i32));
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
_printk(((b"\x013ipa %s:%d Got GSI_CHAN_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi3_gsi_chan_err_cb\0".as_ptr()) as *const u8), (53 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_CHAN_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi3_gsi_chan_err_cb\0".as_ptr()) as *const u8), (53 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_CHAN_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi3_gsi_chan_err_cb\0".as_ptr()) as *const u8), (53 as i32));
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
_printk(((b"\x013ipa %s:%d Got GSI_CHAN_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi3_gsi_chan_err_cb\0".as_ptr()) as *const u8), (56 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_CHAN_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi3_gsi_chan_err_cb\0".as_ptr()) as *const u8), (56 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_CHAN_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi3_gsi_chan_err_cb\0".as_ptr()) as *const u8), (56 as i32));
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
_printk(((b"\x013ipa %s:%d Got GSI_CHAN_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi3_gsi_chan_err_cb\0".as_ptr()) as *const u8), (59 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_CHAN_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi3_gsi_chan_err_cb\0".as_ptr()) as *const u8), (59 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_CHAN_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi3_gsi_chan_err_cb\0".as_ptr()) as *const u8), (59 as i32));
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
_printk(((b"\x013ipa %s:%d Got GSI_CHAN_HWO_1_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi3_gsi_chan_err_cb\0".as_ptr()) as *const u8), (62 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_CHAN_HWO_1_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi3_gsi_chan_err_cb\0".as_ptr()) as *const u8), (62 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_CHAN_HWO_1_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi3_gsi_chan_err_cb\0".as_ptr()) as *const u8), (62 as i32));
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
_printk(((b"\x013ipa %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi3_gsi_chan_err_cb\0".as_ptr()) as *const u8), (65 as i32), (*(notify)).evt_id) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi3_gsi_chan_err_cb\0".as_ptr()) as *const u8), (65 as i32), (*(notify)).evt_id);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wdi3_gsi_chan_err_cb\0".as_ptr()) as *const u8), (65 as i32), (*(notify)).evt_id);
                        }
                    }
                }
            }
        },
    }
    ipa_assert();
}

// source line 70
unsafe extern "C" fn ipa3_setup_wdi3_gsi_channel(mut is_smmu_enabled: u8, mut info: *mut ipa_wdi_pipe_setup_info, mut info_smmu: *mut ipa_wdi_pipe_setup_info_smmu, mut dir: u8, mut ep: *mut ipa3_ep_context) -> i32 {
    let mut gsi_evt_ring_props: gsi_evt_ring_props = core::mem::zeroed::<gsi_evt_ring_props>();
    let mut gsi_channel_props: gsi_chan_props = core::mem::zeroed::<gsi_chan_props>();
    let mut ch_scratch: gsi_channel_scratch = core::mem::zeroed::<gsi_channel_scratch>();
    let mut evt_scratch: gsi_evt_scratch = core::mem::zeroed::<gsi_evt_scratch>();
    let mut gsi_ep_info: *const ipa_gsi_ep_config = (core::ptr::null_mut::<core::ffi::c_void>() as *const ipa_gsi_ep_config);
    let mut result: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut va: u64 = 0 as u64;
    let mut addr_low: u32 = 0 as u32;
    let mut addr_high: u32 = 0 as u32;
    '__lbl_fail_smmu_mapping: {
        '__lbl_fail_get_gsi_ep_info: {
            '__lbl_fail_write_scratch: {
                if (((((!(!(info).is_null()))) || ((!(!(info_smmu).is_null()))))) || ((!(!(ep).is_null())))) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d invalid input\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (85 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid input\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (85 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid input\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (85 as i32));
                                }
                            }
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                memset((((((&raw mut (gsi_evt_ring_props))) as *mut gsi_evt_ring_props)) as *mut core::ffi::c_void), (0 as i32), (128u64));
                memset((((((&raw mut (gsi_channel_props))) as *mut gsi_chan_props)) as *mut core::ffi::c_void), (0 as i32), (120u64));
                if ((ipa_get_wdi_version()) == ((3 as i32))) {
                    (gsi_channel_props).prot = (((15 as i32)) as u32);
                    (gsi_evt_ring_props).intf = (((15 as i32)) as u32);
                } else {
                    (gsi_channel_props).prot = (((6 as i32)) as u32);
                    (gsi_evt_ring_props).intf = (((6 as i32)) as u32);
                }
                if (((*(ipa3_ctx)).ipa_hw_type) >= ((((19 as i32)) as u32))) {
                    (gsi_evt_ring_props).intr = (0 as u32);
                    if ((((((((dir) as i32)) == ((1 as i32)))) || (((((dir) as i32)) == ((2 as i32)))))) || (((((dir) as i32)) == ((4 as i32))))) {
                        (gsi_evt_ring_props).re_size = (((32 as i32)) as u32);
                    } else {
                        (gsi_evt_ring_props).re_size = (((8 as i32)) as u32);
                    }
                } else {
                    (gsi_evt_ring_props).intr = (((1 as i32)) as u32);
                    if ((((((((dir) as i32)) == ((1 as i32)))) || (((((dir) as i32)) == ((2 as i32)))))) || (((((dir) as i32)) == ((4 as i32))))) {
                        (gsi_evt_ring_props).re_size = (((16 as i32)) as u32);
                    } else {
                        (gsi_evt_ring_props).re_size = (((8 as i32)) as u32);
                    }
                }
                if (!((is_smmu_enabled) != 0)) {
                    (gsi_evt_ring_props).ring_len = (*(info)).event_ring_size;
                    (gsi_evt_ring_props).ring_base_addr = (*(info)).event_ring_base_pa;
                } else {
                    len = (((*(info_smmu)).event_ring_size) as i32);
                    if ((((((dir) as i32)) == ((1 as i32)))) || (((((dir) as i32)) == ((2 as i32))))) {
                        if (ipa_create_gsi_smmu_mapping((if ((((dir) as i32)) == ((1 as i32))) { (9 as i32) } else { (13 as i32) }), ((1 as i32)) != 0, (*(info)).event_ring_base_pa, (((&raw mut (*(info_smmu)).event_ring_base)) as *mut sg_table), ((len) as u64), ((0 as i32)) != 0, (((&raw mut (va))) as *mut u64))) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (132 as i32)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (132 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (132 as i32));
                                        }
                                    }
                                }
                            }
                            return ((14 as i32)).wrapping_neg();
                        }
                    } else {
                        if ((((dir) as i32)) == ((4 as i32))) {
                            if (ipa_create_gsi_smmu_mapping((17 as i32), ((1 as i32)) != 0, (*(info)).event_ring_base_pa, (((&raw mut (*(info_smmu)).event_ring_base)) as *mut sg_table), ((len) as u64), ((0 as i32)) != 0, (((&raw mut (va))) as *mut u64))) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (141 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (141 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (141 as i32));
                                            }
                                        }
                                    }
                                }
                                return ((14 as i32)).wrapping_neg();
                            }
                        } else {
                            if ((((dir) as i32)) == ((3 as i32))) {
                                if (ipa_create_gsi_smmu_mapping((2 as i32), ((1 as i32)) != 0, (*(info)).event_ring_base_pa, (((&raw mut (*(info_smmu)).event_ring_base)) as *mut sg_table), ((len) as u64), ((0 as i32)) != 0, (((&raw mut (va))) as *mut u64))) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (150 as i32)) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (150 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (150 as i32));
                                                }
                                            }
                                        }
                                    }
                                    return ((14 as i32)).wrapping_neg();
                                }
                            } else {
                                if (ipa_create_gsi_smmu_mapping((6 as i32), ((1 as i32)) != 0, (*(info)).event_ring_base_pa, (((&raw mut (*(info_smmu)).event_ring_base)) as *mut sg_table), ((len) as u64), ((0 as i32)) != 0, (((&raw mut (va))) as *mut u64))) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (159 as i32)) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (159 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (159 as i32));
                                                }
                                            }
                                        }
                                    }
                                    return ((14 as i32)).wrapping_neg();
                                }
                            }
                        }
                    }
                    (gsi_evt_ring_props).ring_len = ((len) as u32);
                    (gsi_evt_ring_props).ring_base_addr = va;
                }
                (gsi_evt_ring_props).int_modt = (((32 as i32)) as u16);
                (gsi_evt_ring_props).int_modc = (((1 as i32)) as u8);
                (gsi_evt_ring_props).exclusive = ((1 as i32)) != 0;
                (gsi_evt_ring_props).err_cb = Some(ipa3_wdi3_gsi_evt_ring_err_cb);
                (gsi_evt_ring_props).user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                result = gsi_alloc_evt_ring((((&raw mut (gsi_evt_ring_props))) as *mut gsi_evt_ring_props), (*(ipa3_ctx)).gsi_dev_hdl, (((&raw mut (*(ep)).gsi_evt_ring_hdl)) as *mut u64));
                if ((result) != ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d fail to alloc RX event ring\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (175 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to alloc RX event ring\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (175 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to alloc RX event ring\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (175 as i32));
                                }
                            }
                        }
                    }
                    result = ((14 as i32)).wrapping_neg();
                    break '__lbl_fail_smmu_mapping;
                }
                ((*(ep)).gsi_mem_info).evt_ring_len = (gsi_evt_ring_props).ring_len;
                ((*(ep)).gsi_mem_info).evt_ring_base_addr = (gsi_evt_ring_props).ring_base_addr;
                if ((((((((dir) as i32)) == ((1 as i32)))) || (((((dir) as i32)) == ((2 as i32)))))) || (((((dir) as i32)) == ((4 as i32))))) {
                    (gsi_channel_props).dir = (0 as u32);
                } else {
                    (gsi_channel_props).dir = (((1 as i32)) as u32);
                }
                gsi_ep_info = ipa_get_gsi_ep_info((*(ep)).client);
                if (!(!(gsi_ep_info).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d Failed getting GSI EP info for client=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (194 as i32), (*(ep)).client) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed getting GSI EP info for client=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (194 as i32), (*(ep)).client);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed getting GSI EP info for client=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (194 as i32), (*(ep)).client);
                                }
                            }
                        }
                    }
                    result = ((22 as i32)).wrapping_neg();
                    break '__lbl_fail_get_gsi_ep_info;
                } else {
                    (gsi_channel_props).ch_id = (((*(gsi_ep_info)).ipa_gsi_chan_num) as u8);
                }
                (gsi_channel_props).db_in_bytes = (0 as u8);
                (gsi_channel_props).evt_ring_hdl = (*(ep)).gsi_evt_ring_hdl;
                if (((*(ipa3_ctx)).ipa_hw_type) >= ((((19 as i32)) as u32))) {
                    if ((((((((dir) as i32)) == ((1 as i32)))) || (((((dir) as i32)) == ((2 as i32)))))) || (((((dir) as i32)) == ((4 as i32))))) {
                        (gsi_channel_props).re_size = (((32 as i32)) as u32);
                    } else {
                        if (((gsi_channel_props).prot) == ((((15 as i32)) as u32))) {
                            (gsi_channel_props).re_size = (((32 as i32)) as u32);
                        } else {
                            (gsi_channel_props).re_size = (((64 as i32)) as u32);
                        }
                    }
                } else {
                    (gsi_channel_props).re_size = (((16 as i32)) as u32);
                }
                (gsi_channel_props).use_db_eng = (((1 as i32)) as u32);
                (gsi_channel_props).max_prefetch = (0 as u32);
                (gsi_channel_props).prefetch_mode = (*(gsi_ep_info)).prefetch_mode;
                (gsi_channel_props).empty_lvl_threshold = (*(gsi_ep_info)).prefetch_threshold;
                (gsi_channel_props).low_weight = (((1 as i32)) as u8);
                (gsi_channel_props).err_cb = Some(ipa3_wdi3_gsi_chan_err_cb);
                if (!((is_smmu_enabled) != 0)) {
                    (gsi_channel_props).ring_len = (((((*(info)).transfer_ring_size) as u16)) as u32);
                    (gsi_channel_props).ring_base_addr = (*(info)).transfer_ring_base_pa;
                } else {
                    len = (((*(info_smmu)).transfer_ring_size) as i32);
                    if ((((((dir) as i32)) == ((1 as i32)))) || (((((dir) as i32)) == ((2 as i32))))) {
                        if (ipa_create_gsi_smmu_mapping((if ((((dir) as i32)) == ((1 as i32))) { (8 as i32) } else { (12 as i32) }), ((1 as i32)) != 0, (*(info)).transfer_ring_base_pa, (((&raw mut (*(info_smmu)).transfer_ring_base)) as *mut sg_table), ((len) as u64), ((0 as i32)) != 0, (((&raw mut (va))) as *mut u64))) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (240 as i32)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (240 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (240 as i32));
                                        }
                                    }
                                }
                            }
                            result = ((14 as i32)).wrapping_neg();
                            break '__lbl_fail_get_gsi_ep_info;
                        }
                    } else {
                        if ((((dir) as i32)) == ((4 as i32))) {
                            if (ipa_create_gsi_smmu_mapping((16 as i32), ((1 as i32)) != 0, (*(info)).transfer_ring_base_pa, (((&raw mut (*(info_smmu)).transfer_ring_base)) as *mut sg_table), ((len) as u64), ((0 as i32)) != 0, (((&raw mut (va))) as *mut u64))) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (250 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (250 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (250 as i32));
                                            }
                                        }
                                    }
                                }
                                result = ((14 as i32)).wrapping_neg();
                                break '__lbl_fail_get_gsi_ep_info;
                            }
                        } else {
                            if ((((dir) as i32)) == ((3 as i32))) {
                                if (ipa_create_gsi_smmu_mapping((0 as i32), ((1 as i32)) != 0, (*(info)).transfer_ring_base_pa, (((&raw mut (*(info_smmu)).transfer_ring_base)) as *mut sg_table), ((len) as u64), ((0 as i32)) != 0, (((&raw mut (va))) as *mut u64))) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (260 as i32)) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (260 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (260 as i32));
                                                }
                                            }
                                        }
                                    }
                                    result = ((14 as i32)).wrapping_neg();
                                    break '__lbl_fail_get_gsi_ep_info;
                                }
                            } else {
                                if (ipa_create_gsi_smmu_mapping((4 as i32), ((1 as i32)) != 0, (*(info)).transfer_ring_base_pa, (((&raw mut (*(info_smmu)).transfer_ring_base)) as *mut sg_table), ((len) as u64), ((0 as i32)) != 0, (((&raw mut (va))) as *mut u64))) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (270 as i32)) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (270 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (270 as i32));
                                                }
                                            }
                                        }
                                    }
                                    result = ((14 as i32)).wrapping_neg();
                                    break '__lbl_fail_get_gsi_ep_info;
                                }
                            }
                        }
                    }
                    (gsi_channel_props).ring_len = ((len) as u32);
                    (gsi_channel_props).ring_base_addr = va;
                }
                result = gsi_alloc_channel((((&raw mut (gsi_channel_props))) as *mut gsi_chan_props), (*(ipa3_ctx)).gsi_dev_hdl, (((&raw mut (*(ep)).gsi_chan_hdl)) as *mut u64));
                if ((result) != ((0 as i32))) {
                    break '__lbl_fail_get_gsi_ep_info;
                }
                ((*(ep)).gsi_mem_info).chan_ring_len = (gsi_channel_props).ring_len;
                ((*(ep)).gsi_mem_info).chan_ring_base_addr = (gsi_channel_props).ring_base_addr;
                memset((((((&raw mut (evt_scratch))) as *mut gsi_evt_scratch)) as *mut core::ffi::c_void), (0 as i32), (8u64));
                gsi_wdi3_evt_scratch::__bf_set_update_rp_moderation_config((((&raw mut (evt_scratch).wdi3)) as *mut gsi_wdi3_evt_scratch), (((1 as i32)) as u32));
                result = gsi_write_evt_ring_scratch((*(ep)).gsi_evt_ring_hdl, evt_scratch);
                if ((result) != ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed to write evt ring scratch\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (294 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to write evt ring scratch\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (294 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to write evt ring scratch\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (294 as i32));
                                }
                            }
                        }
                    }
                    break '__lbl_fail_write_scratch;
                }
                if (!((is_smmu_enabled) != 0)) {
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d smmu disabled\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (299 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d smmu disabled\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (299 as i32));
                                }
                            }
                        }
                    }
                    if (((((*(info)).is_evt_rn_db_pcie_addr) as i32)) == ((1 as i32))) {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d is_evt_rn_db_pcie_addr is PCIE addr\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (301 as i32));
                            }
                        }
                    } else {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d is_evt_rn_db_pcie_addr is DDR addr\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (303 as i32));
                            }
                        }
                    }
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d LSB 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (305 as i32), (((*(info)).event_ring_doorbell_pa) as u32));
                            }
                        }
                    }
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d MSB 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (307 as i32), (((((*(info)).event_ring_doorbell_pa) >> (((32 as i32)) as u32))) as u32));
                            }
                        }
                    }
                } else {
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d smmu enabled\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (309 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d smmu enabled\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (309 as i32));
                                }
                            }
                        }
                    }
                    if (((((*(info_smmu)).is_evt_rn_db_pcie_addr) as i32)) == ((1 as i32))) {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d is_evt_rn_db_pcie_addr is PCIE addr\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (311 as i32));
                            }
                        }
                    } else {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d is_evt_rn_db_pcie_addr is DDR addr\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (313 as i32));
                            }
                        }
                    }
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d LSB 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (315 as i32), (((*(info_smmu)).event_ring_doorbell_pa) as u32));
                            }
                        }
                    }
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d MSB 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (317 as i32), (((((*(info_smmu)).event_ring_doorbell_pa) >> (((32 as i32)) as u32))) as u32));
                            }
                        }
                    }
                }
                if (!((is_smmu_enabled) != 0)) {
                    addr_low = (((*(info)).event_ring_doorbell_pa) as u32);
                    addr_high = (((((*(info)).event_ring_doorbell_pa) >> (((32 as i32)) as u32))) as u32);
                } else {
                    if ((((((dir) as i32)) == ((1 as i32)))) || (((((dir) as i32)) == ((2 as i32))))) {
                        if (ipa_create_gsi_smmu_mapping((if ((((dir) as i32)) == ((1 as i32))) { (10 as i32) } else { (14 as i32) }), ((1 as i32)) != 0, (*(info_smmu)).event_ring_doorbell_pa, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table), (((4 as i32)) as u64), ((1 as i32)) != 0, (((&raw mut (va))) as *mut u64))) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (330 as i32)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (330 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (330 as i32));
                                        }
                                    }
                                }
                            }
                            result = ((14 as i32)).wrapping_neg();
                            break '__lbl_fail_write_scratch;
                        }
                    } else {
                        if ((((dir) as i32)) == ((4 as i32))) {
                            if (ipa_create_gsi_smmu_mapping((18 as i32), ((1 as i32)) != 0, (*(info_smmu)).event_ring_doorbell_pa, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table), (((4 as i32)) as u64), ((1 as i32)) != 0, (((&raw mut (va))) as *mut u64))) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (339 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (339 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (339 as i32));
                                            }
                                        }
                                    }
                                }
                                result = ((14 as i32)).wrapping_neg();
                                break '__lbl_fail_write_scratch;
                            }
                        } else {
                            if ((((dir) as i32)) == ((3 as i32))) {
                                if (ipa_create_gsi_smmu_mapping((3 as i32), ((1 as i32)) != 0, (*(info_smmu)).event_ring_doorbell_pa, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table), (((4 as i32)) as u64), ((1 as i32)) != 0, (((&raw mut (va))) as *mut u64))) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (348 as i32)) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (348 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (348 as i32));
                                                }
                                            }
                                        }
                                    }
                                    result = ((14 as i32)).wrapping_neg();
                                    break '__lbl_fail_write_scratch;
                                }
                            } else {
                                if (ipa_create_gsi_smmu_mapping((7 as i32), ((1 as i32)) != 0, (*(info_smmu)).event_ring_doorbell_pa, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table), (((4 as i32)) as u64), ((1 as i32)) != 0, (((&raw mut (va))) as *mut u64))) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (357 as i32)) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (357 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (357 as i32));
                                                }
                                            }
                                        }
                                    }
                                    result = ((14 as i32)).wrapping_neg();
                                    break '__lbl_fail_write_scratch;
                                }
                            }
                        }
                    }
                    addr_low = ((va) as u32);
                    addr_high = ((((va) >> (((32 as i32)) as u32))) as u32);
                }
                if (((((*(ipa3_ctx)).platform_type) == ((0 as u32)))) && ((((is_smmu_enabled) as i32)) != 0)) {
                    if (((((*(info_smmu)).is_evt_rn_db_pcie_addr) as i32)) == ((1 as i32))) {
                        addr_low = (((*(info_smmu)).event_ring_doorbell_pa) as u32);
                        addr_high = (((((*(info_smmu)).event_ring_doorbell_pa) >> (((32 as i32)) as u32))) as u32);
                    }
                }
                if (!((is_smmu_enabled) != 0)) {
                    if (((((*(ipa3_ctx)).platform_type) == ((0 as u32)))) && (((((*(info)).is_evt_rn_db_pcie_addr) as i32)) != 0)) {
                        { let __old = addr_high; let __nv = (__old | ((((256 as i32)) as u32))); addr_high = __nv; __nv };
                    }
                } else {
                    if (((((*(ipa3_ctx)).platform_type) == ((0 as u32)))) && (((((*(info_smmu)).is_evt_rn_db_pcie_addr) as i32)) != 0)) {
                        { let __old = addr_high; let __nv = (__old | ((((256 as i32)) as u32))); addr_high = __nv; __nv };
                    }
                }
                gsi_wdi3_write_evt_ring_db((*(ep)).gsi_evt_ring_hdl, addr_low, addr_high);
                memset((((((&raw mut (ch_scratch))) as *mut gsi_channel_scratch)) as *mut core::ffi::c_void), (0 as i32), (24u64));
                gsi_wdi3_channel_scratch::__bf_set_update_rp_moderation_threshold((((&raw mut (ch_scratch).wdi3)) as *mut gsi_wdi3_channel_scratch), (((if ((((*(ipa3_ctx)).ipa_wdi_opt_dpath) as i32)) != 0 { (1 as i32) } else { (8 as i32) })) as u32));
                if ((((((dir) as i32)) == ((3 as i32)))) || (((((dir) as i32)) == ((5 as i32))))) {
                    if (!((is_smmu_enabled) != 0)) {
                        gsi_wdi3_channel_scratch::__bf_set_rx_pkt_offset((((&raw mut (ch_scratch).wdi3)) as *mut gsi_wdi3_channel_scratch), (((*(info)).pkt_offset) as u32));
                    } else {
                        gsi_wdi3_channel_scratch::__bf_set_rx_pkt_offset((((&raw mut (ch_scratch).wdi3)) as *mut gsi_wdi3_channel_scratch), (((*(info_smmu)).pkt_offset) as u32));
                    }
                    gsi_wdi3_channel_scratch::__bf_set_endp_metadata_reg_offset((((&raw mut (ch_scratch).wdi3)) as *mut gsi_wdi3_channel_scratch), { let __a: u32 = ipahal_get_reg_mn_ofst((((60 as i32)) as u32), (0 as u32), (((*(gsi_ep_info)).ipa_ep_num) as u32)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
                }
                if (!((is_smmu_enabled) != 0)) {
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d smmu disabled\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (425 as i32));
                            }
                        }
                    }
                    if (((((*(info)).is_txr_rn_db_pcie_addr) as i32)) == ((1 as i32))) {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d is_txr_rn_db_pcie_addr is PCIE addr\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (427 as i32));
                            }
                        }
                    } else {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d is_txr_rn_db_pcie_addr is DDR addr\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (429 as i32));
                            }
                        }
                    }
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d LSB 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (431 as i32), (((*(info)).transfer_ring_doorbell_pa) as u32));
                            }
                        }
                    }
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d MSB 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (433 as i32), (((((*(info)).transfer_ring_doorbell_pa) >> (((32 as i32)) as u32))) as u32));
                            }
                        }
                    }
                } else {
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d smmu eabled\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (435 as i32));
                            }
                        }
                    }
                    if (((((*(info_smmu)).is_txr_rn_db_pcie_addr) as i32)) == ((1 as i32))) {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d is_txr_rn_db_pcie_addr is PCIE addr\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (437 as i32));
                            }
                        }
                    } else {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d is_txr_rn_db_pcie_addr is DDR addr\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (439 as i32));
                            }
                        }
                    }
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d LSB 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (441 as i32), (((*(info_smmu)).transfer_ring_doorbell_pa) as u32));
                            }
                        }
                    }
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d MSB 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (443 as i32), (((((*(info_smmu)).transfer_ring_doorbell_pa) >> (((32 as i32)) as u32))) as u32));
                            }
                        }
                    }
                }
                if (!((is_smmu_enabled) != 0)) {
                    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (ch_scratch).wdi3)) as *mut gsi_wdi3_channel_scratch)).wifi_rp_address_low)) as *mut u32, (((*(info)).transfer_ring_doorbell_pa) as u32));
                    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (ch_scratch).wdi3)) as *mut gsi_wdi3_channel_scratch)).wifi_rp_address_high)) as *mut u32, (((((*(info)).transfer_ring_doorbell_pa) >> (((32 as i32)) as u32))) as u32));
                } else {
                    if ((((((dir) as i32)) == ((1 as i32)))) || (((((dir) as i32)) == ((2 as i32))))) {
                        if (ipa_create_gsi_smmu_mapping((if ((((dir) as i32)) == ((1 as i32))) { (11 as i32) } else { (15 as i32) }), ((1 as i32)) != 0, (*(info_smmu)).transfer_ring_doorbell_pa, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table), (((4 as i32)) as u64), ((1 as i32)) != 0, (((&raw mut (va))) as *mut u64))) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (458 as i32)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (458 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (458 as i32));
                                        }
                                    }
                                }
                            }
                            result = ((14 as i32)).wrapping_neg();
                            break '__lbl_fail_write_scratch;
                        }
                        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (ch_scratch).wdi3)) as *mut gsi_wdi3_channel_scratch)).wifi_rp_address_low)) as *mut u32, ((va) as u32));
                        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (ch_scratch).wdi3)) as *mut gsi_wdi3_channel_scratch)).wifi_rp_address_high)) as *mut u32, ((((va) >> (((32 as i32)) as u32))) as u32));
                    } else {
                        if ((((dir) as i32)) == ((4 as i32))) {
                            if (ipa_create_gsi_smmu_mapping((19 as i32), ((1 as i32)) != 0, (*(info_smmu)).transfer_ring_doorbell_pa, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table), (((4 as i32)) as u64), ((1 as i32)) != 0, (((&raw mut (va))) as *mut u64))) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (470 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (470 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (470 as i32));
                                            }
                                        }
                                    }
                                }
                                result = ((14 as i32)).wrapping_neg();
                                break '__lbl_fail_write_scratch;
                            }
                            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (ch_scratch).wdi3)) as *mut gsi_wdi3_channel_scratch)).wifi_rp_address_low)) as *mut u32, ((va) as u32));
                            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (ch_scratch).wdi3)) as *mut gsi_wdi3_channel_scratch)).wifi_rp_address_high)) as *mut u32, ((((va) >> (((32 as i32)) as u32))) as u32));
                        } else {
                            if ((((dir) as i32)) == ((3 as i32))) {
                                if (ipa_create_gsi_smmu_mapping((1 as i32), ((1 as i32)) != 0, (*(info_smmu)).transfer_ring_doorbell_pa, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table), (((4 as i32)) as u64), ((1 as i32)) != 0, (((&raw mut (va))) as *mut u64))) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (481 as i32)) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (481 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (481 as i32));
                                                }
                                            }
                                        }
                                    }
                                    result = ((14 as i32)).wrapping_neg();
                                    break '__lbl_fail_write_scratch;
                                }
                                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (ch_scratch).wdi3)) as *mut gsi_wdi3_channel_scratch)).wifi_rp_address_low)) as *mut u32, ((va) as u32));
                                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (ch_scratch).wdi3)) as *mut gsi_wdi3_channel_scratch)).wifi_rp_address_high)) as *mut u32, ((((va) >> (((32 as i32)) as u32))) as u32));
                            } else {
                                if (ipa_create_gsi_smmu_mapping((5 as i32), ((1 as i32)) != 0, (*(info_smmu)).transfer_ring_doorbell_pa, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table), (((4 as i32)) as u64), ((1 as i32)) != 0, (((&raw mut (va))) as *mut u64))) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (492 as i32)) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (492 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to get smmu mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (492 as i32));
                                                }
                                            }
                                        }
                                    }
                                    result = ((14 as i32)).wrapping_neg();
                                    break '__lbl_fail_write_scratch;
                                }
                                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (ch_scratch).wdi3)) as *mut gsi_wdi3_channel_scratch)).wifi_rp_address_low)) as *mut u32, ((va) as u32));
                                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (ch_scratch).wdi3)) as *mut gsi_wdi3_channel_scratch)).wifi_rp_address_high)) as *mut u32, ((((va) >> (((32 as i32)) as u32))) as u32));
                            }
                        }
                    }
                }
                if (((((*(ipa3_ctx)).platform_type) == ((0 as u32)))) && ((((is_smmu_enabled) as i32)) != 0)) {
                    if (((((*(info_smmu)).is_txr_rn_db_pcie_addr) as i32)) == ((1 as i32))) {
                        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (ch_scratch).wdi3)) as *mut gsi_wdi3_channel_scratch)).wifi_rp_address_low)) as *mut u32, (((*(info_smmu)).transfer_ring_doorbell_pa) as u32));
                        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (ch_scratch).wdi3)) as *mut gsi_wdi3_channel_scratch)).wifi_rp_address_high)) as *mut u32, (((((*(info_smmu)).transfer_ring_doorbell_pa) >> (((32 as i32)) as u32))) as u32));
                    }
                }
                if (!((is_smmu_enabled) != 0)) {
                    if (((((*(ipa3_ctx)).platform_type) == ((0 as u32)))) && (((((*(info)).is_txr_rn_db_pcie_addr) as i32)) != 0)) {
                        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (ch_scratch).wdi3)) as *mut gsi_wdi3_channel_scratch)).wifi_rp_address_high)) as *mut u32, ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (ch_scratch).wdi3)) as *mut gsi_wdi3_channel_scratch)).wifi_rp_address_high)) as *const u32)) | ((((256 as i32)) as u32))));
                    }
                } else {
                    if (((((*(ipa3_ctx)).platform_type) == ((0 as u32)))) && (((((*(info_smmu)).is_txr_rn_db_pcie_addr) as i32)) != 0)) {
                        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (ch_scratch).wdi3)) as *mut gsi_wdi3_channel_scratch)).wifi_rp_address_high)) as *mut u32, ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (ch_scratch).wdi3)) as *mut gsi_wdi3_channel_scratch)).wifi_rp_address_high)) as *const u32)) | ((((256 as i32)) as u32))));
                    }
                }
                if ((ipa_get_wdi_version()) == ((3 as i32))) {
                    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (ch_scratch).wdi3_v2)) as *mut gsi_wdi3_v2_channel_scratch)).wifi_rp_address_high)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (ch_scratch).wdi3)) as *mut gsi_wdi3_channel_scratch)).wifi_rp_address_high)) as *const u32));
                    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (ch_scratch).wdi3_v2)) as *mut gsi_wdi3_v2_channel_scratch)).wifi_rp_address_low)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (ch_scratch).wdi3)) as *mut gsi_wdi3_channel_scratch)).wifi_rp_address_low)) as *const u32));
                    gsi_wdi3_v2_channel_scratch::__bf_set_update_rp_moderation_threshold((((&raw mut (ch_scratch).wdi3_v2)) as *mut gsi_wdi3_v2_channel_scratch), gsi_wdi3_channel_scratch::__bf_get_update_rp_moderation_threshold((((&raw mut (ch_scratch).wdi3)) as *const gsi_wdi3_channel_scratch)));
                    if ((((dir) as i32)) == ((3 as i32))) {
                        gsi_wdi3_v2_channel_scratch::__bf_set_rx_pkt_offset((((&raw mut (ch_scratch).wdi3_v2)) as *mut gsi_wdi3_v2_channel_scratch), gsi_wdi3_channel_scratch::__bf_get_rx_pkt_offset((((&raw mut (ch_scratch).wdi3)) as *const gsi_wdi3_channel_scratch)));
                        gsi_wdi3_v2_channel_scratch::__bf_set_endp_metadata_reg_offset((((&raw mut (ch_scratch).wdi3_v2)) as *mut gsi_wdi3_v2_channel_scratch), gsi_wdi3_channel_scratch::__bf_get_endp_metadata_reg_offset((((&raw mut (ch_scratch).wdi3)) as *const gsi_wdi3_channel_scratch)));
                    } else {
                        if (is_smmu_enabled) != 0 {
                            if (((((*(info_smmu)).rx_bank_id) as i32)) > ((63 as i32))) {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d Incorrect bank id value %d Exceeding the 6bit range\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (566 as i32), (((*(info_smmu)).rx_bank_id) as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Incorrect bank id value %d Exceeding the 6bit range\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (566 as i32), (((*(info_smmu)).rx_bank_id) as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Incorrect bank id value %d Exceeding the 6bit range\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (566 as i32), (((*(info_smmu)).rx_bank_id) as i32));
                                            }
                                        }
                                    }
                                }
                                break '__lbl_fail_write_scratch;
                            }
                            gsi_wdi3_v2_channel_scratch::__bf_set_bank_id((((&raw mut (ch_scratch).wdi3_v2)) as *mut gsi_wdi3_v2_channel_scratch), (((*(info_smmu)).rx_bank_id) as u32));
                        } else {
                            if (((((*(info)).rx_bank_id) as i32)) > ((63 as i32))) {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d Incorrect bank id value %d Exceeding the 6bit range\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (573 as i32), (((*(info)).rx_bank_id) as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Incorrect bank id value %d Exceeding the 6bit range\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (573 as i32), (((*(info)).rx_bank_id) as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Incorrect bank id value %d Exceeding the 6bit range\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (573 as i32), (((*(info)).rx_bank_id) as i32));
                                            }
                                        }
                                    }
                                }
                                break '__lbl_fail_write_scratch;
                            }
                            gsi_wdi3_v2_channel_scratch::__bf_set_bank_id((((&raw mut (ch_scratch).wdi3_v2)) as *mut gsi_wdi3_v2_channel_scratch), (((*(info)).rx_bank_id) as u32));
                        }
                    }
                    gsi_wdi3_v2_channel_scratch::__bf_set_qmap_id((((&raw mut (ch_scratch).wdi3_v2)) as *mut gsi_wdi3_v2_channel_scratch), (0 as u32));
                    gsi_wdi3_v2_channel_scratch::__bf_set_reserved1((((&raw mut (ch_scratch).wdi3_v2)) as *mut gsi_wdi3_v2_channel_scratch), (0 as u32));
                    gsi_wdi3_v2_channel_scratch::__bf_set_reserved2((((&raw mut (ch_scratch).wdi3_v2)) as *mut gsi_wdi3_v2_channel_scratch), (0 as u32));
                }
                result = gsi_write_channel_scratch((*(ep)).gsi_chan_hdl, ch_scratch);
                if ((result) != ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed to write evt ring scratch\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (588 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to write evt ring scratch\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (588 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to write evt ring scratch\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_wdi3_gsi_channel\0".as_ptr()) as *const u8), (588 as i32));
                                }
                            }
                        }
                    }
                    break '__lbl_fail_write_scratch;
                }
                return (0 as i32);
            } // label: fail_write_scratch
            gsi_dealloc_channel((*(ep)).gsi_chan_hdl);
            (*(ep)).gsi_chan_hdl = (((!((0 as i32)))) as u64);
        } // label: fail_get_gsi_ep_info
        gsi_dealloc_evt_ring((*(ep)).gsi_evt_ring_hdl);
        (*(ep)).gsi_evt_ring_hdl = (((!((0 as i32)))) as u64);
    } // label: fail_smmu_mapping
    ipa3_release_wdi3_gsi_smmu_mappings(dir);
    return result;
    0 as i32
}

// source line 604
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_setup_wlan_ctrl_ready_req() {
    let mut wlan_ctrl_ready_req: ipa_wlan_opt_dp_set_wlan_ctrl_ready_req_msg_v01 = core::mem::zeroed::<ipa_wlan_opt_dp_set_wlan_ctrl_ready_req_msg_v01>();
    let mut ipa_ep_idx_rx: i32 = 0 as i32;
    let mut ipa_ep_idx_tx: i32 = 0 as i32;
    let mut q6_rtng_table_index: u32 = 0 as u32;
    ipa_ep_idx_rx = ipa_get_ep_mapping((((12 as i32)) as u32));
    ipa_ep_idx_tx = ipa_get_ep_mapping((((13 as i32)) as u32));
    memset((((((&raw mut (wlan_ctrl_ready_req))) as *mut ipa_wlan_opt_dp_set_wlan_ctrl_ready_req_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    spin_lock((((&raw mut (*(ipa3_ctx)).disconnect_lock)) as *mut spinlock));
    if (((((((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx_rx) as isize))).valid) != 0) && ((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx_tx) as isize))).valid) != 0))) && ((!((atomic_read((((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx_rx) as isize))).disconnect_in_progress)) as *mut atomic_t)) as *const atomic_t))) != 0))))) && ((!((atomic_read((((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx_tx) as isize))).disconnect_in_progress)) as *mut atomic_t)) as *const atomic_t))) != 0)))) {
        (wlan_ctrl_ready_req).wlan_ready = (((1 as i32)) as u8);
        (wlan_ctrl_ready_req).dest_wlan_endp_id = ((ipa_ep_idx_tx) as u32);
        (wlan_ctrl_ready_req).src_wlan_endp_id = ((ipa_ep_idx_rx) as u32);
        (wlan_ctrl_ready_req).dest_apps_endp_id = ((ipa_get_ep_mapping((((33 as i32)) as u32))) as u32);
    }
    spin_unlock((((&raw mut (*(ipa3_ctx)).disconnect_lock)) as *mut spinlock));
    if (((((((((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx_rx) as isize))).valid) != 0) && ((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx_tx) as isize))).valid) != 0))) && ((!((atomic_read((((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx_rx) as isize))).disconnect_in_progress)) as *mut atomic_t)) as *const atomic_t))) != 0))))) && ((!((atomic_read((((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx_tx) as isize))).disconnect_in_progress)) as *mut atomic_t)) as *const atomic_t))) != 0))))) && (((((wlan_ctrl_ready_req).wlan_ready) as i32)) != 0)) {
        ipa3_handle_ipa_wlan_opt_dp_set_wlan_ctrl_ready_req((((&raw mut (wlan_ctrl_ready_req))) as *mut ipa_wlan_opt_dp_set_wlan_ctrl_ready_req_msg_v01), (((&raw mut (q6_rtng_table_index))) as *mut u32));
        ipa3_install_dl_opt_wdi_dpath_flt_rules(((ipa_ep_idx_rx) as u32), q6_rtng_table_index);
    }
}

// source line 641
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_conn_wdi3_pipes(mut r#in: *mut ipa_wdi_conn_in_params, mut out: *mut ipa_wdi_conn_out_params, mut wdi_notify: Option<unsafe extern "C" fn(u32, *mut core::ffi::c_void)>) -> i32 {
    let mut rx_client: u32 = 0 as u32;
    let mut tx_client: u32 = 0 as u32;
    let mut tx1_client: u32 = 0 as u32;
    let mut ep_rx: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut ep_tx: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut ep_tx1: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut wlan_ctrl_ready_req: ipa_wlan_opt_dp_set_wlan_ctrl_ready_req_msg_v01 = core::mem::zeroed::<ipa_wlan_opt_dp_set_wlan_ctrl_ready_req_msg_v01>();
    let mut ipa_ep_idx_rx: i32 = 0 as i32;
    let mut ipa_ep_idx_tx: i32 = 0 as i32;
    let mut ipa_ep_idx_tx1: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    let mut gsi_db_addr_low: u32 = 0 as u32;
    let mut gsi_db_addr_high: u32 = 0 as u32;
    let mut db_addr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut evt_ring_db_addr_low: u32 = 0 as u32;
    let mut evt_ring_db_addr_high: u32 = 0 as u32;
    let mut db_val: u32 = 0 as u32;
    let mut rx_dir: u8 = 0 as u8;
    let mut tx_dir: u8 = 0 as u8;
    let mut q6_rtng_table_index: u32 = 0 as u32;
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__2: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_fail: {
        ipa_ep_idx_tx1 = ((1 as i32)).wrapping_neg();
        result = (0 as i32);
        db_val = (0 as u32);
        if ((ipa_get_wdi_version()) < ((2 as i32))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d wdi3 over uc offload not supported\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (664 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d wdi3 over uc offload not supported\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (664 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d wdi3 over uc offload not supported\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (664 as i32));
                        }
                    }
                }
            }
            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_wdi3_i_91();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
            return ((14 as i32)).wrapping_neg();
        }
        if ((((r#in) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wdi_conn_in_params)))) || (((out) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wdi_conn_out_params))))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d invalid input\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (670 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid input\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (670 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid input\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (670 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if (((((*(r#in)).is_smmu_enabled) as i32)) == ((0 as i32))) {
            rx_client = (((*(r#in)).u_rx).rx).client;
            tx_client = (((*(r#in)).u_tx).tx).client;
        } else {
            rx_client = (((*(r#in)).u_rx).rx_smmu).client;
            tx_client = (((*(r#in)).u_tx).tx_smmu).client;
        }
        ipa_ep_idx_rx = ipa_get_ep_mapping(rx_client);
        ipa_ep_idx_tx = ipa_get_ep_mapping(tx_client);
        if ((((ipa_ep_idx_rx) == (((1 as i32)).wrapping_neg()))) || (((ipa_ep_idx_tx) == (((1 as i32)).wrapping_neg())))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to alloc EP.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (686 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to alloc EP.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (686 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to alloc EP.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (686 as i32));
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        if ((((((ipa_ep_idx_rx) as u32)) >= (ipa3_get_max_num_pipes()))) || (((((ipa_ep_idx_tx) as u32)) >= (ipa3_get_max_num_pipes())))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d ep out of range.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (691 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ep out of range.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (691 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ep out of range.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (691 as i32));
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        ep_rx = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx_rx) as isize))) as *mut ipa3_ep_context);
        ep_tx = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx_tx) as isize))) as *mut ipa3_ep_context);
        if ((((*(ep_rx)).valid) != 0) || (((*(ep_tx)).valid) != 0)) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d EP already allocated.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (699 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d EP already allocated.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (699 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d EP already allocated.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (699 as i32));
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        memset(((ep_rx) as *mut core::ffi::c_void), (0 as i32), (472 as u64));
        memset(((ep_tx) as *mut core::ffi::c_void), (0 as i32), (472 as u64));
        if ((((((*(r#in)).is_tx1_used) as i32)) != 0) && (((((*(ipa3_ctx)).is_wdi3_tx1_needed) as i32)) != 0)) {
            tx1_client = (if ((((*(r#in)).is_smmu_enabled) as i32)) != 0 { (((*(r#in)).u_tx1).tx_smmu).client } else { (((*(r#in)).u_tx1).tx).client });
            ipa_ep_idx_tx1 = ipa_get_ep_mapping(tx1_client);
            if ((((ipa_ep_idx_tx1) == (((1 as i32)).wrapping_neg()))) || (((ipa_ep_idx_tx1) >= ((31 as i32))))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d fail to alloc ep2 tx clnt %d not supprtd %d\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (715 as i32), tx1_client, ipa_ep_idx_tx1) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to alloc ep2 tx clnt %d not supprtd %d\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (715 as i32), tx1_client, ipa_ep_idx_tx1);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to alloc ep2 tx clnt %d not supprtd %d\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (715 as i32), tx1_client, ipa_ep_idx_tx1);
                            }
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            } else {
                ep_tx1 = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx_tx1) as isize))) as *mut ipa3_ep_context);
                if ((*(ep_tx1)).valid) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d EP already allocated.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (720 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d EP already allocated.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (720 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d EP already allocated.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (720 as i32));
                                }
                            }
                        }
                    }
                    return ((14 as i32)).wrapping_neg();
                }
            }
            memset(((ep_tx1) as *mut core::ffi::c_void), (0 as i32), (472 as u64));
        }
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (727 as i32);
            (log_info).r#type = (((1 as i32)) as u32);
            (log_info).id_string = ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8);
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        if (wdi_notify).is_some() {
            ((*(ipa3_ctx)).uc_wdi_ctx).stats_notify = wdi_notify;
        } else {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d wdi_notify is null\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (733 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d wdi_notify is null\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (733 as i32));
                    }
                }
            }
        }
        (*(ep_rx)).valid = (1 as i32);
        (*(ep_rx)).client = rx_client;
        result = ipa3_disable_data_path(((ipa_ep_idx_rx) as u32));
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d disable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (742 as i32), result, ipa_ep_idx_rx) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d disable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (742 as i32), result, ipa_ep_idx_rx);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d disable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (742 as i32), result, ipa_ep_idx_rx);
                        }
                    }
                }
            }
            {
                (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *mut u8) });
                (log_info__1).line = (743 as i32);
                (log_info__1).r#type = (((1 as i32)) as u32);
                (log_info__1).id_string = ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8);
                ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
            }
            return ((14 as i32)).wrapping_neg();
        }
        (*(ep_rx)).client_notify = (*(r#in)).notify;
        (*(ep_rx)).r#priv = (*(r#in)).r#priv;
        if (((((*(r#in)).is_smmu_enabled) as i32)) == ((0 as i32))) {
            memcpy((((((&raw mut (*(ep_rx)).cfg)) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (((((&raw mut (((*(r#in)).u_rx).rx).ipa_ep_cfg)) as *mut ipa_ep_cfg)) as *const core::ffi::c_void), (192u64));
        } else {
            memcpy((((((&raw mut (*(ep_rx)).cfg)) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (((((&raw mut (((*(r#in)).u_rx).rx_smmu).ipa_ep_cfg)) as *mut ipa_ep_cfg)) as *const core::ffi::c_void), (192u64));
        }
        if (*(ipa3_ctx)).ipa_wdi_opt_dpath {
            (((*(ep_rx)).cfg).cfg).frag_offload_en = ((1 as i32)) != 0;
            ((*(ep_rx)).status).status_en = ((1 as i32)) != 0;
            ((*(ep_rx)).status).status_ep = ((ipa_get_ep_mapping((((53 as i32)) as u32))) as u8);
            ((*(ep_rx)).status).status_pkt_suppress = (((1 as i32)) as u8);
        }
        if (ipa3_cfg_ep(((ipa_ep_idx_rx) as u32), (((((&raw mut (*(ep_rx)).cfg)) as *mut ipa_ep_cfg)) as *const ipa_ep_cfg))) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to setup rx pipe cfg\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (765 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to setup rx pipe cfg\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (765 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to setup rx pipe cfg\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (765 as i32));
                        }
                    }
                }
            }
            result = ((14 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        if (ipa3_cfg_ep_status(((ipa_ep_idx_rx) as u32), (((((&raw mut (*(ep_rx)).status)) as *mut ipahal_reg_ep_cfg_status)) as *const ipahal_reg_ep_cfg_status))) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to configure status of EP.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (771 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to configure status of EP.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (771 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to configure status of EP.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (771 as i32));
                        }
                    }
                }
            }
            break '__lbl_fail;
        }
        rx_dir = (((if ((rx_client) == ((((12 as i32)) as u32))) { (3 as i32) } else { (5 as i32) })) as u8);
        if (ipa3_setup_wdi3_gsi_channel((((*(r#in)).is_smmu_enabled) as u8), (((&raw mut ((*(r#in)).u_rx).rx)) as *mut ipa_wdi_pipe_setup_info), (((&raw mut ((*(r#in)).u_rx).rx_smmu)) as *mut ipa_wdi_pipe_setup_info_smmu), rx_dir, ep_rx)) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to setup wdi3 gsi rx channel\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (782 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to setup wdi3 gsi rx channel\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (782 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to setup wdi3 gsi rx channel\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (782 as i32));
                        }
                    }
                }
            }
            result = ((14 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        if (gsi_query_channel_db_addr((*(ep_rx)).gsi_chan_hdl, (((&raw mut (gsi_db_addr_low))) as *mut u32), (((&raw mut (gsi_db_addr_high))) as *mut u32))) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d failed to query gsi rx db addr\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (788 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to query gsi rx db addr\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (788 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to query gsi rx db addr\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (788 as i32));
                        }
                    }
                }
            }
            result = ((14 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        (*(out)).rx_uc_db_pa = ((gsi_db_addr_low) as u64);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d out->rx_uc_db_pa %llu\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (794 as i32), (*(out)).rx_uc_db_pa);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d out->rx_uc_db_pa %llu\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (794 as i32), (*(out)).rx_uc_db_pa);
                    }
                }
            }
        }
        ipa3_install_dflt_flt_rules(((ipa_ep_idx_rx) as u32));
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client %d (ep: %d) connected\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (798 as i32), rx_client, ipa_ep_idx_rx);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client %d (ep: %d) connected\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (798 as i32), rx_client, ipa_ep_idx_rx);
                    }
                }
            }
        }
        (*(ep_tx)).valid = (1 as i32);
        (*(ep_tx)).client = tx_client;
        result = ipa3_disable_data_path(((ipa_ep_idx_tx) as u32));
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d disable data path failed res=%d ep=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (806 as i32), result, ipa_ep_idx_tx) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d disable data path failed res=%d ep=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (806 as i32), result, ipa_ep_idx_tx);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d disable data path failed res=%d ep=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (806 as i32), result, ipa_ep_idx_tx);
                        }
                    }
                }
            }
            result = ((14 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        if (((((*(r#in)).is_smmu_enabled) as i32)) == ((0 as i32))) {
            memcpy((((((&raw mut (*(ep_tx)).cfg)) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (((((&raw mut (((*(r#in)).u_tx).tx).ipa_ep_cfg)) as *mut ipa_ep_cfg)) as *const core::ffi::c_void), (192u64));
        } else {
            memcpy((((((&raw mut (*(ep_tx)).cfg)) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (((((&raw mut (((*(r#in)).u_tx).tx_smmu).ipa_ep_cfg)) as *mut ipa_ep_cfg)) as *const core::ffi::c_void), (192u64));
        }
        (((*(ep_tx)).cfg).aggr).aggr_en = (((1 as i32)) as u32);
        (((*(ep_tx)).cfg).aggr).aggr = (((4 as i32)) as u32);
        (((*(ep_tx)).cfg).aggr).aggr_byte_limit = (((2 as i32)) as u32);
        (((*(ep_tx)).cfg).aggr).aggr_pkt_limit = (((1 as i32)) as u32);
        (((*(ep_tx)).cfg).aggr).aggr_hard_byte_limit_en = (((1 as i32)) as u32);
        if (ipa3_cfg_ep(((ipa_ep_idx_tx) as u32), (((((&raw mut (*(ep_tx)).cfg)) as *mut ipa_ep_cfg)) as *const ipa_ep_cfg))) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to setup tx pipe cfg\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (824 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to setup tx pipe cfg\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (824 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to setup tx pipe cfg\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (824 as i32));
                        }
                    }
                }
            }
            result = ((14 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        tx_dir = (((if ((tx_client) == ((((13 as i32)) as u32))) { (1 as i32) } else { (4 as i32) })) as u8);
        if (ipa3_setup_wdi3_gsi_channel((((*(r#in)).is_smmu_enabled) as u8), (((&raw mut ((*(r#in)).u_tx).tx)) as *mut ipa_wdi_pipe_setup_info), (((&raw mut ((*(r#in)).u_tx).tx_smmu)) as *mut ipa_wdi_pipe_setup_info_smmu), tx_dir, ep_tx)) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to setup wdi3 gsi tx channel\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (836 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to setup wdi3 gsi tx channel\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (836 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to setup wdi3 gsi tx channel\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (836 as i32));
                        }
                    }
                }
            }
            result = ((14 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        if (gsi_query_channel_db_addr((*(ep_tx)).gsi_chan_hdl, (((&raw mut (gsi_db_addr_low))) as *mut u32), (((&raw mut (gsi_db_addr_high))) as *mut u32))) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d failed to query gsi tx db addr\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (842 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to query gsi tx db addr\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (842 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to query gsi tx db addr\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (842 as i32));
                        }
                    }
                }
            }
            result = ((14 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        (*(out)).tx_uc_db_pa = ((gsi_db_addr_low) as u64);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d out->tx_uc_db_pa %llu\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (848 as i32), (*(out)).tx_uc_db_pa);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d out->tx_uc_db_pa %llu\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (848 as i32), (*(out)).tx_uc_db_pa);
                    }
                }
            }
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client %d (ep: %d) connected\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (850 as i32), tx_client, ipa_ep_idx_tx);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client %d (ep: %d) connected\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (850 as i32), tx_client, ipa_ep_idx_tx);
                    }
                }
            }
        }
        gsi_query_evt_ring_db_addr((*(ep_rx)).gsi_evt_ring_hdl, (((&raw mut (evt_ring_db_addr_low))) as *mut u32), (((&raw mut (evt_ring_db_addr_high))) as *mut u32));
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d evt_ring_hdl %lu, db_addr_low %u db_addr_high %u\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (857 as i32), (*(ep_rx)).gsi_evt_ring_hdl, evt_ring_db_addr_low, evt_ring_db_addr_high);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d evt_ring_hdl %lu, db_addr_low %u db_addr_high %u\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (857 as i32), (*(ep_rx)).gsi_evt_ring_hdl, evt_ring_db_addr_low, evt_ring_db_addr_high);
                    }
                }
            }
        }
        db_addr = __ioremap_prot(((evt_ring_db_addr_low) as u64), (((4 as i32)) as u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
        db_val = ((((*(ep_rx)).gsi_mem_info).evt_ring_base_addr) as u32);
        { let __old = db_val; let __nv = __old.wrapping_add((if ((((*(r#in)).is_smmu_enabled) as i32)) != 0 { (((*(r#in)).u_rx).rx_smmu).event_ring_size } else { (((*(r#in)).u_rx).rx).event_ring_size })); db_val = __nv; __nv };
        { let __old = db_val; let __nv = __old.wrapping_add((((8 as i32)) as u32)); db_val = __nv; __nv };
        iowrite32(db_val, ((db_addr) as *mut core::ffi::c_void));
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d RX base_addr 0x%llx evt wp val: 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (875 as i32), ((*(ep_rx)).gsi_mem_info).evt_ring_base_addr, db_val);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d RX base_addr 0x%llx evt wp val: 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (875 as i32), ((*(ep_rx)).gsi_mem_info).evt_ring_base_addr, db_val);
                    }
                }
            }
        }
        gsi_query_evt_ring_db_addr((*(ep_tx)).gsi_evt_ring_hdl, (((&raw mut (evt_ring_db_addr_low))) as *mut u32), (((&raw mut (evt_ring_db_addr_high))) as *mut u32));
        db_addr = __ioremap_prot(((evt_ring_db_addr_low) as u64), (((4 as i32)) as u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
        db_val = ((((*(ep_tx)).gsi_mem_info).evt_ring_base_addr) as u32);
        { let __old = db_val; let __nv = __old.wrapping_add((if ((((*(r#in)).is_smmu_enabled) as i32)) != 0 { (((*(r#in)).u_tx).tx_smmu).event_ring_size } else { (((*(r#in)).u_tx).tx).event_ring_size })); db_val = __nv; __nv };
        { let __old = db_val; let __nv = __old.wrapping_add((((if (((*(ipa3_ctx)).ipa_hw_type) >= ((((19 as i32)) as u32))) { (32 as i32) } else { (16 as i32) })) as u32)); db_val = __nv; __nv };
        iowrite32(db_val, ((db_addr) as *mut core::ffi::c_void));
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d db_addr %u  TX base_addr 0x%llx evt wp val: 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (898 as i32), evt_ring_db_addr_low, ((*(ep_tx)).gsi_mem_info).evt_ring_base_addr, db_val);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d db_addr %u  TX base_addr 0x%llx evt wp val: 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (898 as i32), evt_ring_db_addr_low, ((*(ep_tx)).gsi_mem_info).evt_ring_base_addr, db_val);
                    }
                }
            }
        }
        if ((((((*(ipa3_ctx)).ipa_wdi_opt_dpath) as i32)) != 0) && ((((ipa_wdi_opt_dpath_ctrl_enabled((0 as u32))) as i32)) != 0)) {
            memset((((((&raw mut (wlan_ctrl_ready_req))) as *mut ipa_wlan_opt_dp_set_wlan_ctrl_ready_req_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (16u64));
            (wlan_ctrl_ready_req).wlan_ready = (((1 as i32)) as u8);
            (wlan_ctrl_ready_req).dest_wlan_endp_id = ((ipa_ep_idx_tx) as u32);
            (wlan_ctrl_ready_req).src_wlan_endp_id = ((ipa_ep_idx_rx) as u32);
            (wlan_ctrl_ready_req).dest_apps_endp_id = ((ipa_get_ep_mapping((((33 as i32)) as u32))) as u32);
            ipa3_handle_ipa_wlan_opt_dp_set_wlan_ctrl_ready_req((((&raw mut (wlan_ctrl_ready_req))) as *mut ipa_wlan_opt_dp_set_wlan_ctrl_ready_req_msg_v01), (((&raw mut (q6_rtng_table_index))) as *mut u32));
            ipa3_install_dl_opt_wdi_dpath_flt_rules(((ipa_ep_idx_rx) as u32), q6_rtng_table_index);
        }
        if ((((((((((*(r#in)).is_tx1_used) as i32)) != 0) && (((((*(ipa3_ctx)).is_wdi3_tx1_needed) as i32)) != 0))) && (((ipa_ep_idx_tx1) != (((1 as i32)).wrapping_neg()))))) && (((ipa_ep_idx_tx1) < ((31 as i32))))) {
            (*(ep_tx1)).valid = (1 as i32);
            (*(ep_tx1)).client = tx1_client;
            result = ipa3_disable_data_path(((ipa_ep_idx_tx1) as u32));
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d disable data path failed res=%d ep=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (925 as i32), result, ipa_ep_idx_tx1) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d disable data path failed res=%d ep=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (925 as i32), result, ipa_ep_idx_tx1);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d disable data path failed res=%d ep=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (925 as i32), result, ipa_ep_idx_tx1);
                            }
                        }
                    }
                }
                result = ((14 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
            if (((((*(r#in)).is_smmu_enabled) as i32)) == ((0 as i32))) {
                memcpy((((((&raw mut (*(ep_tx1)).cfg)) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (((((&raw mut (((*(r#in)).u_tx1).tx).ipa_ep_cfg)) as *mut ipa_ep_cfg)) as *const core::ffi::c_void), (192u64));
            } else {
                memcpy((((((&raw mut (*(ep_tx1)).cfg)) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (((((&raw mut (((*(r#in)).u_tx1).tx_smmu).ipa_ep_cfg)) as *mut ipa_ep_cfg)) as *const core::ffi::c_void), (192u64));
            }
            (((*(ep_tx1)).cfg).aggr).aggr_en = (((1 as i32)) as u32);
            (((*(ep_tx1)).cfg).aggr).aggr = (((4 as i32)) as u32);
            (((*(ep_tx1)).cfg).aggr).aggr_byte_limit = (((2 as i32)) as u32);
            (((*(ep_tx1)).cfg).aggr).aggr_pkt_limit = (((1 as i32)) as u32);
            (((*(ep_tx1)).cfg).aggr).aggr_hard_byte_limit_en = (((1 as i32)) as u32);
            if (ipa3_cfg_ep(((ipa_ep_idx_tx1) as u32), (((((&raw mut (*(ep_tx1)).cfg)) as *mut ipa_ep_cfg)) as *const ipa_ep_cfg))) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d fail to setup tx pipe cfg\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (943 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to setup tx pipe cfg\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (943 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to setup tx pipe cfg\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (943 as i32));
                            }
                        }
                    }
                }
                result = ((14 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
            if (ipa3_setup_wdi3_gsi_channel((((*(r#in)).is_smmu_enabled) as u8), (((&raw mut ((*(r#in)).u_tx1).tx)) as *mut ipa_wdi_pipe_setup_info), (((&raw mut ((*(r#in)).u_tx1).tx_smmu)) as *mut ipa_wdi_pipe_setup_info_smmu), (((2 as i32)) as u8), ep_tx1)) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d fail to setup wdi3 gsi tx1 channel\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (952 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to setup wdi3 gsi tx1 channel\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (952 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to setup wdi3 gsi tx1 channel\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (952 as i32));
                            }
                        }
                    }
                }
                result = ((14 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
            if (gsi_query_channel_db_addr((*(ep_tx1)).gsi_chan_hdl, (((&raw mut (gsi_db_addr_low))) as *mut u32), (((&raw mut (gsi_db_addr_high))) as *mut u32))) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed to query gsi tx1 db addr\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (959 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to query gsi tx1 db addr\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (959 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to query gsi tx1 db addr\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (959 as i32));
                            }
                        }
                    }
                }
                result = ((14 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
            (*(out)).tx1_uc_db_pa = ((gsi_db_addr_low) as u64);
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d out->tx1_uc_db_pa %llu\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (966 as i32), (*(out)).tx1_uc_db_pa);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d out->tx1_uc_db_pa %llu\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (966 as i32), (*(out)).tx1_uc_db_pa);
                        }
                    }
                }
            }
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client %d (ep: %d) connected\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (968 as i32), tx1_client, ipa_ep_idx_tx1);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client %d (ep: %d) connected\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (968 as i32), tx1_client, ipa_ep_idx_tx1);
                        }
                    }
                }
            }
            gsi_query_evt_ring_db_addr((*(ep_tx1)).gsi_evt_ring_hdl, (((&raw mut (evt_ring_db_addr_low))) as *mut u32), (((&raw mut (evt_ring_db_addr_high))) as *mut u32));
            db_addr = __ioremap_prot(((evt_ring_db_addr_low) as u64), (((4 as i32)) as u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
            db_val = ((((*(ep_tx1)).gsi_mem_info).evt_ring_base_addr) as u32);
            { let __old = db_val; let __nv = __old.wrapping_add((if ((((*(r#in)).is_smmu_enabled) as i32)) != 0 { (((*(r#in)).u_tx1).tx_smmu).event_ring_size } else { (((*(r#in)).u_tx1).tx).event_ring_size })); db_val = __nv; __nv };
            { let __old = db_val; let __nv = __old.wrapping_add((((16 as i32)) as u32)); db_val = __nv; __nv };
            iowrite32(db_val, ((db_addr) as *mut core::ffi::c_void));
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d db_addr %u  TX1 base_addr 0x%llx evt wp val: 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (991 as i32), evt_ring_db_addr_low, ((*(ep_tx1)).gsi_mem_info).evt_ring_base_addr, db_val);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d db_addr %u  TX1 base_addr 0x%llx evt wp val: 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8), (991 as i32), evt_ring_db_addr_low, ((*(ep_tx1)).gsi_mem_info).evt_ring_base_addr, db_val);
                        }
                    }
                }
            }
        }
    } // label: fail
    {
        (log_info__2).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *mut u8) });
        (log_info__2).line = (995 as i32);
        (log_info__2).r#type = (((1 as i32)) as u32);
        (log_info__2).id_string = ((b"ipa3_conn_wdi3_pipes\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info__2))) as *mut ipa_active_client_logging_info));
    }
    return result;
    0 as i32
}

// source line 1000
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_disconn_wdi3_pipes(mut ipa_ep_idx_tx: i32, mut ipa_ep_idx_rx: i32, mut ipa_ep_idx_tx1: i32) -> i32 {
    let mut ep_tx: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut ep_rx: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut ep_tx1: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut wlan_ctrl_ready_req: ipa_wlan_opt_dp_set_wlan_ctrl_ready_req_msg_v01 = core::mem::zeroed::<ipa_wlan_opt_dp_set_wlan_ctrl_ready_req_msg_v01>();
    let mut rx_client: u32 = 0 as u32;
    let mut tx_client: u32 = 0 as u32;
    let mut result: i32 = 0 as i32;
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_exit: {
        result = (0 as i32);
        if ((ipa_get_wdi_version()) < ((2 as i32))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d wdi3 over uc offload not supported\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1011 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d wdi3 over uc offload not supported\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1011 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d wdi3 over uc offload not supported\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1011 as i32));
                        }
                    }
                }
            }
            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_wdi3_i_92();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
            return ((14 as i32)).wrapping_neg();
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ep_tx = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1016 as i32), ipa_ep_idx_tx);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ep_tx = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1016 as i32), ipa_ep_idx_tx);
                    }
                }
            }
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ep_rx = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1017 as i32), ipa_ep_idx_rx);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ep_rx = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1017 as i32), ipa_ep_idx_rx);
                    }
                }
            }
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ep_tx1 = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1018 as i32), ipa_ep_idx_tx1);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ep_tx1 = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1018 as i32), ipa_ep_idx_tx1);
                    }
                }
            }
        }
        if ((((((((ipa_ep_idx_tx) < ((0 as i32)))) || (((((ipa_ep_idx_tx) as u32)) >= (ipa3_get_max_num_pipes()))))) || (((ipa_ep_idx_rx) < ((0 as i32)))))) || (((((ipa_ep_idx_rx) as u32)) >= (ipa3_get_max_num_pipes())))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d invalid ipa ep index\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1023 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid ipa ep index\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1023 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid ipa ep index\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1023 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        ep_tx = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx_tx) as isize))) as *mut ipa3_ep_context);
        ep_rx = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx_rx) as isize))) as *mut ipa3_ep_context);
        rx_client = ipa3_get_client_mapping(ipa_ep_idx_rx);
        tx_client = ipa3_get_client_mapping(ipa_ep_idx_tx);
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (1031 as i32);
            (log_info).r#type = (0 as u32);
            (log_info).id_string = (if ((((ipa3_get_client_mapping(ipa_ep_idx_tx)) < ((0 as u32)))) || (((ipa3_get_client_mapping(ipa_ep_idx_tx)) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(ipa_ep_idx_tx)) as isize)) });
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        if ((ipa_ep_idx_tx1) >= ((0 as i32))) {
            ep_tx1 = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx_tx1) as isize))) as *mut ipa3_ep_context);
            result = ipa3_reset_gsi_channel(((ipa_ep_idx_tx1) as u32));
            if ((result) != ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed to reset gsi channel: %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1038 as i32), result) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to reset gsi channel: %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1038 as i32), result);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to reset gsi channel: %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1038 as i32), result);
                            }
                        }
                    }
                }
                break '__lbl_exit;
            }
            result = gsi_reset_evt_ring((*(ep_tx1)).gsi_evt_ring_hdl);
            if ((result) != ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed to reset evt ring: %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1043 as i32), result) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to reset evt ring: %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1043 as i32), result);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to reset evt ring: %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1043 as i32), result);
                            }
                        }
                    }
                }
                break '__lbl_exit;
            }
            result = ipa3_release_gsi_channel(((ipa_ep_idx_tx1) as u32));
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed to release gsi channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1048 as i32), result) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to release gsi channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1048 as i32), result);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to release gsi channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1048 as i32), result);
                            }
                        }
                    }
                }
                break '__lbl_exit;
            }
            ipa3_release_wdi3_gsi_smmu_mappings((((2 as i32)) as u8));
            memset(((ep_tx1) as *mut core::ffi::c_void), (0 as i32), (480u64));
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d tx client (ep: %d) disconnected\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1054 as i32), ipa_ep_idx_tx1);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d tx client (ep: %d) disconnected\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1054 as i32), ipa_ep_idx_tx1);
                        }
                    }
                }
            }
        }
        result = ipa3_reset_gsi_channel(((ipa_ep_idx_tx) as u32));
        if ((result) != ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d failed to reset gsi channel: %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1059 as i32), result) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to reset gsi channel: %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1059 as i32), result);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to reset gsi channel: %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1059 as i32), result);
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        result = gsi_reset_evt_ring((*(ep_tx)).gsi_evt_ring_hdl);
        if ((result) != ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d failed to reset evt ring: %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1064 as i32), result) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to reset evt ring: %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1064 as i32), result);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to reset evt ring: %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1064 as i32), result);
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        result = ipa3_release_gsi_channel(((ipa_ep_idx_tx) as u32));
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d failed to release gsi channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1069 as i32), result) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to release gsi channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1069 as i32), result);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to release gsi channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1069 as i32), result);
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        if ((tx_client) == ((((13 as i32)) as u32))) {
            ipa3_release_wdi3_gsi_smmu_mappings((((1 as i32)) as u8));
        } else {
            ipa3_release_wdi3_gsi_smmu_mappings((((4 as i32)) as u8));
        }
        memset(((ep_tx) as *mut core::ffi::c_void), (0 as i32), (480u64));
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d tx client (ep: %d) disconnected\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1078 as i32), ipa_ep_idx_tx);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d tx client (ep: %d) disconnected\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1078 as i32), ipa_ep_idx_tx);
                    }
                }
            }
        }
        if ((((((*(ipa3_ctx)).ipa_wdi_opt_dpath) as i32)) != 0) && ((((ipa_wdi_opt_dpath_ctrl_enabled((0 as u32))) as i32)) != 0)) {
            ipa3_delete_dl_opt_wdi_dpath_flt_rules(((ipa_ep_idx_rx) as u32));
        }
        result = ipa3_reset_gsi_channel(((ipa_ep_idx_rx) as u32));
        if ((result) != ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d failed to reset gsi channel: %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1087 as i32), result) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to reset gsi channel: %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1087 as i32), result);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to reset gsi channel: %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1087 as i32), result);
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        result = gsi_reset_evt_ring((*(ep_rx)).gsi_evt_ring_hdl);
        if ((result) != ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d failed to reset evt ring: %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1092 as i32), result) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to reset evt ring: %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1092 as i32), result);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to reset evt ring: %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1092 as i32), result);
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        result = ipa3_release_gsi_channel(((ipa_ep_idx_rx) as u32));
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d failed to release gsi channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1097 as i32), result) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to release gsi channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1097 as i32), result);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to release gsi channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1097 as i32), result);
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        if ((rx_client) == ((((12 as i32)) as u32))) {
            ipa3_release_wdi3_gsi_smmu_mappings((((3 as i32)) as u8));
        } else {
            ipa3_release_wdi3_gsi_smmu_mappings((((5 as i32)) as u8));
        }
        if (((((*(ipa3_ctx)).ipa_hw_type) >= ((((17 as i32)) as u32)))) && ((((*(ipa3_ctx)).ipa_hw_type) != ((((23 as i32)) as u32))))) {
            ipa3_uc_debug_stats_dealloc((((4 as i32)) as u32));
        }
        ipa3_delete_dflt_flt_rules(((ipa_ep_idx_rx) as u32));
        memset(((ep_rx) as *mut core::ffi::c_void), (0 as i32), (480u64));
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rx client (ep: %d) disconnected\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1110 as i32), ipa_ep_idx_rx);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rx client (ep: %d) disconnected\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wdi3_pipes\0".as_ptr()) as *const u8), (1110 as i32), ipa_ep_idx_rx);
                    }
                }
            }
        }
        if ((((((*(ipa3_ctx)).ipa_wdi_opt_dpath) as i32)) != 0) && ((((ipa_wdi_opt_dpath_ctrl_enabled((0 as u32))) as i32)) != 0)) {
            memset((((((&raw mut (wlan_ctrl_ready_req))) as *mut ipa_wlan_opt_dp_set_wlan_ctrl_ready_req_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (16u64));
            (wlan_ctrl_ready_req).wlan_ready = (0 as u8);
            ipa3_handle_ipa_wlan_opt_dp_set_wlan_ctrl_ready_req((((&raw mut (wlan_ctrl_ready_req))) as *mut ipa_wlan_opt_dp_set_wlan_ctrl_ready_req_msg_v01), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
        }
    } // label: exit
    {
        (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *mut u8) });
        (log_info__1).line = (1120 as i32);
        (log_info__1).r#type = (0 as u32);
        (log_info__1).id_string = (if ((((ipa3_get_client_by_pipe(ipa_ep_idx_tx)) < ((0 as u32)))) || (((ipa3_get_client_by_pipe(ipa_ep_idx_tx)) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_by_pipe(ipa_ep_idx_tx)) as isize)) });
        ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
    }
    return result;
    0 as i32
}

// source line 1125
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_enable_wdi3_pipes(mut ipa_ep_idx_tx: i32, mut ipa_ep_idx_rx: i32, mut ipa_ep_idx_tx1: i32) -> i32 {
    let mut ep_tx: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut ep_rx: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut ep_tx1: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut result: i32 = 0 as i32;
    let mut holb_cfg: ipa_ep_cfg_holb = core::mem::zeroed::<ipa_ep_cfg_holb>();
    let mut holb_max_cnt: u32 = 0 as u32;
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__2: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_exit: {
        '__lbl_fail_enable_path1: {
            '__lbl_fail_enable_path2: {
                '__lbl_fail_start_channel1: {
                    '__lbl_fail_start_channel2: {
                        '__lbl_fail_start_channel3: {
                            ep_tx1 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
                            result = (0 as i32);
                            holb_max_cnt = (((*(ipa3_ctx)).uc_ctx).holb_monitor).max_cnt_wlan;
                            if ((ipa_get_wdi_version()) < ((2 as i32))) {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d wdi3 over uc offload not supported\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1136 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d wdi3 over uc offload not supported\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1136 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d wdi3 over uc offload not supported\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1136 as i32));
                                            }
                                        }
                                    }
                                }
                                { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_wdi3_i_93();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                                return ((14 as i32)).wrapping_neg();
                            }
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ep_tx = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1141 as i32), ipa_ep_idx_tx);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ep_tx = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1141 as i32), ipa_ep_idx_tx);
                                        }
                                    }
                                }
                            }
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ep_rx = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1142 as i32), ipa_ep_idx_rx);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ep_rx = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1142 as i32), ipa_ep_idx_rx);
                                        }
                                    }
                                }
                            }
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ep_tx1 = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1143 as i32), ipa_ep_idx_tx1);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ep_tx1 = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1143 as i32), ipa_ep_idx_tx1);
                                        }
                                    }
                                }
                            }
                            ep_tx = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx_tx) as isize))) as *mut ipa3_ep_context);
                            ep_rx = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx_rx) as isize))) as *mut ipa3_ep_context);
                            if ((ipa_ep_idx_tx1) >= ((0 as i32))) {
                                ep_tx1 = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx_tx1) as isize))) as *mut ipa3_ep_context);
                            }
                            {
                                (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *mut u8) });
                                (log_info).line = (1150 as i32);
                                (log_info).r#type = (0 as u32);
                                (log_info).id_string = (if ((((ipa3_get_client_mapping(ipa_ep_idx_tx)) < ((0 as u32)))) || (((ipa3_get_client_mapping(ipa_ep_idx_tx)) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(ipa_ep_idx_tx)) as isize)) });
                                ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                            }
                            if (((((*(ipa3_ctx)).ipa_hw_type) >= ((((17 as i32)) as u32)))) && ((((*(ipa3_ctx)).ipa_hw_type) != ((((23 as i32)) as u32))))) {
                                if (((((((*(ipa3_ctx)).uc_ctx).uc_loaded) as i32)) != 0) && ((!(((*(ipa3_ctx)).uc_ctx).uc_event_ring_valid)))) {
                                    if (ipa3_uc_setup_event_ring()) != 0 {
                                        {
                                            { {
}
_printk(((b"\x013ipa %s:%d failed to set uc_event ring\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1157 as i32)) };
                                            if !(ipa3_ctx).is_null() {
                                                {
                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to set uc_event ring\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1157 as i32));
                                                    }
                                                }
                                                {
                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to set uc_event ring\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1157 as i32));
                                                    }
                                                }
                                            }
                                        }
                                        {
                                            (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *mut u8) });
                                            (log_info__1).line = (1158 as i32);
                                            (log_info__1).r#type = (0 as u32);
                                            (log_info__1).id_string = (if ((((ipa3_get_client_mapping(ipa_ep_idx_tx)) < ((0 as u32)))) || (((ipa3_get_client_mapping(ipa_ep_idx_tx)) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(ipa_ep_idx_tx)) as isize)) });
                                            ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
                                        }
                                        return ((14 as i32)).wrapping_neg();
                                    }
                                } else {
                                    { {
}
_printk(((b"\x013ipa %s:%d uc-loaded %d, ring-valid %d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1164 as i32), ((((*(ipa3_ctx)).uc_ctx).uc_loaded) as i32), ((((*(ipa3_ctx)).uc_ctx).uc_event_ring_valid) as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d uc-loaded %d, ring-valid %d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1164 as i32), ((((*(ipa3_ctx)).uc_ctx).uc_loaded) as i32), ((((*(ipa3_ctx)).uc_ctx).uc_event_ring_valid) as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d uc-loaded %d, ring-valid %d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1164 as i32), ((((*(ipa3_ctx)).uc_ctx).uc_loaded) as i32), ((((*(ipa3_ctx)).uc_ctx).uc_event_ring_valid) as i32));
                                            }
                                        }
                                    }
                                }
                            }
                            result = ipa3_enable_data_path(((ipa_ep_idx_rx) as u32));
                            if (result) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d enable data path failed res=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1171 as i32), result, ipa_ep_idx_rx) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d enable data path failed res=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1171 as i32), result, ipa_ep_idx_rx);
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d enable data path failed res=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1171 as i32), result, ipa_ep_idx_rx);
                                            }
                                        }
                                    }
                                }
                                break '__lbl_exit;
                            }
                            result = ipa3_enable_data_path(((ipa_ep_idx_tx) as u32));
                            if (result) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d enable data path failed res=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1178 as i32), result, ipa_ep_idx_tx) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d enable data path failed res=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1178 as i32), result, ipa_ep_idx_tx);
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d enable data path failed res=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1178 as i32), result, ipa_ep_idx_tx);
                                            }
                                        }
                                    }
                                }
                                break '__lbl_fail_enable_path1;
                            }
                            if ((ipa_ep_idx_tx1) >= ((0 as i32))) {
                                result = ipa3_enable_data_path(((ipa_ep_idx_tx1) as u32));
                                if (result) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d enable data path failed res=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1187 as i32), result, ipa_ep_idx_tx1) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d enable data path failed res=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1187 as i32), result, ipa_ep_idx_tx1);
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d enable data path failed res=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1187 as i32), result, ipa_ep_idx_tx1);
                                                }
                                            }
                                        }
                                    }
                                    break '__lbl_fail_enable_path2;
                                }
                                memset((((((&raw mut (holb_cfg))) as *mut ipa_ep_cfg_holb)) as *mut core::ffi::c_void), (0 as i32), (16u64));
                                (holb_cfg).en = (((1 as i32)) as u16);
                                (holb_cfg).tmr_val = (*(ipa3_ctx)).ipa_wdi3_5g_holb_timeout;
                                {
                                    (0 as i32);
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Configuring HOLB TO on tx return = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1194 as i32), ipa3_cfg_ep_holb(((ipa_ep_idx_tx) as u32), (((((&raw mut (holb_cfg))) as *mut ipa_ep_cfg_holb)) as *const ipa_ep_cfg_holb)));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Configuring HOLB TO on tx return = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1194 as i32), ipa3_cfg_ep_holb(((ipa_ep_idx_tx) as u32), (((((&raw mut (holb_cfg))) as *mut ipa_ep_cfg_holb)) as *const ipa_ep_cfg_holb)));
                                            }
                                        }
                                    }
                                }
                                (holb_cfg).tmr_val = (*(ipa3_ctx)).ipa_wdi3_2g_holb_timeout;
                                {
                                    (0 as i32);
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Configuring HOLB TO on tx1 return = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1197 as i32), ipa3_cfg_ep_holb(((ipa_ep_idx_tx1) as u32), (((((&raw mut (holb_cfg))) as *mut ipa_ep_cfg_holb)) as *const ipa_ep_cfg_holb)));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Configuring HOLB TO on tx1 return = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1197 as i32), ipa3_cfg_ep_holb(((ipa_ep_idx_tx1) as u32), (((((&raw mut (holb_cfg))) as *mut ipa_ep_cfg_holb)) as *const ipa_ep_cfg_holb)));
                                            }
                                        }
                                    }
                                }
                            }
                            result = gsi_start_channel((*(ep_tx)).gsi_chan_hdl);
                            if (result) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d failed to start gsi tx channel\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1203 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to start gsi tx channel\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1203 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to start gsi tx channel\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1203 as i32));
                                            }
                                        }
                                    }
                                }
                                break '__lbl_fail_start_channel1;
                            }
                            if ((ipa_ep_idx_tx1) >= ((0 as i32))) {
                                result = gsi_start_channel((*(ep_tx1)).gsi_chan_hdl);
                                if (result) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d failed to start gsi tx1 channel\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1211 as i32)) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to start gsi tx1 channel\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1211 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to start gsi tx1 channel\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1211 as i32));
                                                }
                                            }
                                        }
                                    }
                                    break '__lbl_fail_start_channel2;
                                }
                            }
                            result = ipa3_uc_client_add_holb_monitor((((*(ep_tx)).gsi_chan_hdl) as u16), (((3 as i32)) as u32), holb_max_cnt, (0 as u8));
                            if (result) != 0 {
                                { {
}
_printk(((b"\x013ipa %s:%d Add HOLB monitor failed for gsi ch %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1221 as i32), (*(ep_tx)).gsi_chan_hdl) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Add HOLB monitor failed for gsi ch %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1221 as i32), (*(ep_tx)).gsi_chan_hdl);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Add HOLB monitor failed for gsi ch %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1221 as i32), (*(ep_tx)).gsi_chan_hdl);
                                        }
                                    }
                                }
                            }
                            result = gsi_start_channel((*(ep_rx)).gsi_chan_hdl);
                            if (result) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d failed to start gsi rx channel\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1226 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to start gsi rx channel\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1226 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to start gsi rx channel\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_pipes\0".as_ptr()) as *const u8), (1226 as i32));
                                            }
                                        }
                                    }
                                }
                                break '__lbl_fail_start_channel3;
                            }
                            ipa3_check_wdi_opt_chn_empty(ipa_ep_idx_rx);
                            if (((((*(ipa3_ctx)).ipa_hw_type) >= ((((17 as i32)) as u32)))) && ((((*(ipa3_ctx)).ipa_hw_type) != ((((23 as i32)) as u32))))) {
                                core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).gsi_info)) as *mut IpaHwOffloadStatsAllocCmdData_t)).wrapping_offset(((4 as i32)) as isize))).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset(((0 as i32)) as isize))).ch_id)) as *mut u8, (((*(ep_rx)).gsi_chan_hdl) as u8));
                                core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).gsi_info)) as *mut IpaHwOffloadStatsAllocCmdData_t)).wrapping_offset(((4 as i32)) as isize))).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset(((0 as i32)) as isize))).dir)) as *mut u8, (((1 as i32)) as u8));
                                core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).gsi_info)) as *mut IpaHwOffloadStatsAllocCmdData_t)).wrapping_offset(((4 as i32)) as isize))).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset(((1 as i32)) as isize))).ch_id)) as *mut u8, (((*(ep_tx)).gsi_chan_hdl) as u8));
                                core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).gsi_info)) as *mut IpaHwOffloadStatsAllocCmdData_t)).wrapping_offset(((4 as i32)) as isize))).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset(((1 as i32)) as isize))).dir)) as *mut u8, (0 as u8));
                                if ((ipa_ep_idx_tx1) >= ((0 as i32))) {
                                    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).gsi_info)) as *mut IpaHwOffloadStatsAllocCmdData_t)).wrapping_offset(((4 as i32)) as isize))).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset(((2 as i32)) as isize))).ch_id)) as *mut u8, (((*(ep_tx1)).gsi_chan_hdl) as u8));
                                    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).gsi_info)) as *mut IpaHwOffloadStatsAllocCmdData_t)).wrapping_offset(((4 as i32)) as isize))).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset(((2 as i32)) as isize))).dir)) as *mut u8, (0 as u8));
                                }
                                ipa3_uc_debug_stats_alloc((*((((&raw mut (*(ipa3_ctx)).gsi_info)) as *mut IpaHwOffloadStatsAllocCmdData_t)).wrapping_offset(((4 as i32)) as isize)));
                            }
                            break '__lbl_exit;
                        } // label: fail_start_channel3
                        if ((ipa_ep_idx_tx1) >= ((0 as i32))) {
                            gsi_stop_channel((*(ep_tx1)).gsi_chan_hdl);
                        }
                    } // label: fail_start_channel2
                    gsi_stop_channel((*(ep_tx)).gsi_chan_hdl);
                } // label: fail_start_channel1
                if ((ipa_ep_idx_tx1) >= ((0 as i32))) {
                    ipa3_disable_data_path(((ipa_ep_idx_tx1) as u32));
                }
            } // label: fail_enable_path2
            ipa3_disable_data_path(((ipa_ep_idx_tx) as u32));
        } // label: fail_enable_path1
        ipa3_disable_data_path(((ipa_ep_idx_rx) as u32));
    } // label: exit
    {
        (log_info__2).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *mut u8) });
        (log_info__2).line = (1268 as i32);
        (log_info__2).r#type = (0 as u32);
        (log_info__2).id_string = (if ((((ipa3_get_client_mapping(ipa_ep_idx_tx)) < ((0 as u32)))) || (((ipa3_get_client_mapping(ipa_ep_idx_tx)) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(ipa_ep_idx_tx)) as isize)) });
        ipa3_dec_client_disable_clks((((&raw mut (log_info__2))) as *mut ipa_active_client_logging_info));
    }
    return result;
    0 as i32
}

// source line 1273
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_disable_wdi3_pipes(mut ipa_ep_idx_tx: i32, mut ipa_ep_idx_rx: i32, mut ipa_ep_idx_tx1: i32) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut source_pipe_bitmask: u32 = 0 as u32;
    let mut source_pipe_reg_idx: u32 = 0 as u32;
    let mut disable_force_clear: bool = false;
    let mut ep_ctrl_scnd: ipahal_ep_cfg_ctrl_scnd = core::mem::zeroed::<ipahal_ep_cfg_ctrl_scnd>();
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_fail: {
        result = (0 as i32);
        source_pipe_bitmask = (0 as u32);
        source_pipe_reg_idx = (0 as u32);
        disable_force_clear = ((0 as i32)) != 0;
        ep_ctrl_scnd = { let mut __init: ipahal_ep_cfg_ctrl_scnd = core::mem::zeroed();
__init.endp_delay = ((0 as i32)) != 0;
__init };
        if ((ipa_get_wdi_version()) < ((2 as i32))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d wdi3 over uc offload not supported\0".as_ptr()) as *const u8), ((b"ipa3_disable_wdi3_pipes\0".as_ptr()) as *const u8), (1285 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d wdi3 over uc offload not supported\0".as_ptr()) as *const u8), ((b"ipa3_disable_wdi3_pipes\0".as_ptr()) as *const u8), (1285 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d wdi3 over uc offload not supported\0".as_ptr()) as *const u8), ((b"ipa3_disable_wdi3_pipes\0".as_ptr()) as *const u8), (1285 as i32));
                        }
                    }
                }
            }
            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_wdi3_i_94();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
            return ((14 as i32)).wrapping_neg();
        }
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (1290 as i32);
            (log_info).r#type = (((1 as i32)) as u32);
            (log_info).id_string = ((b"ipa3_disable_wdi3_pipes\0".as_ptr()) as *const u8);
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        result = ipa3_disable_data_path(((ipa_ep_idx_tx) as u32));
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d disable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wdi3_pipes\0".as_ptr()) as *const u8), (1296 as i32), result, ipa_ep_idx_tx) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d disable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wdi3_pipes\0".as_ptr()) as *const u8), (1296 as i32), result, ipa_ep_idx_tx);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d disable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wdi3_pipes\0".as_ptr()) as *const u8), (1296 as i32), result, ipa_ep_idx_tx);
                        }
                    }
                }
            }
            result = ((14 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        if ((ipa_ep_idx_tx1) >= ((0 as i32))) {
            result = ipa3_disable_data_path(((ipa_ep_idx_tx1) as u32));
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d disable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wdi3_pipes\0".as_ptr()) as *const u8), (1306 as i32), result, ipa_ep_idx_tx1) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d disable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wdi3_pipes\0".as_ptr()) as *const u8), (1306 as i32), result, ipa_ep_idx_tx1);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d disable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wdi3_pipes\0".as_ptr()) as *const u8), (1306 as i32), result, ipa_ep_idx_tx1);
                            }
                        }
                    }
                }
                result = ((14 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
        }
        result = ipa3_disable_data_path(((ipa_ep_idx_rx) as u32));
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d disable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wdi3_pipes\0".as_ptr()) as *const u8), (1316 as i32), result, ipa_ep_idx_rx) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d disable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wdi3_pipes\0".as_ptr()) as *const u8), (1316 as i32), result, ipa_ep_idx_rx);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d disable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wdi3_pipes\0".as_ptr()) as *const u8), (1316 as i32), result, ipa_ep_idx_rx);
                        }
                    }
                }
            }
            result = ((14 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx_rx) as isize))) as *mut ipa3_ep_context);
        if (((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((0 as u32))))) {
            source_pipe_bitmask = ipahal_get_ep_bit(((ipa_ep_idx_rx) as u32));
            source_pipe_reg_idx = ipahal_get_ep_reg_idx(((ipa_ep_idx_rx) as u32));
            result = ipa3_enable_force_clear(((ipa_ep_idx_rx) as u32), ((0 as i32)) != 0, source_pipe_bitmask, source_pipe_reg_idx);
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed to force clear %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wdi3_pipes\0".as_ptr()) as *const u8), (1336 as i32), result) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to force clear %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wdi3_pipes\0".as_ptr()) as *const u8), (1336 as i32), result);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to force clear %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wdi3_pipes\0".as_ptr()) as *const u8), (1336 as i32), result);
                            }
                        }
                    }
                }
                {
                    { {
}
_printk(((b"\x013ipa %s:%d remove delay from SCND reg\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wdi3_pipes\0".as_ptr()) as *const u8), (1337 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d remove delay from SCND reg\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wdi3_pipes\0".as_ptr()) as *const u8), (1337 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d remove delay from SCND reg\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wdi3_pipes\0".as_ptr()) as *const u8), (1337 as i32));
                            }
                        }
                    }
                }
                if (*(ipa3_ctx)).ipa_endp_delay_wa_v2 {
                    ipa3_remove_secondary_flow_ctrl((((*(ep)).gsi_chan_hdl) as i32));
                } else {
                    (ep_ctrl_scnd).endp_delay = ((0 as i32)) != 0;
                    ipahal_write_reg_n_fields((((50 as i32)) as u32), ((ipa_ep_idx_rx) as u32), (((((&raw mut (ep_ctrl_scnd))) as *mut ipahal_ep_cfg_ctrl_scnd)) as *const core::ffi::c_void));
                }
            } else {
                disable_force_clear = ((1 as i32)) != 0;
            }
        }
        result = ipa_stop_gsi_channel(((ipa_ep_idx_rx) as u32));
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d failed to stop gsi rx channel\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wdi3_pipes\0".as_ptr()) as *const u8), (1356 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to stop gsi rx channel\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wdi3_pipes\0".as_ptr()) as *const u8), (1356 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to stop gsi rx channel\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wdi3_pipes\0".as_ptr()) as *const u8), (1356 as i32));
                        }
                    }
                }
            }
            result = ((14 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        ipa3_check_wdi_opt_chn_empty(ipa_ep_idx_rx);
        result = ipa_stop_gsi_channel(((ipa_ep_idx_tx) as u32));
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d failed to stop gsi tx channel\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wdi3_pipes\0".as_ptr()) as *const u8), (1366 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to stop gsi tx channel\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wdi3_pipes\0".as_ptr()) as *const u8), (1366 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to stop gsi tx channel\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wdi3_pipes\0".as_ptr()) as *const u8), (1366 as i32));
                        }
                    }
                }
            }
            result = ((14 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        if ((ipa_ep_idx_tx1) >= ((0 as i32))) {
            result = ipa_stop_gsi_channel(((ipa_ep_idx_tx1) as u32));
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed to stop gsi tx1 channel\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wdi3_pipes\0".as_ptr()) as *const u8), (1374 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to stop gsi tx1 channel\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wdi3_pipes\0".as_ptr()) as *const u8), (1374 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to stop gsi tx1 channel\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wdi3_pipes\0".as_ptr()) as *const u8), (1374 as i32));
                            }
                        }
                    }
                }
                result = ((14 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
        }
        if (((((*(ipa3_ctx)).ipa_hw_type) >= ((((17 as i32)) as u32)))) && ((((*(ipa3_ctx)).ipa_hw_type) != ((((23 as i32)) as u32))))) {
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).gsi_info)) as *mut IpaHwOffloadStatsAllocCmdData_t)).wrapping_offset(((4 as i32)) as isize))).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset(((0 as i32)) as isize))).ch_id)) as *mut u8, (((255 as i32)) as u8));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).gsi_info)) as *mut IpaHwOffloadStatsAllocCmdData_t)).wrapping_offset(((4 as i32)) as isize))).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset(((0 as i32)) as isize))).dir)) as *mut u8, (((1 as i32)) as u8));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).gsi_info)) as *mut IpaHwOffloadStatsAllocCmdData_t)).wrapping_offset(((4 as i32)) as isize))).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset(((1 as i32)) as isize))).ch_id)) as *mut u8, (((255 as i32)) as u8));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).gsi_info)) as *mut IpaHwOffloadStatsAllocCmdData_t)).wrapping_offset(((4 as i32)) as isize))).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset(((1 as i32)) as isize))).dir)) as *mut u8, (0 as u8));
            if ((ipa_ep_idx_tx1) >= ((0 as i32))) {
                core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).gsi_info)) as *mut IpaHwOffloadStatsAllocCmdData_t)).wrapping_offset(((4 as i32)) as isize))).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset(((2 as i32)) as isize))).ch_id)) as *mut u8, (((255 as i32)) as u8));
                core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).gsi_info)) as *mut IpaHwOffloadStatsAllocCmdData_t)).wrapping_offset(((4 as i32)) as isize))).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset(((2 as i32)) as isize))).dir)) as *mut u8, (0 as u8));
            }
            ipa3_uc_debug_stats_alloc((*((((&raw mut (*(ipa3_ctx)).gsi_info)) as *mut IpaHwOffloadStatsAllocCmdData_t)).wrapping_offset(((4 as i32)) as isize)));
        }
        if disable_force_clear {
            ipa3_disable_force_clear(((ipa_ep_idx_rx) as u32));
        }
    } // label: fail
    {
        (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *mut u8) });
        (log_info__1).line = (1404 as i32);
        (log_info__1).r#type = (((1 as i32)) as u32);
        (log_info__1).id_string = ((b"ipa3_disable_wdi3_pipes\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
    }
    return result;
    0 as i32
}

// source line 1410
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_write_qmapid_wdi3_gsi_pipe(mut clnt_hdl: u32, mut qmap_id: u8) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut scratch2_reg: gsi_wdi3_channel_scratch2_reg = core::mem::zeroed::<gsi_wdi3_channel_scratch2_reg>();
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_exit: {
        result = (0 as i32);
        memset((((((&raw mut (scratch2_reg))) as *mut gsi_wdi3_channel_scratch2_reg)) as *mut core::ffi::c_void), (0 as i32), (4u64));
        if ((((clnt_hdl) >= ((*(ipa3_ctx)).ipa_num_pipes))) || (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))).valid) == ((0 as i32))))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_write_qmapid_wdi3_gsi_pipe\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad parm, %d\n\0".as_ptr()) as *const u8), ((b"ipa3_write_qmapid_wdi3_gsi_pipe\0".as_ptr()) as *const u8), (1419 as i32), clnt_hdl) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm, %d\n\0".as_ptr()) as *const u8), ((b"ipa3_write_qmapid_wdi3_gsi_pipe\0".as_ptr()) as *const u8), (1419 as i32), clnt_hdl);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm, %d\n\0".as_ptr()) as *const u8), ((b"ipa3_write_qmapid_wdi3_gsi_pipe\0".as_ptr()) as *const u8), (1419 as i32), clnt_hdl);
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))) as *mut ipa3_ep_context);
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (1423 as i32);
            (log_info).r#type = (0 as u32);
            (log_info).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        result = gsi_read_wdi3_channel_scratch2_reg((*(ep)).gsi_chan_hdl, (((&raw mut (scratch2_reg))) as *mut gsi_wdi3_channel_scratch2_reg));
        if ((result) != ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d failed to read channel scratch2 reg %d\n\0".as_ptr()) as *const u8), ((b"ipa3_write_qmapid_wdi3_gsi_pipe\0".as_ptr()) as *const u8), (1428 as i32), result) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to read channel scratch2 reg %d\n\0".as_ptr()) as *const u8), ((b"ipa3_write_qmapid_wdi3_gsi_pipe\0".as_ptr()) as *const u8), (1428 as i32), result);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to read channel scratch2 reg %d\n\0".as_ptr()) as *const u8), ((b"ipa3_write_qmapid_wdi3_gsi_pipe\0".as_ptr()) as *const u8), (1428 as i32), result);
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        gsi_wdi3_channel_scratch2::__bf_set_qmap_id((((&raw mut (scratch2_reg).wdi)) as *mut gsi_wdi3_channel_scratch2), ((qmap_id) as u32));
        result = gsi_write_wdi3_channel_scratch2_reg((*(ep)).gsi_chan_hdl, scratch2_reg);
        if ((result) != ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d failed to write channel scratch2 reg %d\n\0".as_ptr()) as *const u8), ((b"ipa3_write_qmapid_wdi3_gsi_pipe\0".as_ptr()) as *const u8), (1436 as i32), result) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to write channel scratch2 reg %d\n\0".as_ptr()) as *const u8), ((b"ipa3_write_qmapid_wdi3_gsi_pipe\0".as_ptr()) as *const u8), (1436 as i32), result);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to write channel scratch2 reg %d\n\0".as_ptr()) as *const u8), ((b"ipa3_write_qmapid_wdi3_gsi_pipe\0".as_ptr()) as *const u8), (1436 as i32), result);
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
    } // label: exit
    {
        (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *mut u8) });
        (log_info__1).line = (1441 as i32);
        (log_info__1).r#type = (0 as u32);
        (log_info__1).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
        ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
    }
    return result;
    0 as i32
}

// source line 1454
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_get_wdi3_gsi_stats(mut stats: *mut ipa_uc_dbg_ring_stats) -> i32 {
    let mut i: i32 = 0 as i32;
    if (!(!((((*(ipa3_ctx)).wdi3_ctx).dbg_stats).uc_dbg_stats_mmio).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (1461 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_get_wdi3_gsi_stats\0".as_ptr()) as *const u8);
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*(stats)).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset((i) as isize))).ringFull)) as *mut u32, ioread32((((((((((((*(ipa3_ctx)).wdi3_ctx).dbg_stats).uc_dbg_stats_mmio) as *mut u8).wrapping_offset((((i).wrapping_mul((20 as i32)))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*(stats)).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset((i) as isize))).ringEmpty)) as *mut u32, ioread32((((((((((((*(ipa3_ctx)).wdi3_ctx).dbg_stats).uc_dbg_stats_mmio) as *mut u8).wrapping_offset((((i).wrapping_mul((20 as i32)))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*(stats)).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset((i) as isize))).ringUsageHigh)) as *mut u32, ioread32((((((((((((*(ipa3_ctx)).wdi3_ctx).dbg_stats).uc_dbg_stats_mmio) as *mut u8).wrapping_offset((((i).wrapping_mul((20 as i32)))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*(stats)).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset((i) as isize))).ringUsageLow)) as *mut u32, ioread32((((((((((((*(ipa3_ctx)).wdi3_ctx).dbg_stats).uc_dbg_stats_mmio) as *mut u8).wrapping_offset((((i).wrapping_mul((20 as i32)))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((12 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*(stats)).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset((i) as isize))).RingUtilCount)) as *mut u32, ioread32((((((((((((*(ipa3_ctx)).wdi3_ctx).dbg_stats).uc_dbg_stats_mmio) as *mut u8).wrapping_offset((((i).wrapping_mul((20 as i32)))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)));
        }
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (1484 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_get_wdi3_gsi_stats\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    return (0 as i32);
}

// source line 1489
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_enable_wdi3_opt_dpath(mut ipa_ep_idx_rx: i32, mut ipa_ep_idx_tx: i32, mut rt_tbl_idx: u32) -> i32 {
    let mut result: i32 = (0 as i32);
    let mut ep_tx: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    if ((ipa_get_wdi_version()) < ((2 as i32))) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d wdi3 over uc offload not supported\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_opt_dpath\0".as_ptr()) as *const u8), (1497 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d wdi3 over uc offload not supported\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_opt_dpath\0".as_ptr()) as *const u8), (1497 as i32));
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
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ep_rx = %d, ep_tx = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_opt_dpath\0".as_ptr()) as *const u8), (1501 as i32), ipa_ep_idx_rx, ipa_ep_idx_tx);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ep_rx = %d, ep_tx = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_opt_dpath\0".as_ptr()) as *const u8), (1501 as i32), ipa_ep_idx_rx, ipa_ep_idx_tx);
                }
            }
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rt_tbl_idx = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_opt_dpath\0".as_ptr()) as *const u8), (1502 as i32), rt_tbl_idx);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rt_tbl_idx = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_opt_dpath\0".as_ptr()) as *const u8), (1502 as i32), rt_tbl_idx);
                }
            }
        }
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (1504 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_enable_wdi3_opt_dpath\0".as_ptr()) as *const u8);
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    if (!(ipa_wdi_opt_dpath_ctrl_enabled((0 as u32)))) {
        ipa3_install_dl_opt_wdi_dpath_flt_rules(((ipa_ep_idx_rx) as u32), rt_tbl_idx);
    }
    result = ipa3_enable_data_path(((ipa_ep_idx_tx) as u32));
    if (result) != 0 {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d enable data path failed res=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_opt_dpath\0".as_ptr()) as *const u8), (1513 as i32), result, ipa_ep_idx_tx);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d enable data path failed res=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_opt_dpath\0".as_ptr()) as *const u8), (1513 as i32), result, ipa_ep_idx_tx);
                    }
                }
            }
        }
    }
    ep_tx = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx_tx) as isize))) as *mut ipa3_ep_context);
    result = gsi_start_channel((*(ep_tx)).gsi_chan_hdl);
    if (result) != 0 {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to start gsi tx channel\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_opt_dpath\0".as_ptr()) as *const u8), (1520 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to start gsi tx channel\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wdi3_opt_dpath\0".as_ptr()) as *const u8), (1520 as i32));
                    }
                }
            }
        }
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (1523 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_enable_wdi3_opt_dpath\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    return result;
}

// source line 1529
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_disable_wdi3_opt_dpath(mut ipa_ep_idx_rx: i32, mut ipa_ep_idx_tx: i32) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_fail: {
        result = (0 as i32);
        if ((ipa_get_wdi_version()) < ((2 as i32))) {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d wdi3 over uc offload not supported\0".as_ptr()) as *const u8), ((b"ipa3_disable_wdi3_opt_dpath\0".as_ptr()) as *const u8), (1535 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d wdi3 over uc offload not supported\0".as_ptr()) as *const u8), ((b"ipa3_disable_wdi3_opt_dpath\0".as_ptr()) as *const u8), (1535 as i32));
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (1539 as i32);
            (log_info).r#type = (((1 as i32)) as u32);
            (log_info).id_string = ((b"ipa3_disable_wdi3_opt_dpath\0".as_ptr()) as *const u8);
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ep_rx = %d, ep_tx = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wdi3_opt_dpath\0".as_ptr()) as *const u8), (1541 as i32), ipa_ep_idx_rx, ipa_ep_idx_tx);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ep_rx = %d, ep_tx = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wdi3_opt_dpath\0".as_ptr()) as *const u8), (1541 as i32), ipa_ep_idx_rx, ipa_ep_idx_tx);
                    }
                }
            }
        }
        if (!(ipa_wdi_opt_dpath_ctrl_enabled((0 as u32)))) {
            ipa3_delete_dl_opt_wdi_dpath_flt_rules(((ipa_ep_idx_rx) as u32));
        }
        result = ipa3_disable_data_path(((ipa_ep_idx_tx) as u32));
        if (result) != 0 {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d disable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wdi3_opt_dpath\0".as_ptr()) as *const u8), (1551 as i32), result, ipa_ep_idx_tx);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d disable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wdi3_opt_dpath\0".as_ptr()) as *const u8), (1551 as i32), result, ipa_ep_idx_tx);
                        }
                    }
                }
            }
            result = ((14 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        result = ipa_stop_gsi_channel(((ipa_ep_idx_tx) as u32));
        if (result) != 0 {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to stop gsi tx channel\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wdi3_opt_dpath\0".as_ptr()) as *const u8), (1559 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to stop gsi tx channel\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wdi3_opt_dpath\0".as_ptr()) as *const u8), (1559 as i32));
                        }
                    }
                }
            }
            result = ((14 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
    } // label: fail
    {
        (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *mut u8) });
        (log_info__1).line = (1565 as i32);
        (log_info__1).r#type = (((1 as i32)) as u32);
        (log_info__1).id_string = ((b"ipa3_disable_wdi3_opt_dpath\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
    }
    return result;
    0 as i32
}

// source line 1570
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_check_wdi_opt_chn_empty(mut ipa_ep_idx_rx: i32) -> bool {
    let mut ch_id: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut is_empty: bool = false;
    ch_id = ((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx_rx) as isize))).gsi_chan_hdl) as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_1; }
            gsi_is_teth_channel_empty(((ch_id) as u64), (((&raw mut (is_empty))) as *mut bool));
            if (!(is_empty)) {
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Sleep and check again channel empty or not\n\0".as_ptr()) as *const u8), ((b"ipa3_check_wdi_opt_chn_empty\0".as_ptr()) as *const u8), (1579 as i32));
                        }
                    }
                }
                usleep_range((((1000 as i32)) as u64), (((2000 as i32)) as u64));
            } else {
                return ((1 as i32)) != 0;
            }
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d WDI RX Pipe=%d not empty.\n\0".as_ptr()) as *const u8), ((b"ipa3_check_wdi_opt_chn_empty\0".as_ptr()) as *const u8), (1586 as i32), ipa_ep_idx_rx);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d WDI RX Pipe=%d not empty.\n\0".as_ptr()) as *const u8), ((b"ipa3_check_wdi_opt_chn_empty\0".as_ptr()) as *const u8), (1586 as i32), ipa_ep_idx_rx);
                }
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 1591
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_get_outstanding_buffers_wdi3(mut ipa_ep_idx_rx: i32, mut ipa_ep_idx_tx: i32, mut out: *mut ipa_wdi_outstanding_buffs) -> i32 {
    if ((out) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wdi_outstanding_buffs))) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid params out\n\0".as_ptr()) as *const u8), ((b"ipa3_get_outstanding_buffers_wdi3\0".as_ptr()) as *const u8), (1595 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid params out\n\0".as_ptr()) as *const u8), ((b"ipa3_get_outstanding_buffers_wdi3\0".as_ptr()) as *const u8), (1595 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (1599 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_get_outstanding_buffers_wdi3\0".as_ptr()) as *const u8);
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    (*(out)).no_tx_outstanding_buffs = gsi_get_outstanding_buffers(ipa_ep_idx_tx);
    (*(out)).no_rx_outstanding_buffs = gsi_get_outstanding_buffers(ipa_ep_idx_rx);
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wdi3_i.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (1602 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_get_outstanding_buffers_wdi3\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    return (0 as i32);
}

