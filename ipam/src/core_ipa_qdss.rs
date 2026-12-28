// ===========================================================================
// LAYER 1: Module Core Logic — ipa_qdss
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_qdss.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_qdss_conn_pipes: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_qdss_conn_pipes ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_qdss_disconn_pipes: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_qdss_disconn_pipes ; .previous");

// source line 32
unsafe extern "C" fn ipa3_qdss_gsi_chan_err_cb(mut notify: *mut gsi_chan_err_notify) {
    match (((*(notify)).evt_id) as i128) {
        0 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Got GSI_CHAN_INVALID_TRE_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_qdss_gsi_chan_err_cb\0".as_ptr()) as *const u8), (36 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_CHAN_INVALID_TRE_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_qdss_gsi_chan_err_cb\0".as_ptr()) as *const u8), (36 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_CHAN_INVALID_TRE_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_qdss_gsi_chan_err_cb\0".as_ptr()) as *const u8), (36 as i32));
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
_printk(((b"\x013ipa %s:%d Got GSI_CHAN_NON_ALLOCATED_EVT_ACCESS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_qdss_gsi_chan_err_cb\0".as_ptr()) as *const u8), (39 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_CHAN_NON_ALLOCATED_EVT_ACCESS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_qdss_gsi_chan_err_cb\0".as_ptr()) as *const u8), (39 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_CHAN_NON_ALLOCATED_EVT_ACCESS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_qdss_gsi_chan_err_cb\0".as_ptr()) as *const u8), (39 as i32));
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
_printk(((b"\x013ipa %s:%d Got GSI_CHAN_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_qdss_gsi_chan_err_cb\0".as_ptr()) as *const u8), (42 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_CHAN_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_qdss_gsi_chan_err_cb\0".as_ptr()) as *const u8), (42 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_CHAN_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_qdss_gsi_chan_err_cb\0".as_ptr()) as *const u8), (42 as i32));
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
_printk(((b"\x013ipa %s:%d Got GSI_CHAN_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_qdss_gsi_chan_err_cb\0".as_ptr()) as *const u8), (45 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_CHAN_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_qdss_gsi_chan_err_cb\0".as_ptr()) as *const u8), (45 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_CHAN_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_qdss_gsi_chan_err_cb\0".as_ptr()) as *const u8), (45 as i32));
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
_printk(((b"\x013ipa %s:%d Got GSI_CHAN_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_qdss_gsi_chan_err_cb\0".as_ptr()) as *const u8), (48 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_CHAN_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_qdss_gsi_chan_err_cb\0".as_ptr()) as *const u8), (48 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_CHAN_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_qdss_gsi_chan_err_cb\0".as_ptr()) as *const u8), (48 as i32));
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
_printk(((b"\x013ipa %s:%d Got GSI_CHAN_HWO_1_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_qdss_gsi_chan_err_cb\0".as_ptr()) as *const u8), (51 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_CHAN_HWO_1_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_qdss_gsi_chan_err_cb\0".as_ptr()) as *const u8), (51 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_CHAN_HWO_1_ERR\n\0".as_ptr()) as *const u8), ((b"ipa3_qdss_gsi_chan_err_cb\0".as_ptr()) as *const u8), (51 as i32));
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
_printk(((b"\x013ipa %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qdss_gsi_chan_err_cb\0".as_ptr()) as *const u8), (54 as i32), (*(notify)).evt_id) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qdss_gsi_chan_err_cb\0".as_ptr()) as *const u8), (54 as i32), (*(notify)).evt_id);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qdss_gsi_chan_err_cb\0".as_ptr()) as *const u8), (54 as i32), (*(notify)).evt_id);
                        }
                    }
                }
            }
        },
    }
    ipa_assert();
}

// source line 59
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_qdss_conn_pipes(mut r#in: *mut ipa_qdss_conn_in_params, mut out: *mut ipa_qdss_conn_out_params) -> i32 {
    let mut gsi_channel_props: gsi_chan_props = core::mem::zeroed::<gsi_chan_props>();
    let mut ep_rx: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut gsi_ep_info: *const ipa_gsi_ep_config = (core::ptr::null_mut::<core::ffi::c_void>() as *const ipa_gsi_ep_config);
    let mut ch_scratch: gsi_channel_scratch = core::mem::zeroed::<gsi_channel_scratch>();
    let mut gsi_db_addr_low: u32 = 0 as u32;
    let mut gsi_db_addr_high: u32 = 0 as u32;
    let mut ep_cfg: ipa_ep_cfg = core::mem::zeroed::<ipa_ep_cfg>();
    let mut ipa_ep_idx_rx: i32 = 0 as i32;
    let mut ipa_ep_idx_tx: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    let mut holb_cfg: ipa_ep_cfg_holb = core::mem::zeroed::<ipa_ep_cfg_holb>();
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_fail: {
        '__lbl_fail_write_scratch: {
            ep_cfg = { let mut __init: ipa_ep_cfg = core::mem::zeroed();
__init.nat.nat_en = (0 as u32);
__init };
            result = (0 as i32);
            if (!(((!(r#in).is_null()) && (!(out).is_null())))) {
                {
                    { {
}
_printk(((b"\x013ipa_qdss %s:%d Empty parameters. in=%pK out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (73 as i32), r#in, out) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_qdss %s:%d Empty parameters. in=%pK out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (73 as i32), r#in, out);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_qdss %s:%d Empty parameters. in=%pK out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (73 as i32), r#in, out);
                        }
                    }
                }
                return ((1 as i32)).wrapping_neg();
            }
            ipa_ep_idx_tx = ipa_get_ep_mapping((((107 as i32)) as u32));
            if ((((ipa_ep_idx_tx) < ((0 as i32)))) || ((!((*(ipa3_ctx)).ipa_config_is_mhi)))) {
                {
                    { {
}
_printk(((b"\x013ipa_qdss %s:%d getting EP map failed\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (79 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_qdss %s:%d getting EP map failed\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (79 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_qdss %s:%d getting EP map failed\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (79 as i32));
                        }
                    }
                }
                return ((1 as i32)).wrapping_neg();
            }
            ipa_ep_idx_rx = ipa_get_ep_mapping((((106 as i32)) as u32));
            if ((((ipa_ep_idx_rx) == (((1 as i32)).wrapping_neg()))) || (((ipa_ep_idx_rx) >= ((31 as i32))))) {
                {
                    { {
}
_printk(((b"\x013ipa_qdss %s:%d out of range ipa_ep_idx_rx = %d\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (87 as i32), ipa_ep_idx_rx) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_qdss %s:%d out of range ipa_ep_idx_rx = %d\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (87 as i32), ipa_ep_idx_rx);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_qdss %s:%d out of range ipa_ep_idx_rx = %d\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (87 as i32), ipa_ep_idx_rx);
                        }
                    }
                }
                return ((1 as i32)).wrapping_neg();
            }
            ep_rx = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx_rx) as isize))) as *mut ipa3_ep_context);
            if ((*(ep_rx)).valid) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_qdss %s:%d EP already allocated.\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (94 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_qdss %s:%d EP already allocated.\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (94 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_qdss %s:%d EP already allocated.\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (94 as i32));
                        }
                    }
                }
                return (0 as i32);
            }
            memset(((ep_rx) as *mut core::ffi::c_void), (0 as i32), (472 as u64));
            {
                (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_qdss.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_qdss.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_qdss.c\0".as_ptr()) as *mut u8) });
                (log_info).line = (100 as i32);
                (log_info).r#type = (((1 as i32)) as u32);
                (log_info).id_string = ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8);
                ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
            }
            (*(ep_rx)).valid = (1 as i32);
            (*(ep_rx)).client = (((106 as i32)) as u32);
            if (ipa3_cfg_ep(((ipa_ep_idx_rx) as u32), (((((&raw mut (*(ep_rx)).cfg)) as *mut ipa_ep_cfg)) as *const ipa_ep_cfg))) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d fail to setup rx pipe cfg\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (105 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to setup rx pipe cfg\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (105 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to setup rx pipe cfg\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (105 as i32));
                            }
                        }
                    }
                }
                break '__lbl_fail;
            }
            memset((((((&raw mut (gsi_channel_props))) as *mut gsi_chan_props)) as *mut core::ffi::c_void), (0 as i32), (120u64));
            (gsi_channel_props).prot = (((11 as i32)) as u32);
            (gsi_channel_props).dir = (((1 as i32)) as u32);
            gsi_ep_info = ipa_get_gsi_ep_info((*(ep_rx)).client);
            if (!(!(gsi_ep_info).is_null())) {
                {
                    { {
}
_printk(((b"\x013ipa_qdss %s:%d Failed getting GSI EP info for client=%d\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (117 as i32), (*(ep_rx)).client) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_qdss %s:%d Failed getting GSI EP info for client=%d\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (117 as i32), (*(ep_rx)).client);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_qdss %s:%d Failed getting GSI EP info for client=%d\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (117 as i32), (*(ep_rx)).client);
                        }
                    }
                }
                break '__lbl_fail;
            }
            (gsi_channel_props).ch_id = (((*(gsi_ep_info)).ipa_gsi_chan_num) as u8);
            (gsi_channel_props).re_size = (((8 as i32)) as u32);
            (gsi_channel_props).use_db_eng = (((1 as i32)) as u32);
            (gsi_channel_props).err_cb = Some(ipa3_qdss_gsi_chan_err_cb);
            (gsi_channel_props).ring_len = (*(r#in)).desc_fifo_size;
            (gsi_channel_props).ring_base_addr = (*(r#in)).desc_fifo_base_addr;
            (gsi_channel_props).db_in_bytes = (((1 as i32)) as u8);
            (gsi_channel_props).low_latency_en = (0 as u8);
            result = gsi_alloc_channel((((&raw mut (gsi_channel_props))) as *mut gsi_chan_props), (*(ipa3_ctx)).gsi_dev_hdl, (((&raw mut (*(ep_rx)).gsi_chan_hdl)) as *mut u64));
            if ((result) != ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x013ipa_qdss %s:%d Failed allocating gsi_chan_hdl=%p\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (134 as i32), (((&raw mut (*(ep_rx)).gsi_chan_hdl)) as *mut u64)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_qdss %s:%d Failed allocating gsi_chan_hdl=%p\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (134 as i32), (((&raw mut (*(ep_rx)).gsi_chan_hdl)) as *mut u64));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_qdss %s:%d Failed allocating gsi_chan_hdl=%p\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (134 as i32), (((&raw mut (*(ep_rx)).gsi_chan_hdl)) as *mut u64));
                        }
                    }
                }
                break '__lbl_fail;
            }
            ((*(ep_rx)).gsi_mem_info).chan_ring_len = (gsi_channel_props).ring_len;
            ((*(ep_rx)).gsi_mem_info).chan_ring_base_addr = (gsi_channel_props).ring_base_addr;
            memset((((((&raw mut (ch_scratch))) as *mut gsi_channel_scratch)) as *mut core::ffi::c_void), (0 as i32), (24u64));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (ch_scratch).qdss)) as *mut gsi_qdss_channel_scratch)).bam_p_evt_dest_addr)) as *mut u32, (((*(r#in)).bam_p_evt_dest_addr) as u32));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (ch_scratch).qdss)) as *mut gsi_qdss_channel_scratch)).data_fifo_base_addr)) as *mut u32, (((*(r#in)).data_fifo_base_addr) as u32));
            gsi_qdss_channel_scratch::__bf_set_data_fifo_size((((&raw mut (ch_scratch).qdss)) as *mut gsi_qdss_channel_scratch), (*(r#in)).data_fifo_size);
            gsi_qdss_channel_scratch::__bf_set_bam_p_evt_threshold((((&raw mut (ch_scratch).qdss)) as *mut gsi_qdss_channel_scratch), (*(r#in)).bam_p_evt_threshold);
            gsi_qdss_channel_scratch::__bf_set_override_eot((((&raw mut (ch_scratch).qdss)) as *mut gsi_qdss_channel_scratch), (*(r#in)).override_eot);
            result = gsi_write_channel_scratch((*(ep_rx)).gsi_chan_hdl, ch_scratch);
            if ((result) != ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x013ipa_qdss %s:%d failed to write channel scratch\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (152 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_qdss %s:%d failed to write channel scratch\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (152 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_qdss %s:%d failed to write channel scratch\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (152 as i32));
                        }
                    }
                }
                break '__lbl_fail_write_scratch;
            }
            if (gsi_query_channel_db_addr((*(ep_rx)).gsi_chan_hdl, (((&raw mut (gsi_db_addr_low))) as *mut u32), (((&raw mut (gsi_db_addr_high))) as *mut u32))) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_qdss %s:%d failed to query gsi rx db addr\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (159 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_qdss %s:%d failed to query gsi rx db addr\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (159 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_qdss %s:%d failed to query gsi rx db addr\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (159 as i32));
                        }
                    }
                }
                break '__lbl_fail_write_scratch;
            }
            (*(out)).ipa_rx_db_pa = ((gsi_db_addr_low) as u64);
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_qdss %s:%d QDSS out->ipa_rx_db_pa %llu\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (163 as i32), (*(out)).ipa_rx_db_pa);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_qdss %s:%d QDSS out->ipa_rx_db_pa %llu\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (163 as i32), (*(out)).ipa_rx_db_pa);
                    }
                }
            }
            memset((((((&raw mut (holb_cfg))) as *mut ipa_ep_cfg_holb)) as *mut core::ffi::c_void), (0 as i32), (16u64));
            (holb_cfg).en = (((1 as i32)) as u16);
            (holb_cfg).tmr_val = (0 as u32);
            result = ipa3_force_cfg_ep_holb(((ipa_ep_idx_tx) as u32), (((&raw mut (holb_cfg))) as *mut ipa_ep_cfg_holb));
            if (result) != 0 {
                { {
}
_printk(((b"\x013ipa_qdss %s:%d Configuring HOLB failed client_type =%d\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (172 as i32), (107 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_qdss %s:%d Configuring HOLB failed client_type =%d\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (172 as i32), (107 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_qdss %s:%d Configuring HOLB failed client_type =%d\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (172 as i32), (107 as i32));
                    }
                }
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_qdss %s:%d DMA from %d to %d\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (176 as i32), (106 as i32), (107 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_qdss %s:%d DMA from %d to %d\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (176 as i32), (106 as i32), (107 as i32));
                    }
                }
            }
            ((ep_cfg).mode).mode = (((3 as i32)) as u32);
            ((ep_cfg).mode).dst = (((107 as i32)) as u32);
            ((ep_cfg).seq).set_dynamic = ((1 as i32)) != 0;
            if (ipa3_cfg_ep(((ipa_get_ep_mapping((((106 as i32)) as u32))) as u32), (((((&raw mut (ep_cfg))) as *mut ipa_ep_cfg)) as *const ipa_ep_cfg))) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_qdss %s:%d Setting DMA mode failed\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (182 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_qdss %s:%d Setting DMA mode failed\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (182 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_qdss %s:%d Setting DMA mode failed\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (182 as i32));
                        }
                    }
                }
                break '__lbl_fail_write_scratch;
            }
            result = ipa3_start_gsi_channel(((ipa_ep_idx_rx) as u32));
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_qdss %s:%d Failed starting QDSS gsi channel\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (189 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_qdss %s:%d Failed starting QDSS gsi channel\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (189 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_qdss %s:%d Failed starting QDSS gsi channel\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (189 as i32));
                        }
                    }
                }
                break '__lbl_fail_write_scratch;
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_qdss %s:%d QDSS connect pipe success\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (193 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_qdss %s:%d QDSS connect pipe success\0".as_ptr()) as *const u8), ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8), (193 as i32));
                    }
                }
            }
            return (0 as i32);
        } // label: fail_write_scratch
        gsi_dealloc_channel((*(ep_rx)).gsi_chan_hdl);
        memset(((ep_rx) as *mut core::ffi::c_void), (0 as i32), (480u64));
    } // label: fail
    {
        (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_qdss.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_qdss.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_qdss.c\0".as_ptr()) as *mut u8) });
        (log_info__1).line = (201 as i32);
        (log_info__1).r#type = (((1 as i32)) as u32);
        (log_info__1).id_string = ((b"ipa_qdss_conn_pipes\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
    }
    return ((1 as i32)).wrapping_neg();
    0 as i32
}

// source line 206
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_qdss_disconn_pipes() -> i32 {
    let mut result: i32 = 0 as i32;
    let mut ipa_ep_idx_rx: i32 = 0 as i32;
    let mut ep_rx: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut ep_cfg: ipa_ep_cfg = core::mem::zeroed::<ipa_ep_cfg>();
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_fail: {
        result = (0 as i32);
        ep_cfg = { let mut __init: ipa_ep_cfg = core::mem::zeroed();
__init.nat.nat_en = (0 as u32);
__init };
        ipa_ep_idx_rx = ipa_get_ep_mapping((((106 as i32)) as u32));
        if ((ipa_ep_idx_rx) == (((1 as i32)).wrapping_neg())) {
            {
                { {
}
_printk(((b"\x013ipa_qdss %s:%d fail to get ep mapping\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_disconn_pipes\0".as_ptr()) as *const u8), (215 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_qdss %s:%d fail to get ep mapping\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_disconn_pipes\0".as_ptr()) as *const u8), (215 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_qdss %s:%d fail to get ep mapping\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_disconn_pipes\0".as_ptr()) as *const u8), (215 as i32));
                    }
                }
            }
            return ((2 as i32)).wrapping_neg();
        }
        if ((ipa_ep_idx_rx) >= ((31 as i32))) {
            {
                { {
}
_printk(((b"\x013ipa_qdss %s:%d ep out of range.\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_disconn_pipes\0".as_ptr()) as *const u8), (220 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_qdss %s:%d ep out of range.\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_disconn_pipes\0".as_ptr()) as *const u8), (220 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_qdss %s:%d ep out of range.\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_disconn_pipes\0".as_ptr()) as *const u8), (220 as i32));
                    }
                }
            }
            return ((2 as i32)).wrapping_neg();
        }
        result = ipa_stop_gsi_channel(((ipa_ep_idx_rx) as u32));
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_qdss %s:%d Failed stopping QDSS gsi channel\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_disconn_pipes\0".as_ptr()) as *const u8), (227 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_qdss %s:%d Failed stopping QDSS gsi channel\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_disconn_pipes\0".as_ptr()) as *const u8), (227 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_qdss %s:%d Failed stopping QDSS gsi channel\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_disconn_pipes\0".as_ptr()) as *const u8), (227 as i32));
                    }
                }
            }
            break '__lbl_fail;
        }
        result = ipa3_reset_gsi_channel(((ipa_ep_idx_rx) as u32));
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_qdss %s:%d Failed resetting QDSS gsi channel\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_disconn_pipes\0".as_ptr()) as *const u8), (234 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_qdss %s:%d Failed resetting QDSS gsi channel\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_disconn_pipes\0".as_ptr()) as *const u8), (234 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_qdss %s:%d Failed resetting QDSS gsi channel\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_disconn_pipes\0".as_ptr()) as *const u8), (234 as i32));
                    }
                }
            }
            break '__lbl_fail;
        }
        {
            { {
}
_printk(((b"\x013ipa_qdss %s:%d Resetting DMA %d to %d\0".as_ptr()) as *const u8), ((b"ipa_qdss_disconn_pipes\0".as_ptr()) as *const u8), (240 as i32), (106 as i32), (107 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_qdss %s:%d Resetting DMA %d to %d\0".as_ptr()) as *const u8), ((b"ipa_qdss_disconn_pipes\0".as_ptr()) as *const u8), (240 as i32), (106 as i32), (107 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_qdss %s:%d Resetting DMA %d to %d\0".as_ptr()) as *const u8), ((b"ipa_qdss_disconn_pipes\0".as_ptr()) as *const u8), (240 as i32), (106 as i32), (107 as i32));
                }
            }
        }
        ((ep_cfg).mode).mode = (0 as u32);
        ((ep_cfg).mode).dst = (((107 as i32)) as u32);
        ((ep_cfg).seq).set_dynamic = ((1 as i32)) != 0;
        if (ipa3_cfg_ep(((ipa_get_ep_mapping((((106 as i32)) as u32))) as u32), (((((&raw mut (ep_cfg))) as *mut ipa_ep_cfg)) as *const ipa_ep_cfg))) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Resetting DMA mode failed\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_disconn_pipes\0".as_ptr()) as *const u8), (246 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Resetting DMA mode failed\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_disconn_pipes\0".as_ptr()) as *const u8), (246 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Resetting DMA mode failed\n\0".as_ptr()) as *const u8), ((b"ipa_qdss_disconn_pipes\0".as_ptr()) as *const u8), (246 as i32));
                        }
                    }
                }
            }
        }
        ep_rx = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx_rx) as isize))) as *mut ipa3_ep_context);
        gsi_dealloc_channel((*(ep_rx)).gsi_chan_hdl);
        memset(((ep_rx) as *mut core::ffi::c_void), (0 as i32), (480u64));
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_qdss.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_qdss.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_qdss.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (254 as i32);
            (log_info).r#type = (((1 as i32)) as u32);
            (log_info).id_string = ((b"ipa_qdss_disconn_pipes\0".as_ptr()) as *const u8);
            ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_qdss %s:%d QDSS disconnect pipe success\0".as_ptr()) as *const u8), ((b"ipa_qdss_disconn_pipes\0".as_ptr()) as *const u8), (255 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_qdss %s:%d QDSS disconnect pipe success\0".as_ptr()) as *const u8), ((b"ipa_qdss_disconn_pipes\0".as_ptr()) as *const u8), (255 as i32));
                }
            }
        }
        return (0 as i32);
    } // label: fail
    {
        (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_qdss.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_qdss.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_qdss.c\0".as_ptr()) as *mut u8) });
        (log_info__1).line = (259 as i32);
        (log_info__1).r#type = (((1 as i32)) as u32);
        (log_info__1).id_string = ((b"ipa_qdss_disconn_pipes\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
    }
    return ((2 as i32)).wrapping_neg();
    0 as i32
}

