// ===========================================================================
// LAYER 1: Module Core Logic — rndis_ipa
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_clients/rndis_ipa.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_ipam_t53_trace_rndis_netif_ni"]
    fn trace_rndis_netif_ni(proto: u64);
    #[link_name = "__kabi_wrap_ipam_t53_trace_rndis_status_rcvd"]
    fn trace_rndis_status_rcvd(proto: u64);
    #[link_name = "__kabi_wrap_ipam_t53_trace_rndis_tx_dp"]
    fn trace_rndis_tx_dp(proto: u64);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut ipa_rndis_logbuf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    #[unsafe(no_mangle)]
    pub static mut __packed__: rndis_pkt_hdr = unsafe { core::mem::zeroed() };
    pub static mut rndis_ipa: *mut rndis_ipa_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rndis_ipa_dev);
    pub static rndis_ipa_netdev_ops: net_device_ops = unsafe { { let mut __init: net_device_ops = core::mem::zeroed();
__init.ndo_open = Some(rndis_ipa_open);
__init.ndo_stop = Some(rndis_ipa_stop);
__init.ndo_start_xmit = Some(rndis_ipa_start_xmit);
__init.ndo_tx_timeout = Some(rndis_ipa_tx_timeout);
__init.ndo_get_stats = Some(rndis_ipa_get_stats);
__init.ndo_set_mac_address = Some(eth_mac_addr);
__init } };
    pub static rndis_ipa_debugfs_atomic_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(rndis_ipa_debugfs_atomic_open);
__init.read = Some(rndis_ipa_debugfs_atomic_read);
__init } };
    pub static rndis_ipa_aggr_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(rndis_ipa_debugfs_aggr_open);
__init.write = Some(rndis_ipa_debugfs_aggr_write);
__init } };
    pub static mut ipa_to_usb_ep_cfg: ipa_ep_cfg = unsafe { { let mut __init: ipa_ep_cfg = core::mem::zeroed();
__init.mode.mode = (0 as u32);
__init.mode.dst = (((33 as i32)) as u32);
__init.hdr.hdr_len = (((58 as u64)) as u32);
__init.hdr.hdr_ofst_metadata_valid = (0 as u32);
__init.hdr.hdr_ofst_metadata = (0 as u32);
__init.hdr.hdr_additional_const_len = (((14 as i32)) as u32);
__init.hdr.hdr_ofst_pkt_size_valid = (((1 as i32)) as u32);
__init.hdr.hdr_ofst_pkt_size = (((12 as u64)) as u32);
__init.hdr.hdr_a5_mux = (0 as u32);
__init.hdr.hdr_remove_additional = (0 as u32);
__init.hdr.hdr_metadata_reg_valid = (0 as u32);
__init.hdr_ext.hdr_pad_to_alignment = (0 as u32);
__init.hdr_ext.hdr_total_len_or_pad_offset = (((4 as u64)) as u32);
__init.hdr_ext.hdr_payload_len_inc_padding = ((0 as i32)) != 0;
__init.hdr_ext.hdr_total_len_or_pad = (((1 as i32)) as u32);
__init.hdr_ext.hdr_total_len_or_pad_valid = ((1 as i32)) != 0;
__init.hdr_ext.hdr_little_endian = ((1 as i32)) != 0;
__init.aggr.aggr_en = (((1 as i32)) as u32);
__init.aggr.aggr = (((4 as i32)) as u32);
__init.aggr.aggr_byte_limit = (((4 as i32)) as u32);
__init.aggr.aggr_time_limit = (((1000 as i32)) as u32);
__init.aggr.aggr_pkt_limit = (0 as u32);
__init.deaggr.deaggr_hdr_len = (0 as u32);
__init.deaggr.packet_offset_valid = ((0 as i32)) != 0;
__init.deaggr.packet_offset_location = (0 as u32);
__init.deaggr.max_packet_len = (0 as u32);
__init.route.rt_tbl_hdl = (0 as u32);
__init.nat.nat_en = (((1 as i32)) as u32);
__init } };
    pub static mut usb_to_ipa_ep_cfg_deaggr_dis: ipa_ep_cfg = unsafe { { let mut __init: ipa_ep_cfg = core::mem::zeroed();
__init.mode.mode = (0 as u32);
__init.mode.dst = (((33 as i32)) as u32);
__init.hdr.hdr_len = (((58 as u64)) as u32);
__init.hdr.hdr_ofst_metadata_valid = (0 as u32);
__init.hdr.hdr_ofst_metadata = (0 as u32);
__init.hdr.hdr_additional_const_len = (0 as u32);
__init.hdr.hdr_ofst_pkt_size_valid = (((1 as i32)) as u32);
__init.hdr.hdr_ofst_pkt_size = (((56 as u64)) as u32);
__init.hdr.hdr_a5_mux = (0 as u32);
__init.hdr.hdr_remove_additional = (0 as u32);
__init.hdr.hdr_metadata_reg_valid = (((1 as i32)) as u32);
__init.hdr_ext.hdr_pad_to_alignment = (0 as u32);
__init.hdr_ext.hdr_total_len_or_pad_offset = (((4 as u64)) as u32);
__init.hdr_ext.hdr_payload_len_inc_padding = ((0 as i32)) != 0;
__init.hdr_ext.hdr_total_len_or_pad = (((1 as i32)) as u32);
__init.hdr_ext.hdr_total_len_or_pad_valid = ((1 as i32)) != 0;
__init.hdr_ext.hdr_little_endian = ((1 as i32)) != 0;
__init.aggr.aggr_en = (0 as u32);
__init.aggr.aggr = (0 as u32);
__init.aggr.aggr_byte_limit = (0 as u32);
__init.aggr.aggr_time_limit = (0 as u32);
__init.aggr.aggr_pkt_limit = (0 as u32);
__init.deaggr.deaggr_hdr_len = (0 as u32);
__init.deaggr.packet_offset_valid = ((0 as i32)) != 0;
__init.deaggr.packet_offset_location = (0 as u32);
__init.deaggr.max_packet_len = (0 as u32);
__init.route.rt_tbl_hdl = (0 as u32);
__init.nat.nat_en = (0 as u32);
__init } };
    pub static mut usb_to_ipa_ep_cfg_deaggr_en: ipa_ep_cfg = unsafe { { let mut __init: ipa_ep_cfg = core::mem::zeroed();
__init.mode.mode = (0 as u32);
__init.mode.dst = (((33 as i32)) as u32);
__init.hdr.hdr_len = (((14 as i32)) as u32);
__init.hdr.hdr_ofst_metadata_valid = (0 as u32);
__init.hdr.hdr_ofst_metadata = (0 as u32);
__init.hdr.hdr_additional_const_len = (0 as u32);
__init.hdr.hdr_ofst_pkt_size_valid = (((1 as i32)) as u32);
__init.hdr.hdr_ofst_pkt_size = (((12 as u64)) as u32);
__init.hdr.hdr_a5_mux = (0 as u32);
__init.hdr.hdr_remove_additional = (0 as u32);
__init.hdr.hdr_metadata_reg_valid = (((1 as i32)) as u32);
__init.hdr_ext.hdr_pad_to_alignment = (0 as u32);
__init.hdr_ext.hdr_total_len_or_pad_offset = (((4 as u64)) as u32);
__init.hdr_ext.hdr_payload_len_inc_padding = ((0 as i32)) != 0;
__init.hdr_ext.hdr_total_len_or_pad = (((1 as i32)) as u32);
__init.hdr_ext.hdr_total_len_or_pad_valid = ((1 as i32)) != 0;
__init.hdr_ext.hdr_little_endian = ((1 as i32)) != 0;
__init.aggr.aggr_en = (((2 as i32)) as u32);
__init.aggr.aggr = (((4 as i32)) as u32);
__init.aggr.aggr_byte_limit = (0 as u32);
__init.aggr.aggr_time_limit = (0 as u32);
__init.aggr.aggr_pkt_limit = (0 as u32);
__init.deaggr.deaggr_hdr_len = (((44u64)) as u32);
__init.deaggr.syspipe_err_detection = ((1 as i32)) != 0;
__init.deaggr.packet_offset_valid = ((1 as i32)) != 0;
__init.deaggr.packet_offset_location = (((8 as i32)) as u32);
__init.deaggr.ignore_min_pkt_err = ((1 as i32)) != 0;
__init.deaggr.max_packet_len = (((8192 as i32)) as u32);
__init.route.rt_tbl_hdl = (0 as u32);
__init.nat.nat_en = (0 as u32);
__init } };
    pub static mut rndis_template_hdr: rndis_pkt_hdr = unsafe { { let mut __init: rndis_pkt_hdr = core::mem::zeroed();
__init.msg_type = (((1 as i32)) as u32);
__init.msg_len = (((44u64)) as u32);
__init.data_ofst = (((36 as u64)) as u32);
__init.data_len = (0 as u32);
__init.zeroes[0] = (0 as u32);
__init } };
    pub static mut qmap_template_hdr: qmap_hdr = unsafe { { let mut __init: qmap_hdr = core::mem::zeroed();
qmap_hdr::__bf_set_pad(&raw mut __init, (0 as u16));
qmap_hdr::__bf_set_next_hdr(&raw mut __init, (((1 as i32)) as u16));
qmap_hdr::__bf_set_cd(&raw mut __init, (0 as u16));
qmap_hdr::__bf_set_mux_id(&raw mut __init, (0 as u16));
qmap_hdr::__bf_set_packet_len_with_pad(&raw mut __init, (0 as u16));
qmap_hdr::__bf_set_ext_next_hdr(&raw mut __init, (0 as u16));
qmap_hdr::__bf_set_hdr_type(&raw mut __init, (((3 as i32)) as u16));
qmap_hdr::__bf_set_additional_hdr_size(&raw mut __init, (0 as u16));
qmap_hdr::__bf_set_reserved(&raw mut __init, (0 as u16));
qmap_hdr::__bf_set_zero_checksum(&raw mut __init, (0 as u16));
qmap_hdr::__bf_set_ip_id_cfg(&raw mut __init, (0 as u16));
qmap_hdr::__bf_set_segment_size(&raw mut __init, (0 as u16));
__init } };
}
use __globals::ipa_rndis_logbuf;
pub use __globals::__packed__;
use __globals::rndis_ipa;
use __globals::rndis_ipa_netdev_ops;
use __globals::rndis_ipa_debugfs_atomic_ops;
use __globals::rndis_ipa_aggr_ops;
use __globals::ipa_to_usb_ep_cfg;
use __globals::usb_to_ipa_ep_cfg_deaggr_dis;
use __globals::usb_to_ipa_ep_cfg_deaggr_en;
use __globals::rndis_template_hdr;
use __globals::qmap_template_hdr;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rndis_ipa_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rndis_ipa_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rndis_ipa_pipe_connect_notify: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rndis_ipa_pipe_connect_notify ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rndis_ipa_pipe_disconnect_notify: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rndis_ipa_pipe_disconnect_notify ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rndis_ipa_cleanup: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rndis_ipa_cleanup ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rndis_ipa_init_module: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rndis_ipa_init_module ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rndis_ipa_cleanup_module: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rndis_ipa_cleanup_module ; .previous");

// source line 532
unsafe extern "C" fn rndis_ipa_msg_free_cb(mut buff: *mut core::ffi::c_void, mut len: u32, mut r#type: u32) {
    kfree(((buff) as *const core::ffi::c_void));
}

// source line 563
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rndis_ipa_init(mut params: *mut ipa_usb_init_params) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut net: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut rndis_ipa_ctx: *mut rndis_ipa_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rndis_ipa_dev);
    let mut ret: i32 = 0 as i32;
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_fail_alloc_etherdev: {
        '__lbl_fail_netdev_priv: {
            '__lbl_fail_set_device_ethernet: {
                '__lbl_fail_get_vlan_mode: {
                    '__lbl_fail_hdrs_cfg: {
                        '__lbl_fail_add_hdrs_hpc: {
                            '__lbl_fail_register_tx: {
                                '__lbl_fail_register_netdev: {
                                    result = (0 as i32);
                                    {
                                        (0 as i32);
                                        if !(ipa_rndis_logbuf).is_null() {
                                            {
                                                if !(ipa_rndis_logbuf).is_null() {
                                                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d begin\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (570 as i32));
                                                }
                                            }
                                        }
                                    }
                                    {
                                        (0 as i32);
                                        if !(ipa_rndis_logbuf).is_null() {
                                            {
                                                if !(ipa_rndis_logbuf).is_null() {
                                                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d %s initializing\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (571 as i32), ((b"RNDIS_IPA\0".as_ptr()) as *mut u8));
                                                }
                                            }
                                        }
                                    }
                                    ret = (0 as i32);
                                    {
                                        if (!(!(params).is_null())) {
                                            {
                                                { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: null pointer #ptr\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (573 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
                                                if !(ipa_rndis_logbuf).is_null() {
                                                    {
                                                        if !(ipa_rndis_logbuf).is_null() {
                                                            ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d null pointer #ptr\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (573 as i32));
                                                        }
                                                    }
                                                }
                                            }
                                            ret = ((22 as i32)).wrapping_neg();
                                        }
                                    }
                                    if (ret) != 0 {
                                        return ret;
                                    }
                                    {
                                        (0 as i32);
                                        if !(ipa_rndis_logbuf).is_null() {
                                            {
                                                if !(ipa_rndis_logbuf).is_null() {
                                                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d host_ethaddr=%pM, device_ethaddr=%pM\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (580 as i32), (((&raw mut (*(params)).host_ethaddr)) as *mut u8), (((&raw mut (*(params)).device_ethaddr)) as *mut u8));
                                                }
                                            }
                                        }
                                    }
                                    net = alloc_etherdev_mqs((((216u64)) as i32), (((1 as i32)) as u32), (((1 as i32)) as u32));
                                    if (!(!(net).is_null())) {
                                        result = ((12 as i32)).wrapping_neg();
                                        {
                                            { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: fail to allocate Ethernet device\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (585 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
                                            if !(ipa_rndis_logbuf).is_null() {
                                                {
                                                    if !(ipa_rndis_logbuf).is_null() {
                                                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d fail to allocate Ethernet device\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (585 as i32));
                                                    }
                                                }
                                            }
                                        }
                                        break '__lbl_fail_alloc_etherdev;
                                    }
                                    {
                                        (0 as i32);
                                        if !(ipa_rndis_logbuf).is_null() {
                                            {
                                                if !(ipa_rndis_logbuf).is_null() {
                                                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d network device was successfully allocated\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (588 as i32));
                                                }
                                            }
                                        }
                                    }
                                    rndis_ipa_ctx = ((netdev_priv(((net) as *const net_device))) as *mut rndis_ipa_dev);
                                    if (!(!(rndis_ipa_ctx).is_null())) {
                                        result = ((12 as i32)).wrapping_neg();
                                        {
                                            { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: fail to extract netdev priv\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (593 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
                                            if !(ipa_rndis_logbuf).is_null() {
                                                {
                                                    if !(ipa_rndis_logbuf).is_null() {
                                                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d fail to extract netdev priv\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (593 as i32));
                                                    }
                                                }
                                            }
                                        }
                                        break '__lbl_fail_netdev_priv;
                                    }
                                    memset(((rndis_ipa_ctx) as *mut core::ffi::c_void), (0 as i32), (216u64));
                                    {
                                        (0 as i32);
                                        if !(ipa_rndis_logbuf).is_null() {
                                            {
                                                if !(ipa_rndis_logbuf).is_null() {
                                                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d rndis_ipa_ctx (private)=%pK\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (597 as i32), rndis_ipa_ctx);
                                                }
                                            }
                                        }
                                    }
                                    {
                                        spinlock_check((((&raw mut (*(rndis_ipa_ctx)).state_lock)) as *mut spinlock));
                                        (*((((&raw mut (*(rndis_ipa_ctx)).state_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                                    }
                                    (*(rndis_ipa_ctx)).net = net;
                                    (*(rndis_ipa_ctx)).tx_filter = ((0 as i32)) != 0;
                                    (*(rndis_ipa_ctx)).rx_filter = ((0 as i32)) != 0;
                                    (*(rndis_ipa_ctx)).icmp_filter = ((1 as i32)) != 0;
                                    (*(rndis_ipa_ctx)).tx_dropped = (0 as u32);
                                    (*(rndis_ipa_ctx)).rx_dropped = (0 as u32);
                                    (*(rndis_ipa_ctx)).tx_dump_enable = ((0 as i32)) != 0;
                                    (*(rndis_ipa_ctx)).rx_dump_enable = ((0 as i32)) != 0;
                                    (*(rndis_ipa_ctx)).deaggregation_enable = ((0 as i32)) != 0;
                                    (*(rndis_ipa_ctx)).outstanding_high = (((64 as i32)) as u32);
                                    (*(rndis_ipa_ctx)).outstanding_low = (((32 as i32)) as u32);
                                    atomic_set((((&raw mut (*(rndis_ipa_ctx)).outstanding_pkts)) as *mut atomic_t), (0 as i32));
                                    memcpy((((((&raw mut (*(rndis_ipa_ctx)).device_ethaddr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(params)).device_ethaddr)) as *mut u8)) as *const core::ffi::c_void), (6u64));
                                    memcpy((((((&raw mut (*(rndis_ipa_ctx)).host_ethaddr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(params)).host_ethaddr)) as *mut u8)) as *const core::ffi::c_void), (6u64));
                                    {
                                        {
                                            {
                                                __init_work((((&raw mut (*((((&raw mut (*(rndis_ipa_ctx)).xmit_error_delayed_work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                                                (*((((&raw mut (*((((&raw mut (*(rndis_ipa_ctx)).xmit_error_delayed_work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(rndis_ipa_ctx)).xmit_error_delayed_work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                                                (*((((&raw mut (*((((&raw mut (*(rndis_ipa_ctx)).xmit_error_delayed_work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(rndis_ipa_xmit_error_aftercare_wq);
                                            }
                                        }
                                        timer_init_key((((&raw mut (*((((&raw mut (*(rndis_ipa_ctx)).xmit_error_delayed_work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
                                    }
                                    (*(rndis_ipa_ctx)).error_msec_sleep_time = (((500 as i32)) as u32);
                                    {
                                        (0 as i32);
                                        if !(ipa_rndis_logbuf).is_null() {
                                            {
                                                if !(ipa_rndis_logbuf).is_null() {
                                                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d internal data structures were set\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (624 as i32));
                                                }
                                            }
                                        }
                                    }
                                    if (!(((*(params)).device_ready_notify).is_some())) {
                                        (0 as i32);
                                        if !(ipa_rndis_logbuf).is_null() {
                                            {
                                                if !(ipa_rndis_logbuf).is_null() {
                                                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d device_ready_notify() was not supplied\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (627 as i32));
                                                }
                                            }
                                        }
                                    }
                                    (*(rndis_ipa_ctx)).device_ready_notify = (*(params)).device_ready_notify;
                                    snprintf((((&raw mut (*(net)).name)) as *mut u8), (16u64), ((b"%s%%d\0".as_ptr()) as *const u8), ((b"rndis\0".as_ptr()) as *mut u8));
                                    {
                                        (0 as i32);
                                        if !(ipa_rndis_logbuf).is_null() {
                                            {
                                                if !(ipa_rndis_logbuf).is_null() {
                                                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d Setting network interface driver name to: %s\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (633 as i32), (((&raw mut (*(net)).name)) as *mut u8));
                                                }
                                            }
                                        }
                                    }
                                    (*(net)).netdev_ops = (((&raw const (rndis_ipa_netdev_ops))) as *const net_device_ops);
                                    (*(net)).watchdog_timeo = (1500 as i32);
                                    (*(net)).needed_headroom = (((44u64)) as u16);
                                    {
                                        (0 as i32);
                                        if !(ipa_rndis_logbuf).is_null() {
                                            {
                                                if !(ipa_rndis_logbuf).is_null() {
                                                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d Needed headroom for RNDIS header set to %d\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (641 as i32), (((*(net)).needed_headroom) as i32));
                                                }
                                            }
                                        }
                                    }
                                    rndis_ipa_debugfs_init(rndis_ipa_ctx);
                                    result = rndis_ipa_set_device_ethernet_addr(net, (((&raw mut (*(rndis_ipa_ctx)).device_ethaddr)) as *mut u8));
                                    if (result) != 0 {
                                        {
                                            { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: set device MAC failed\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (648 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
                                            if !(ipa_rndis_logbuf).is_null() {
                                                {
                                                    if !(ipa_rndis_logbuf).is_null() {
                                                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d set device MAC failed\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (648 as i32));
                                                    }
                                                }
                                            }
                                        }
                                        break '__lbl_fail_set_device_ethernet;
                                    }
                                    {
                                        (0 as i32);
                                        if !(ipa_rndis_logbuf).is_null() {
                                            {
                                                if !(ipa_rndis_logbuf).is_null() {
                                                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d Device Ethernet address set %pM\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (651 as i32), (*(net)).dev_addr);
                                                }
                                            }
                                        }
                                    }
                                    if (ipa_is_vlan_mode((((3 as i32)) as u32), (((&raw mut (*(rndis_ipa_ctx)).is_vlan_mode)) as *mut bool))) != 0 {
                                        {
                                            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"rndis_ipa_init\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: couldn't acquire vlan mode, is ipa ready?\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (655 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
}
 };
                                            if !(ipa_rndis_logbuf).is_null() {
                                                {
                                                    if !(ipa_rndis_logbuf).is_null() {
                                                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d couldn't acquire vlan mode, is ipa ready?\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (655 as i32));
                                                    }
                                                }
                                            }
                                        }
                                        break '__lbl_fail_get_vlan_mode;
                                    }
                                    {
                                        (0 as i32);
                                        if !(ipa_rndis_logbuf).is_null() {
                                            {
                                                if !(ipa_rndis_logbuf).is_null() {
                                                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d is_vlan_mode %d\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (658 as i32), (((*(rndis_ipa_ctx)).is_vlan_mode) as i32));
                                                }
                                            }
                                        }
                                    }
                                    (*(rndis_ipa_ctx)).is_ulso_mode = ipa3_is_ulso_supported();
                                    {
                                        (0 as i32);
                                        if !(ipa_rndis_logbuf).is_null() {
                                            {
                                                if !(ipa_rndis_logbuf).is_null() {
                                                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d is_ulso_mode=%d\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (661 as i32), (((*(rndis_ipa_ctx)).is_ulso_mode) as i32));
                                                }
                                            }
                                        }
                                    }
                                    result = rndis_ipa_hdrs_cfg(rndis_ipa_ctx, (((((&raw mut (*(params)).host_ethaddr)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (*(params)).device_ethaddr)) as *mut u8)) as *const core::ffi::c_void));
                                    if (result) != 0 {
                                        {
                                            { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: fail on ipa hdrs set\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (666 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
                                            if !(ipa_rndis_logbuf).is_null() {
                                                {
                                                    if !(ipa_rndis_logbuf).is_null() {
                                                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d fail on ipa hdrs set\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (666 as i32));
                                                    }
                                                }
                                            }
                                        }
                                        break '__lbl_fail_hdrs_cfg;
                                    }
                                    {
                                        (0 as i32);
                                        if !(ipa_rndis_logbuf).is_null() {
                                            {
                                                if !(ipa_rndis_logbuf).is_null() {
                                                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d IPA header-insertion configured for Ethernet\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (669 as i32));
                                                }
                                            }
                                        }
                                    }
                                    if (*(rndis_ipa_ctx)).is_ulso_mode {
                                        result = rndis_ipa_hdrs_hpc_cfg(rndis_ipa_ctx);
                                        if (result) != 0 {
                                            {
                                                { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: fail on ipa hdrs hpc set\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (674 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
                                                if !(ipa_rndis_logbuf).is_null() {
                                                    {
                                                        if !(ipa_rndis_logbuf).is_null() {
                                                            ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d fail on ipa hdrs hpc set\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (674 as i32));
                                                        }
                                                    }
                                                }
                                            }
                                            break '__lbl_fail_add_hdrs_hpc;
                                        }
                                        {
                                            (0 as i32);
                                            if !(ipa_rndis_logbuf).is_null() {
                                                {
                                                    if !(ipa_rndis_logbuf).is_null() {
                                                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d IPA header-insertion configured for RNDIS\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (677 as i32));
                                                    }
                                                }
                                            }
                                        }
                                        (*((*(rndis_ipa_ctx)).net)).hw_features = (1099511627776 as u64);
                                        { let __lp = ((&raw mut (*((*(rndis_ipa_ctx)).net)).hw_features)) as *mut u64; let __old = *__lp; let __nv = (__old | ((18 as u64))); *__lp = __nv; __nv };
                                        { let __lp = ((&raw mut (*((*(rndis_ipa_ctx)).net)).hw_features)) as *mut u64; let __old = *__lp; let __nv = (__old | ((1 as u64))); *__lp = __nv; __nv };
                                        { let __lp = ((&raw mut (*((*(rndis_ipa_ctx)).net)).hw_features)) as *mut u64; let __old = *__lp; let __nv = (__old | ((36028797018963968 as u64))); *__lp = __nv; __nv };
                                        { let __lp = ((&raw mut (*((*(rndis_ipa_ctx)).net)).hw_features)) as *mut u64; let __old = *__lp; let __nv = (__old | ((8589934592 as u64))); *__lp = __nv; __nv };
                                        { let __lp = ((&raw mut (*((*(rndis_ipa_ctx)).net)).hw_features)) as *mut u64; let __old = *__lp; let __nv = (__old | ((1900544 as u64))); *__lp = __nv; __nv };
                                        (*((*(rndis_ipa_ctx)).net)).gso_max_size = (((64000 as i32)) as u32);
                                    }
                                    result = rndis_ipa_register_properties((((&raw mut (*(net)).name)) as *mut u8), (*(rndis_ipa_ctx)).is_vlan_mode);
                                    if (result) != 0 {
                                        {
                                            { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: fail on properties set\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (692 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
                                            if !(ipa_rndis_logbuf).is_null() {
                                                {
                                                    if !(ipa_rndis_logbuf).is_null() {
                                                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d fail on properties set\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (692 as i32));
                                                    }
                                                }
                                            }
                                        }
                                        break '__lbl_fail_register_tx;
                                    }
                                    {
                                        (0 as i32);
                                        if !(ipa_rndis_logbuf).is_null() {
                                            {
                                                if !(ipa_rndis_logbuf).is_null() {
                                                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d 2 TX and 2 RX properties were registered\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (695 as i32));
                                                }
                                            }
                                        }
                                    }
                                    netif_carrier_off(net);
                                    {
                                        (0 as i32);
                                        if !(ipa_rndis_logbuf).is_null() {
                                            {
                                                if !(ipa_rndis_logbuf).is_null() {
                                                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d set carrier off until pipes are connected\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (698 as i32));
                                                }
                                            }
                                        }
                                    }
                                    result = register_netdev(net);
                                    if (result) != 0 {
                                        {
                                            { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: register_netdev failed: %d\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (702 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8), result) };
                                            if !(ipa_rndis_logbuf).is_null() {
                                                {
                                                    if !(ipa_rndis_logbuf).is_null() {
                                                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d register_netdev failed: %d\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (702 as i32), result);
                                                    }
                                                }
                                            }
                                        }
                                        break '__lbl_fail_register_netdev;
                                    }
                                    {
                                        (0 as i32);
                                        if !(ipa_rndis_logbuf).is_null() {
                                            {
                                                if !(ipa_rndis_logbuf).is_null() {
                                                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d netdev:%s registration succeeded, index=%d\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (707 as i32), (((&raw mut (*(net)).name)) as *mut u8), (*(net)).ifindex);
                                                }
                                            }
                                        }
                                    }
                                    if ipa_get_lan_rx_napi() {
                                        (*(rndis_ipa_ctx)).netif_rx_function = Some(netif_receive_skb);
                                        {
                                            (0 as i32);
                                            if !(ipa_rndis_logbuf).is_null() {
                                                {
                                                    if !(ipa_rndis_logbuf).is_null() {
                                                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d LAN RX NAPI enabled = True\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (711 as i32));
                                                    }
                                                }
                                            }
                                        }
                                    } else {
                                        (*(rndis_ipa_ctx)).netif_rx_function = Some(netif_rx);
                                        {
                                            (0 as i32);
                                            if !(ipa_rndis_logbuf).is_null() {
                                                {
                                                    if !(ipa_rndis_logbuf).is_null() {
                                                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d LAN RX NAPI enabled = False\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (718 as i32));
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    if (*(rndis_ipa_ctx)).is_vlan_mode {
                                        qmap_hdr::__bf_set_additional_hdr_size((((&raw mut (qmap_template_hdr))) as *mut qmap_hdr), (((4 as i32)) as u16));
                                    }
                                    rndis_ipa = rndis_ipa_ctx;
                                    (*(params)).ipa_rx_notify = Some(rndis_ipa_packet_receive_notify);
                                    (*(params)).ipa_tx_notify = Some(rndis_ipa_tx_complete_notify);
                                    (*(params)).private = ((rndis_ipa_ctx) as *mut core::ffi::c_void);
                                    (*(params)).skip_ep_cfg = ((0 as i32)) != 0;
                                    (*(rndis_ipa_ctx)).state = (((1 as i32)) as u32);
                                    {
                                        (0 as i32);
                                        if !(ipa_rndis_logbuf).is_null() {
                                            {
                                                if !(ipa_rndis_logbuf).is_null() {
                                                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d Driver state: %s\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (731 as i32), rndis_ipa_state_string((*(rndis_ipa_ctx)).state));
                                                }
                                            }
                                        }
                                    }
                                    { {
}
_printk(((b"\x016RNDIS_IPA NetDev was initialized\n\0".as_ptr()) as *const u8)) };
                                    {
                                        (0 as i32);
                                        if !(ipa_rndis_logbuf).is_null() {
                                            {
                                                if !(ipa_rndis_logbuf).is_null() {
                                                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d end\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init\0".as_ptr()) as *const u8), (734 as i32));
                                                }
                                            }
                                        }
                                    }
                                    return (0 as i32);
                                } // label: fail_register_netdev
                                rndis_ipa_deregister_properties((((&raw mut (*(net)).name)) as *mut u8));
                            } // label: fail_register_tx
                            if (*(rndis_ipa_ctx)).is_ulso_mode {
                                ipa_hdrs_hpc_destroy((*(rndis_ipa_ctx)).rndis_hdr_hdl);
                            }
                        } // label: fail_add_hdrs_hpc
                        rndis_ipa_hdrs_destroy(rndis_ipa_ctx);
                    } // label: fail_hdrs_cfg
                } // label: fail_get_vlan_mode
            } // label: fail_set_device_ethernet
            rndis_ipa_debugfs_destroy(rndis_ipa_ctx);
        } // label: fail_netdev_priv
        free_netdev(net);
    } // label: fail_alloc_etherdev
    return result;
    0 as i32
}

// source line 783
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rndis_ipa_pipe_connect_notify(mut usb_to_ipa_hdl: u32, mut ipa_to_usb_hdl: u32, mut max_xfer_size_bytes_to_dev: u32, mut max_packet_number_to_dev: u32, mut max_xfer_size_bytes_to_host: u32, mut private: *mut core::ffi::c_void) -> i32 {
    let mut rndis_ipa_ctx: *mut rndis_ipa_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rndis_ipa_dev);
    let mut next_state: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut rndis_msg: *mut ipa_ecm_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ecm_msg);
    let mut msg_meta: ipa_msg_meta = core::mem::zeroed::<ipa_msg_meta>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail_register_pm: {
        '__lbl_fail: {
            rndis_ipa_ctx = ((private) as *mut rndis_ipa_dev);
            {
                (0 as i32);
                if !(ipa_rndis_logbuf).is_null() {
                    {
                        if !(ipa_rndis_logbuf).is_null() {
                            ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d begin\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_connect_notify\0".as_ptr()) as *const u8), (799 as i32));
                        }
                    }
                }
            }
            ret = (0 as i32);
            {
                if (!(!(private).is_null())) {
                    {
                        { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: null pointer #ptr\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_connect_notify\0".as_ptr()) as *const u8), (802 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
                        if !(ipa_rndis_logbuf).is_null() {
                            {
                                if !(ipa_rndis_logbuf).is_null() {
                                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d null pointer #ptr\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_connect_notify\0".as_ptr()) as *const u8), (802 as i32));
                                }
                            }
                        }
                    }
                    ret = ((22 as i32)).wrapping_neg();
                }
            }
            if (ret) != 0 {
                return ret;
            }
            {
                (0 as i32);
                if !(ipa_rndis_logbuf).is_null() {
                    {
                        if !(ipa_rndis_logbuf).is_null() {
                            ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d usb_to_ipa_hdl=%d, ipa_to_usb_hdl=%d, private=0x%pK\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_connect_notify\0".as_ptr()) as *const u8), (809 as i32), usb_to_ipa_hdl, ipa_to_usb_hdl, private);
                        }
                    }
                }
            }
            {
                (0 as i32);
                if !(ipa_rndis_logbuf).is_null() {
                    {
                        if !(ipa_rndis_logbuf).is_null() {
                            ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d max_xfer_sz_to_dev=%d, max_pkt_num_to_dev=%d\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_connect_notify\0".as_ptr()) as *const u8), (813 as i32), max_xfer_size_bytes_to_dev, max_packet_number_to_dev);
                        }
                    }
                }
            }
            {
                (0 as i32);
                if !(ipa_rndis_logbuf).is_null() {
                    {
                        if !(ipa_rndis_logbuf).is_null() {
                            ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d max_xfer_sz_to_host=%d\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_connect_notify\0".as_ptr()) as *const u8), (816 as i32), max_xfer_size_bytes_to_host);
                        }
                    }
                }
            }
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(rndis_ipa_ctx)).state_lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            next_state = ((rndis_ipa_next_state((*(rndis_ipa_ctx)).state, (((1 as i32)) as u32))) as i32);
            if ((next_state) == ((5 as i32))) {
                spin_unlock_irqrestore((((&raw mut (*(rndis_ipa_ctx)).state_lock)) as *mut spinlock), flags);
                {
                    { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: use init()/disconnect() before connect()\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_connect_notify\0".as_ptr()) as *const u8), (824 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
                    if !(ipa_rndis_logbuf).is_null() {
                        {
                            if !(ipa_rndis_logbuf).is_null() {
                                ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d use init()/disconnect() before connect()\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_connect_notify\0".as_ptr()) as *const u8), (824 as i32));
                            }
                        }
                    }
                }
                return ((1 as i32)).wrapping_neg();
            }
            spin_unlock_irqrestore((((&raw mut (*(rndis_ipa_ctx)).state_lock)) as *mut spinlock), flags);
            if ((usb_to_ipa_hdl) >= ((((134 as i32)) as u32))) {
                {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"rndis_ipa_pipe_connect_notify\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: usb_to_ipa_hdl(%d) - not valid ipa handle\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_connect_notify\0".as_ptr()) as *const u8), (832 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8), usb_to_ipa_hdl) };
}
 };
                    if !(ipa_rndis_logbuf).is_null() {
                        {
                            if !(ipa_rndis_logbuf).is_null() {
                                ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d usb_to_ipa_hdl(%d) - not valid ipa handle\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_connect_notify\0".as_ptr()) as *const u8), (832 as i32), usb_to_ipa_hdl);
                            }
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            if ((ipa_to_usb_hdl) >= ((((134 as i32)) as u32))) {
                {
                    { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"rndis_ipa_pipe_connect_notify\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: ipa_to_usb_hdl(%d) - not valid ipa handle\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_connect_notify\0".as_ptr()) as *const u8), (838 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8), ipa_to_usb_hdl) };
}
 };
                    if !(ipa_rndis_logbuf).is_null() {
                        {
                            if !(ipa_rndis_logbuf).is_null() {
                                ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d ipa_to_usb_hdl(%d) - not valid ipa handle\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_connect_notify\0".as_ptr()) as *const u8), (838 as i32), ipa_to_usb_hdl);
                            }
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            result = rndis_ipa_register_pm_client(rndis_ipa_ctx);
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: fail on PM register\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_connect_notify\0".as_ptr()) as *const u8), (844 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
                    if !(ipa_rndis_logbuf).is_null() {
                        {
                            if !(ipa_rndis_logbuf).is_null() {
                                ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d fail on PM register\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_connect_notify\0".as_ptr()) as *const u8), (844 as i32));
                            }
                        }
                    }
                }
                break '__lbl_fail_register_pm;
            }
            {
                (0 as i32);
                if !(ipa_rndis_logbuf).is_null() {
                    {
                        if !(ipa_rndis_logbuf).is_null() {
                            ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d PM client was registered\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_connect_notify\0".as_ptr()) as *const u8), (847 as i32));
                        }
                    }
                }
            }
            (*(rndis_ipa_ctx)).ipa_to_usb_hdl = ipa_to_usb_hdl;
            (*(rndis_ipa_ctx)).usb_to_ipa_hdl = usb_to_ipa_hdl;
            if ((max_packet_number_to_dev) > ((((1 as i32)) as u32))) {
                (*(rndis_ipa_ctx)).deaggregation_enable = ((1 as i32)) != 0;
            } else {
                (*(rndis_ipa_ctx)).deaggregation_enable = ((0 as i32)) != 0;
            }
            result = rndis_ipa_ep_registers_cfg(usb_to_ipa_hdl, ipa_to_usb_hdl, max_xfer_size_bytes_to_dev, max_xfer_size_bytes_to_host, (*((*(rndis_ipa_ctx)).net)).mtu, (*(rndis_ipa_ctx)).deaggregation_enable, (*(rndis_ipa_ctx)).is_vlan_mode);
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: fail on ep cfg\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_connect_notify\0".as_ptr()) as *const u8), (864 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
                    if !(ipa_rndis_logbuf).is_null() {
                        {
                            if !(ipa_rndis_logbuf).is_null() {
                                ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d fail on ep cfg\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_connect_notify\0".as_ptr()) as *const u8), (864 as i32));
                            }
                        }
                    }
                }
                break '__lbl_fail;
            }
            {
                (0 as i32);
                if !(ipa_rndis_logbuf).is_null() {
                    {
                        if !(ipa_rndis_logbuf).is_null() {
                            ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d end-points configured\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_connect_notify\0".as_ptr()) as *const u8), (867 as i32));
                        }
                    }
                }
            }
            netif_stop_queue((*(rndis_ipa_ctx)).net);
            {
                (0 as i32);
                if !(ipa_rndis_logbuf).is_null() {
                    {
                        if !(ipa_rndis_logbuf).is_null() {
                            ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d netif_stop_queue() was called\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_connect_notify\0".as_ptr()) as *const u8), (870 as i32));
                        }
                    }
                }
            }
            netif_carrier_on((*(rndis_ipa_ctx)).net);
            if (!(netif_carrier_ok((((*(rndis_ipa_ctx)).net) as *const net_device)))) {
                {
                    { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"rndis_ipa_pipe_connect_notify\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: netif_carrier_ok error\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_connect_notify\0".as_ptr()) as *const u8), (874 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
}
 };
                    if !(ipa_rndis_logbuf).is_null() {
                        {
                            if !(ipa_rndis_logbuf).is_null() {
                                ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d netif_carrier_ok error\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_connect_notify\0".as_ptr()) as *const u8), (874 as i32));
                            }
                        }
                    }
                }
                result = ((16 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
            {
                (0 as i32);
                if !(ipa_rndis_logbuf).is_null() {
                    {
                        if !(ipa_rndis_logbuf).is_null() {
                            ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d netif_carrier_on() was called\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_connect_notify\0".as_ptr()) as *const u8), (878 as i32));
                        }
                    }
                }
            }
            rndis_msg = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((36u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((36u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_ecm_msg);
            if (!(!(rndis_msg).is_null())) {
                result = ((12 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
            memset((((((&raw mut (msg_meta))) as *mut ipa_msg_meta)) as *mut core::ffi::c_void), (0 as i32), (4u64));
            (msg_meta).msg_type = (((19 as i32)) as u8);
            (msg_meta).msg_len = (((36u64)) as u16);
            sized_strscpy((((&raw mut (*(rndis_msg)).name)) as *mut u8), (((((&raw mut (*((*(rndis_ipa_ctx)).net)).name)) as *mut u8)) as *const u8), (((32 as i32)) as u64));
            (*(rndis_msg)).ifindex = (*((*(rndis_ipa_ctx)).net)).ifindex;
            result = ipa_send_msg((((&raw mut (msg_meta))) as *mut ipa_msg_meta), ((rndis_msg) as *mut core::ffi::c_void), Some(rndis_ipa_msg_free_cb));
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: fail to send ECM_CONNECT for rndis\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_connect_notify\0".as_ptr()) as *const u8), (895 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
                    if !(ipa_rndis_logbuf).is_null() {
                        {
                            if !(ipa_rndis_logbuf).is_null() {
                                ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d fail to send ECM_CONNECT for rndis\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_connect_notify\0".as_ptr()) as *const u8), (895 as i32));
                            }
                        }
                    }
                }
                kfree(((rndis_msg) as *const core::ffi::c_void));
                break '__lbl_fail;
            }
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(rndis_ipa_ctx)).state_lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            next_state = ((rndis_ipa_next_state((*(rndis_ipa_ctx)).state, (((1 as i32)) as u32))) as i32);
            if ((next_state) == ((5 as i32))) {
                spin_unlock_irqrestore((((&raw mut (*(rndis_ipa_ctx)).state_lock)) as *mut spinlock), flags);
                {
                    { static mut _rs__3: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"rndis_ipa_pipe_connect_notify\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: use init()/disconnect() before connect()\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_connect_notify\0".as_ptr()) as *const u8), (905 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
}
 };
                    if !(ipa_rndis_logbuf).is_null() {
                        {
                            if !(ipa_rndis_logbuf).is_null() {
                                ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d use init()/disconnect() before connect()\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_connect_notify\0".as_ptr()) as *const u8), (905 as i32));
                            }
                        }
                    }
                }
                return ((1 as i32)).wrapping_neg();
            }
            (*(rndis_ipa_ctx)).state = ((next_state) as u32);
            spin_unlock_irqrestore((((&raw mut (*(rndis_ipa_ctx)).state_lock)) as *mut spinlock), flags);
            {
                (0 as i32);
                if !(ipa_rndis_logbuf).is_null() {
                    {
                        if !(ipa_rndis_logbuf).is_null() {
                            ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d Driver state: %s\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_connect_notify\0".as_ptr()) as *const u8), (911 as i32), rndis_ipa_state_string((*(rndis_ipa_ctx)).state));
                        }
                    }
                }
            }
            if ((next_state) == ((4 as i32))) {
                rndis_ipa_enable_data_path(rndis_ipa_ctx);
            } else {
                (0 as i32);
                if !(ipa_rndis_logbuf).is_null() {
                    {
                        if !(ipa_rndis_logbuf).is_null() {
                            ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d queue shall be started after open()\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_connect_notify\0".as_ptr()) as *const u8), (916 as i32));
                        }
                    }
                }
            }
            { {
}
_printk(((b"\x016RNDIS_IPA NetDev pipes were connected\n\0".as_ptr()) as *const u8)) };
            {
                (0 as i32);
                if !(ipa_rndis_logbuf).is_null() {
                    {
                        if !(ipa_rndis_logbuf).is_null() {
                            ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d end\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_connect_notify\0".as_ptr()) as *const u8), (920 as i32));
                        }
                    }
                }
            }
            return (0 as i32);
        } // label: fail
        rndis_ipa_deregister_pm_client(rndis_ipa_ctx);
    } // label: fail_register_pm
    return result;
    0 as i32
}

// source line 943
unsafe extern "C" fn rndis_ipa_open(mut net: *mut net_device) -> i32 {
    let mut rndis_ipa_ctx: *mut rndis_ipa_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rndis_ipa_dev);
    let mut next_state: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d begin\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_open\0".as_ptr()) as *const u8), (949 as i32));
                }
            }
        }
    }
    rndis_ipa_ctx = ((netdev_priv(((net) as *const net_device))) as *mut rndis_ipa_dev);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(rndis_ipa_ctx)).state_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    next_state = ((rndis_ipa_next_state((*(rndis_ipa_ctx)).state, (((2 as i32)) as u32))) as i32);
    if ((next_state) == ((5 as i32))) {
        spin_unlock_irqrestore((((&raw mut (*(rndis_ipa_ctx)).state_lock)) as *mut spinlock), flags);
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"rndis_ipa_open\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: can't bring driver up before initialize\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_open\0".as_ptr()) as *const u8), (958 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
}
 };
            if !(ipa_rndis_logbuf).is_null() {
                {
                    if !(ipa_rndis_logbuf).is_null() {
                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d can't bring driver up before initialize\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_open\0".as_ptr()) as *const u8), (958 as i32));
                    }
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    (*(rndis_ipa_ctx)).state = ((next_state) as u32);
    spin_unlock_irqrestore((((&raw mut (*(rndis_ipa_ctx)).state_lock)) as *mut spinlock), flags);
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d Driver state: %s\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_open\0".as_ptr()) as *const u8), (966 as i32), rndis_ipa_state_string((*(rndis_ipa_ctx)).state));
                }
            }
        }
    }
    if ((next_state) == ((4 as i32))) {
        rndis_ipa_enable_data_path(rndis_ipa_ctx);
    } else {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d queue shall be started after connect()\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_open\0".as_ptr()) as *const u8), (971 as i32));
                }
            }
        }
    }
    { {
}
_printk(((b"\x016RNDIS_IPA NetDev was opened\n\0".as_ptr()) as *const u8)) };
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d end\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_open\0".as_ptr()) as *const u8), (975 as i32));
                }
            }
        }
    }
    return (0 as i32);
}

// source line 1009
unsafe extern "C" fn rndis_ipa_start_xmit(mut skb: *mut sk_buff, mut net: *mut net_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut status: i32 = 0 as i32;
    let mut rndis_ipa_ctx: *mut rndis_ipa_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rndis_ipa_dev);
    let mut skb_len: u32 = 0 as u32;
    let mut iph: *mut iphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iphdr);
    '__lbl_fail_pm_activate: {
        '__lbl_out: {
            '__lbl_fail_tx_packet: {
                status = (16 as i32);
                rndis_ipa_ctx = ((netdev_priv(((net) as *const net_device))) as *mut rndis_ipa_dev);
                skb_len = (*(skb)).len;
                netif_trans_update(net);
                (0 as i32);
                if core::hint::unlikely(netif_queue_stopped(((net) as *const net_device))) {
                    {
                        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"rndis_ipa_start_xmit\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: interface queue is stopped\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_start_xmit\0".as_ptr()) as *const u8), (1025 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
}
 };
                        if !(ipa_rndis_logbuf).is_null() {
                            {
                                if !(ipa_rndis_logbuf).is_null() {
                                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d interface queue is stopped\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_start_xmit\0".as_ptr()) as *const u8), (1025 as i32));
                                }
                            }
                        }
                    }
                    break '__lbl_out;
                }
                if core::hint::unlikely((*(rndis_ipa_ctx)).tx_dump_enable) {
                    rndis_ipa_dump_skb(skb);
                }
                if core::hint::unlikely((((*(rndis_ipa_ctx)).state) != ((((4 as i32)) as u32)))) {
                    {
                        { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"rndis_ipa_start_xmit\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: Missing pipe connected and/or iface up\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_start_xmit\0".as_ptr()) as *const u8), (1033 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
}
 };
                        if !(ipa_rndis_logbuf).is_null() {
                            {
                                if !(ipa_rndis_logbuf).is_null() {
                                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d Missing pipe connected and/or iface up\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_start_xmit\0".as_ptr()) as *const u8), (1033 as i32));
                                }
                            }
                        }
                    }
                    return (16 as i32);
                }
                if core::hint::unlikely(tx_filter(skb)) {
                    dev_kfree_skb_any(skb);
                    {
                        (0 as i32);
                        if !(ipa_rndis_logbuf).is_null() {
                            {
                                if !(ipa_rndis_logbuf).is_null() {
                                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d packet got filtered out on Tx path\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_start_xmit\0".as_ptr()) as *const u8), (1039 as i32));
                                }
                            }
                        }
                    }
                    { let __lp = ((&raw mut (*(rndis_ipa_ctx)).tx_dropped)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    status = (0 as i32);
                    break '__lbl_out;
                }
                ret = ipa_pm_activate((*(rndis_ipa_ctx)).pm_hdl);
                if (ret) != 0 {
                    {
                        (0 as i32);
                        if !(ipa_rndis_logbuf).is_null() {
                            {
                                if !(ipa_rndis_logbuf).is_null() {
                                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d Failed activate PM client\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_start_xmit\0".as_ptr()) as *const u8), (1047 as i32));
                                }
                            }
                        }
                    }
                    netif_stop_queue(net);
                    break '__lbl_fail_pm_activate;
                }
                if ((((atomic_read((((((&raw mut (*(rndis_ipa_ctx)).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t))) as u32)) >= ((*(rndis_ipa_ctx)).outstanding_high)) {
                    {
                        (0 as i32);
                        if !(ipa_rndis_logbuf).is_null() {
                            {
                                if !(ipa_rndis_logbuf).is_null() {
                                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d Outstanding high boundary reached (%d)\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_start_xmit\0".as_ptr()) as *const u8), (1055 as i32), (*(rndis_ipa_ctx)).outstanding_high);
                                }
                            }
                        }
                    }
                    netif_stop_queue(net);
                    {
                        (0 as i32);
                        if !(ipa_rndis_logbuf).is_null() {
                            {
                                if !(ipa_rndis_logbuf).is_null() {
                                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d send  queue was stopped\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_start_xmit\0".as_ptr()) as *const u8), (1057 as i32));
                                }
                            }
                        }
                    }
                    status = (16 as i32);
                    break '__lbl_out;
                }
                if ((((((*(rndis_ipa_ctx)).is_ulso_mode) as i32)) != 0) && (((((*(net)).features) & ((8591835136 as u64)))) != 0)) {
                    iph = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iphdr);
                    if ((((((((__fswab16((*(skb)).protocol)) as i32)) as u16)) as i32)) == ((2048 as i32))) {
                        iph = ip_hdr(((skb) as *const sk_buff));
                        if (((((((*(iph)).protocol) as i32)) == ((6 as i32)))) || ((((((*(iph)).protocol) as i32)) == ((17 as i32))))) {
                            skb = qmap_encapsulate_skb(skb, (((((&raw mut (qmap_template_hdr))) as *mut qmap_hdr)) as *const qmap_hdr));
                            (*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).gso_size = (((((*(net)).mtu).wrapping_sub((((40 as i32)) as u32)))) as u16);
                        }
                    } else {
                        if ((((((((__fswab16((*(skb)).protocol)) as i32)) as u16)) as i32)) == ((34525 as i32))) {
                            iph = ip_hdr(((skb) as *const sk_buff));
                            if (((((((*(((iph) as *mut ipv6hdr))).nexthdr) as i32)) == ((6 as i32)))) || ((((((*(((iph) as *mut ipv6hdr))).nexthdr) as i32)) == ((17 as i32))))) {
                                skb = qmap_encapsulate_skb(skb, (((((&raw mut (qmap_template_hdr))) as *mut qmap_hdr)) as *const qmap_hdr));
                                (*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).gso_size = (((((*(net)).mtu).wrapping_sub((((60 as i32)) as u32)))) as u16);
                            }
                        }
                    }
                } else {
                    skb = rndis_encapsulate_skb(skb, rndis_ipa_ctx);
                }
                if core::hint::unlikely(((skb_len) == ((*(skb)).len))) {
                    (*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).gso_size = (0 as u16);
                    skb = rndis_encapsulate_skb(skb, rndis_ipa_ctx);
                }
                trace_rndis_tx_dp((((*(skb)).protocol) as u64));
                ret = ipa_tx_dp((((19 as i32)) as u32), skb, (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_tx_meta));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: ipa transmit failed (%d)\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_start_xmit\0".as_ptr()) as *const u8), (1100 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8), ret) };
                        if !(ipa_rndis_logbuf).is_null() {
                            {
                                if !(ipa_rndis_logbuf).is_null() {
                                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d ipa transmit failed (%d)\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_start_xmit\0".as_ptr()) as *const u8), (1100 as i32), ret);
                                }
                            }
                        }
                    }
                    break '__lbl_fail_tx_packet;
                }
                atomic_inc((((&raw mut (*(rndis_ipa_ctx)).outstanding_pkts)) as *mut atomic_t));
                status = (0 as i32);
                break '__lbl_out;
            } // label: fail_tx_packet
            rndis_ipa_xmit_error(skb);
        } // label: out
        if ((atomic_read((((((&raw mut (*(rndis_ipa_ctx)).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
            ipa_pm_deferred_deactivate((*(rndis_ipa_ctx)).pm_hdl);
        }
    } // label: fail_pm_activate
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d packet Tx done - %s\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_start_xmit\0".as_ptr()) as *const u8), (1118 as i32), (if ((status) == ((0 as i32))) { ((b"OK\0".as_ptr()) as *mut u8) } else { ((b"FAIL\0".as_ptr()) as *mut u8) }));
                }
            }
        }
    }
    return status;
    0 as i32
}

// source line 1137
unsafe extern "C" fn rndis_ipa_tx_complete_notify(mut private: *mut core::ffi::c_void, mut evt: u32, mut data: u64) {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut rndis_ipa_ctx: *mut rndis_ipa_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rndis_ipa_dev);
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        skb = ((data) as *mut sk_buff);
        rndis_ipa_ctx = ((private) as *mut rndis_ipa_dev);
        ret = (0 as i32);
        {
            if (!(!(private).is_null())) {
                {
                    { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: null pointer #ptr\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_tx_complete_notify\0".as_ptr()) as *const u8), (1147 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
                    if !(ipa_rndis_logbuf).is_null() {
                        {
                            if !(ipa_rndis_logbuf).is_null() {
                                ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d null pointer #ptr\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_tx_complete_notify\0".as_ptr()) as *const u8), (1147 as i32));
                            }
                        }
                    }
                }
                ret = ((22 as i32)).wrapping_neg();
            }
        }
        if (ret) != 0 {
            return;
        }
        trace_rndis_status_rcvd((((*(skb)).protocol) as u64));
        {
            (0 as i32);
            if !(ipa_rndis_logbuf).is_null() {
                {
                    if !(ipa_rndis_logbuf).is_null() {
                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d Tx-complete, len=%d, skb->prot=%d, outstanding=%d\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_tx_complete_notify\0".as_ptr()) as *const u8), (1156 as i32), (*(skb)).len, (((*(skb)).protocol) as i32), atomic_read((((((&raw mut (*(rndis_ipa_ctx)).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t)));
                    }
                }
            }
        }
        if core::hint::unlikely(((evt) != ((((1 as i32)) as u32)))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"rndis_ipa_tx_complete_notify\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: unsupported event on TX call-back\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_tx_complete_notify\0".as_ptr()) as *const u8), (1159 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
}
 };
                if !(ipa_rndis_logbuf).is_null() {
                    {
                        if !(ipa_rndis_logbuf).is_null() {
                            ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d unsupported event on TX call-back\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_tx_complete_notify\0".as_ptr()) as *const u8), (1159 as i32));
                        }
                    }
                }
            }
            return;
        }
        if core::hint::unlikely((((*(rndis_ipa_ctx)).state) != ((((4 as i32)) as u32)))) {
            {
                (0 as i32);
                if !(ipa_rndis_logbuf).is_null() {
                    {
                        if !(ipa_rndis_logbuf).is_null() {
                            ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d dropping Tx-complete pkt, state=%s\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_tx_complete_notify\0".as_ptr()) as *const u8), (1166 as i32), rndis_ipa_state_string((*(rndis_ipa_ctx)).state));
                        }
                    }
                }
            }
            break '__lbl_out;
        }
        { let __lp = ((&raw mut ((*((*(rndis_ipa_ctx)).net)).stats).tx_packets)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { let __lp = ((&raw mut ((*((*(rndis_ipa_ctx)).net)).stats).tx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(skb)).len) as u64)); *__lp = __nv; __nv };
        if ((atomic_read((((((&raw mut (*(rndis_ipa_ctx)).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t))) > ((0 as i32))) {
            atomic_dec((((&raw mut (*(rndis_ipa_ctx)).outstanding_pkts)) as *mut atomic_t));
        }
        if (((((((netif_queue_stopped((((*(rndis_ipa_ctx)).net) as *const net_device))) as i32)) != 0) && ((((netif_carrier_ok((((*(rndis_ipa_ctx)).net) as *const net_device))) as i32)) != 0))) && (((((atomic_read((((((&raw mut (*(rndis_ipa_ctx)).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t))) as u32)) < ((*(rndis_ipa_ctx)).outstanding_low)))) {
            {
                (0 as i32);
                if !(ipa_rndis_logbuf).is_null() {
                    {
                        if !(ipa_rndis_logbuf).is_null() {
                            ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d outstanding low boundary reached (%d)n\0".as_ptr()) as *const u8), ((b"rndis_ipa_tx_complete_notify\0".as_ptr()) as *const u8), (1182 as i32), (*(rndis_ipa_ctx)).outstanding_low);
                        }
                    }
                }
            }
            netif_wake_queue((*(rndis_ipa_ctx)).net);
            {
                (0 as i32);
                if !(ipa_rndis_logbuf).is_null() {
                    {
                        if !(ipa_rndis_logbuf).is_null() {
                            ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d send queue was awaken\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_tx_complete_notify\0".as_ptr()) as *const u8), (1184 as i32));
                        }
                    }
                }
            }
        }
        if ((atomic_read((((((&raw mut (*(rndis_ipa_ctx)).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
            ipa_pm_deferred_deactivate((*(rndis_ipa_ctx)).pm_hdl);
        }
    } // label: out
    dev_kfree_skb_any(skb);
}

// source line 1196
unsafe extern "C" fn rndis_ipa_tx_timeout(mut net: *mut net_device, mut txqueue: u32) {
    let mut rndis_ipa_ctx: *mut rndis_ipa_dev = ((netdev_priv(((net) as *const net_device))) as *mut rndis_ipa_dev);
    let mut outstanding: i32 = atomic_read((((((&raw mut (*(rndis_ipa_ctx)).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t));
    {
        { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: possible IPA stall was detected, %d outstanding\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_tx_timeout\0".as_ptr()) as *const u8), (1207 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8), outstanding) };
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d possible IPA stall was detected, %d outstanding\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_tx_timeout\0".as_ptr()) as *const u8), (1207 as i32), outstanding);
                }
            }
        }
    }
    { let __lp = ((&raw mut ((*(net)).stats).tx_errors)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
}

// source line 1247
unsafe extern "C" fn rndis_ipa_packet_receive_notify(mut private: *mut core::ffi::c_void, mut evt: u32, mut data: u64) {
    let mut skb: *mut sk_buff = ((data) as *mut sk_buff);
    let mut rndis_ipa_ctx: *mut rndis_ipa_dev = ((private) as *mut rndis_ipa_dev);
    let mut packet_len: u32 = (*(skb)).len;
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d packet Rx, len=%d\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_packet_receive_notify\0".as_ptr()) as *const u8), (1258 as i32), (*(skb)).len);
                }
            }
        }
    }
    if core::hint::unlikely(((rndis_ipa_ctx) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut rndis_ipa_dev)))) {
        {
            (0 as i32);
            if !(ipa_rndis_logbuf).is_null() {
                {
                    if !(ipa_rndis_logbuf).is_null() {
                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d Private context is NULL. Drop SKB.\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_packet_receive_notify\0".as_ptr()) as *const u8), (1261 as i32));
                    }
                }
            }
        }
        dev_kfree_skb_any(skb);
        return;
    }
    if core::hint::unlikely((*(rndis_ipa_ctx)).rx_dump_enable) {
        rndis_ipa_dump_skb(skb);
    }
    if core::hint::unlikely((((*(rndis_ipa_ctx)).state) != ((((4 as i32)) as u32)))) {
        {
            (0 as i32);
            if !(ipa_rndis_logbuf).is_null() {
                {
                    if !(ipa_rndis_logbuf).is_null() {
                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d use connect()/up() before receive()\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_packet_receive_notify\0".as_ptr()) as *const u8), (1270 as i32));
                    }
                }
            }
        }
        {
            (0 as i32);
            if !(ipa_rndis_logbuf).is_null() {
                {
                    if !(ipa_rndis_logbuf).is_null() {
                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d packet dropped (length=%d)\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_packet_receive_notify\0".as_ptr()) as *const u8), (1272 as i32), (*(skb)).len);
                    }
                }
            }
        }
        { let __lp = ((&raw mut (*(rndis_ipa_ctx)).rx_dropped)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        dev_kfree_skb_any(skb);
        return;
    }
    if ((evt) != ((0 as u32))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"rndis_ipa_packet_receive_notify\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: a none IPA_RECEIVE event in driver RX\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_packet_receive_notify\0".as_ptr()) as *const u8), (1279 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
}
 };
            if !(ipa_rndis_logbuf).is_null() {
                {
                    if !(ipa_rndis_logbuf).is_null() {
                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d a none IPA_RECEIVE event in driver RX\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_packet_receive_notify\0".as_ptr()) as *const u8), (1279 as i32));
                    }
                }
            }
        }
        { let __lp = ((&raw mut (*(rndis_ipa_ctx)).rx_dropped)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        dev_kfree_skb_any(skb);
        return;
    }
    if (!((*(rndis_ipa_ctx)).deaggregation_enable)) {
        skb_pull(skb, (((44u64)) as u32));
    }
    (*(skb)).dev = (*(rndis_ipa_ctx)).net;
    (*(skb)).protocol = eth_type_trans(skb, (*(rndis_ipa_ctx)).net);
    if rx_filter(skb) {
        {
            (0 as i32);
            if !(ipa_rndis_logbuf).is_null() {
                {
                    if !(ipa_rndis_logbuf).is_null() {
                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d packet got filtered out on RX path\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_packet_receive_notify\0".as_ptr()) as *const u8), (1292 as i32));
                    }
                }
            }
        }
        { let __lp = ((&raw mut (*(rndis_ipa_ctx)).rx_dropped)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        dev_kfree_skb_any(skb);
        return;
    }
    trace_rndis_netif_ni((((*(skb)).protocol) as u64));
    (((*(rndis_ipa_ctx)).netif_rx_function).unwrap_unchecked())(skb);
    { let __lp = ((&raw mut ((*((*(rndis_ipa_ctx)).net)).stats).rx_packets)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    { let __lp = ((&raw mut ((*((*(rndis_ipa_ctx)).net)).stats).rx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((packet_len) as u64)); *__lp = __nv; __nv };
}

// source line 1315
unsafe extern "C" fn rndis_ipa_stop(mut net: *mut net_device) -> i32 {
    let mut rndis_ipa_ctx: *mut rndis_ipa_dev = ((netdev_priv(((net) as *const net_device))) as *mut rndis_ipa_dev);
    let mut next_state: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d begin\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_stop\0".as_ptr()) as *const u8), (1321 as i32));
                }
            }
        }
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(rndis_ipa_ctx)).state_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    next_state = ((rndis_ipa_next_state((*(rndis_ipa_ctx)).state, (((3 as i32)) as u32))) as i32);
    if ((next_state) == ((5 as i32))) {
        spin_unlock_irqrestore((((&raw mut (*(rndis_ipa_ctx)).state_lock)) as *mut spinlock), flags);
        {
            (0 as i32);
            if !(ipa_rndis_logbuf).is_null() {
                {
                    if !(ipa_rndis_logbuf).is_null() {
                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d can't do network interface down without up\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_stop\0".as_ptr()) as *const u8), (1328 as i32));
                    }
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    (*(rndis_ipa_ctx)).state = ((next_state) as u32);
    spin_unlock_irqrestore((((&raw mut (*(rndis_ipa_ctx)).state_lock)) as *mut spinlock), flags);
    netif_stop_queue(net);
    { {
}
_printk(((b"\x016RNDIS_IPA NetDev queue is stopped\n\0".as_ptr()) as *const u8)) };
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d Driver state: %s\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_stop\0".as_ptr()) as *const u8), (1339 as i32), rndis_ipa_state_string((*(rndis_ipa_ctx)).state));
                }
            }
        }
    }
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d end\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_stop\0".as_ptr()) as *const u8), (1341 as i32));
                }
            }
        }
    }
    return (0 as i32);
}

// source line 1361
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rndis_ipa_pipe_disconnect_notify(mut private: *mut core::ffi::c_void) -> i32 {
    let mut rndis_ipa_ctx: *mut rndis_ipa_dev = ((private) as *mut rndis_ipa_dev);
    let mut next_state: i32 = 0 as i32;
    let mut outstanding_dropped_pkts: i32 = 0 as i32;
    let mut retval: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut rndis_msg: *mut ipa_ecm_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ecm_msg);
    let mut msg_meta: ipa_msg_meta = core::mem::zeroed::<ipa_msg_meta>();
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d begin\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_disconnect_notify\0".as_ptr()) as *const u8), (1372 as i32));
                }
            }
        }
    }
    ret = (0 as i32);
    {
        if (!(!(rndis_ipa_ctx).is_null())) {
            {
                { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: null pointer #ptr\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_disconnect_notify\0".as_ptr()) as *const u8), (1375 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
                if !(ipa_rndis_logbuf).is_null() {
                    {
                        if !(ipa_rndis_logbuf).is_null() {
                            ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d null pointer #ptr\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_disconnect_notify\0".as_ptr()) as *const u8), (1375 as i32));
                        }
                    }
                }
            }
            ret = ((22 as i32)).wrapping_neg();
        }
    }
    if (ret) != 0 {
        return ret;
    }
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d private=0x%pK\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_disconnect_notify\0".as_ptr()) as *const u8), (1378 as i32), private);
                }
            }
        }
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(rndis_ipa_ctx)).state_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    next_state = ((rndis_ipa_next_state((*(rndis_ipa_ctx)).state, (((4 as i32)) as u32))) as i32);
    if ((next_state) == ((5 as i32))) {
        spin_unlock_irqrestore((((&raw mut (*(rndis_ipa_ctx)).state_lock)) as *mut spinlock), flags);
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"rndis_ipa_pipe_disconnect_notify\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: can't disconnect before connect\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_disconnect_notify\0".as_ptr()) as *const u8), (1387 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
}
 };
            if !(ipa_rndis_logbuf).is_null() {
                {
                    if !(ipa_rndis_logbuf).is_null() {
                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d can't disconnect before connect\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_disconnect_notify\0".as_ptr()) as *const u8), (1387 as i32));
                    }
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    spin_unlock_irqrestore((((&raw mut (*(rndis_ipa_ctx)).state_lock)) as *mut spinlock), flags);
    if (*(rndis_ipa_ctx)).during_xmit_error {
        {
            (0 as i32);
            if !(ipa_rndis_logbuf).is_null() {
                {
                    if !(ipa_rndis_logbuf).is_null() {
                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d canceling xmit-error delayed work\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_disconnect_notify\0".as_ptr()) as *const u8), (1393 as i32));
                    }
                }
            }
        }
        cancel_delayed_work_sync((((&raw mut (*(rndis_ipa_ctx)).xmit_error_delayed_work)) as *mut delayed_work));
        (*(rndis_ipa_ctx)).during_xmit_error = ((0 as i32)) != 0;
    }
    netif_carrier_off((*(rndis_ipa_ctx)).net);
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d carrier_off notification was sent\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_disconnect_notify\0".as_ptr()) as *const u8), (1400 as i32));
                }
            }
        }
    }
    rndis_msg = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((36u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((36u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_ecm_msg);
    if (!(!(rndis_msg).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (msg_meta))) as *mut ipa_msg_meta)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    (msg_meta).msg_type = (((20 as i32)) as u8);
    (msg_meta).msg_len = (((36u64)) as u16);
    sized_strscpy((((&raw mut (*(rndis_msg)).name)) as *mut u8), (((((&raw mut (*((*(rndis_ipa_ctx)).net)).name)) as *mut u8)) as *const u8), (((32 as i32)) as u64));
    (*(rndis_msg)).ifindex = (*((*(rndis_ipa_ctx)).net)).ifindex;
    retval = ipa_send_msg((((&raw mut (msg_meta))) as *mut ipa_msg_meta), ((rndis_msg) as *mut core::ffi::c_void), Some(rndis_ipa_msg_free_cb));
    if (retval) != 0 {
        {
            { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: fail to send ECM_DISCONNECT for rndis\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_disconnect_notify\0".as_ptr()) as *const u8), (1415 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
            if !(ipa_rndis_logbuf).is_null() {
                {
                    if !(ipa_rndis_logbuf).is_null() {
                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d fail to send ECM_DISCONNECT for rndis\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_disconnect_notify\0".as_ptr()) as *const u8), (1415 as i32));
                    }
                }
            }
        }
        kfree(((rndis_msg) as *const core::ffi::c_void));
        return ((1 as i32)).wrapping_neg();
    }
    netif_stop_queue((*(rndis_ipa_ctx)).net);
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d queue stopped\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_disconnect_notify\0".as_ptr()) as *const u8), (1421 as i32));
                }
            }
        }
    }
    outstanding_dropped_pkts = atomic_read((((((&raw mut (*(rndis_ipa_ctx)).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t));
    { let __lp = ((&raw mut ((*((*(rndis_ipa_ctx)).net)).stats).tx_dropped)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((outstanding_dropped_pkts) as u64)); *__lp = __nv; __nv };
    atomic_set((((&raw mut (*(rndis_ipa_ctx)).outstanding_pkts)) as *mut atomic_t), (0 as i32));
    retval = rndis_ipa_deregister_pm_client(rndis_ipa_ctx);
    if (retval) != 0 {
        {
            { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: Fail to deregister PM\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_disconnect_notify\0".as_ptr()) as *const u8), (1431 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
            if !(ipa_rndis_logbuf).is_null() {
                {
                    if !(ipa_rndis_logbuf).is_null() {
                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d Fail to deregister PM\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_disconnect_notify\0".as_ptr()) as *const u8), (1431 as i32));
                    }
                }
            }
        }
        return retval;
    }
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d PM was successfully deregistered\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_disconnect_notify\0".as_ptr()) as *const u8), (1434 as i32));
                }
            }
        }
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(rndis_ipa_ctx)).state_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    next_state = ((rndis_ipa_next_state((*(rndis_ipa_ctx)).state, (((4 as i32)) as u32))) as i32);
    if ((next_state) == ((5 as i32))) {
        spin_unlock_irqrestore((((&raw mut (*(rndis_ipa_ctx)).state_lock)) as *mut spinlock), flags);
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"rndis_ipa_pipe_disconnect_notify\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: can't disconnect before connect\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_disconnect_notify\0".as_ptr()) as *const u8), (1441 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
}
 };
            if !(ipa_rndis_logbuf).is_null() {
                {
                    if !(ipa_rndis_logbuf).is_null() {
                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d can't disconnect before connect\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_disconnect_notify\0".as_ptr()) as *const u8), (1441 as i32));
                    }
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    (*(rndis_ipa_ctx)).state = ((next_state) as u32);
    spin_unlock_irqrestore((((&raw mut (*(rndis_ipa_ctx)).state_lock)) as *mut spinlock), flags);
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d Driver state: %s\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_disconnect_notify\0".as_ptr()) as *const u8), (1447 as i32), rndis_ipa_state_string((*(rndis_ipa_ctx)).state));
                }
            }
        }
    }
    { {
}
_printk(((b"\x016RNDIS_IPA NetDev pipes disconnected (%d outstanding clr)\n\0".as_ptr()) as *const u8), outstanding_dropped_pkts) };
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d end\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pipe_disconnect_notify\0".as_ptr()) as *const u8), (1452 as i32));
                }
            }
        }
    }
    return (0 as i32);
}

// source line 1480
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rndis_ipa_cleanup(mut private: *mut core::ffi::c_void) {
    let mut rndis_ipa_ctx: *mut rndis_ipa_dev = ((private) as *mut rndis_ipa_dev);
    let mut next_state: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d begin\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_cleanup\0".as_ptr()) as *const u8), (1487 as i32));
                }
            }
        }
    }
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d private=0x%pK\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_cleanup\0".as_ptr()) as *const u8), (1489 as i32), private);
                }
            }
        }
    }
    ret = (0 as i32);
    {
        if (!(!(rndis_ipa_ctx).is_null())) {
            {
                { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: null pointer #ptr\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_cleanup\0".as_ptr()) as *const u8), (1492 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
                if !(ipa_rndis_logbuf).is_null() {
                    {
                        if !(ipa_rndis_logbuf).is_null() {
                            ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d null pointer #ptr\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_cleanup\0".as_ptr()) as *const u8), (1492 as i32));
                        }
                    }
                }
            }
            ret = ((22 as i32)).wrapping_neg();
        }
    }
    if (ret) != 0 {
        return;
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(rndis_ipa_ctx)).state_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    next_state = ((rndis_ipa_next_state((*(rndis_ipa_ctx)).state, (((5 as i32)) as u32))) as i32);
    if ((next_state) == ((5 as i32))) {
        spin_unlock_irqrestore((((&raw mut (*(rndis_ipa_ctx)).state_lock)) as *mut spinlock), flags);
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"rndis_ipa_cleanup\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: use disconnect()before clean()\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_cleanup\0".as_ptr()) as *const u8), (1502 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
}
 };
            if !(ipa_rndis_logbuf).is_null() {
                {
                    if !(ipa_rndis_logbuf).is_null() {
                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d use disconnect()before clean()\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_cleanup\0".as_ptr()) as *const u8), (1502 as i32));
                    }
                }
            }
        }
        return;
    }
    spin_unlock_irqrestore((((&raw mut (*(rndis_ipa_ctx)).state_lock)) as *mut spinlock), flags);
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d Driver state: %s\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_cleanup\0".as_ptr()) as *const u8), (1507 as i32), rndis_ipa_state_string((*(rndis_ipa_ctx)).state));
                }
            }
        }
    }
    ret = rndis_ipa_deregister_properties((((&raw mut (*((*(rndis_ipa_ctx)).net)).name)) as *mut u8));
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: Fail to deregister Tx/Rx properties\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_cleanup\0".as_ptr()) as *const u8), (1511 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
            if !(ipa_rndis_logbuf).is_null() {
                {
                    if !(ipa_rndis_logbuf).is_null() {
                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d Fail to deregister Tx/Rx properties\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_cleanup\0".as_ptr()) as *const u8), (1511 as i32));
                    }
                }
            }
        }
        return;
    }
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d deregister Tx/Rx properties was successful\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_cleanup\0".as_ptr()) as *const u8), (1514 as i32));
                }
            }
        }
    }
    if (*(rndis_ipa_ctx)).is_ulso_mode {
        ret = ipa_hdrs_hpc_destroy((*(rndis_ipa_ctx)).rndis_hdr_hdl);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: ipa_hdrs_hpc_destroy failed\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_cleanup\0".as_ptr()) as *const u8), (1519 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
            if !(ipa_rndis_logbuf).is_null() {
                {
                    if !(ipa_rndis_logbuf).is_null() {
                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d ipa_hdrs_hpc_destroy failed\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_cleanup\0".as_ptr()) as *const u8), (1519 as i32));
                    }
                }
            }
        } else {
            (0 as i32);
            if !(ipa_rndis_logbuf).is_null() {
                {
                    if !(ipa_rndis_logbuf).is_null() {
                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d ipa_hdrs_hpc_destroy success\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_cleanup\0".as_ptr()) as *const u8), (1521 as i32));
                    }
                }
            }
        }
    }
    ret = rndis_ipa_hdrs_destroy(rndis_ipa_ctx);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: Failed removing RNDIS headers from IPA core. Continue anyway\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_cleanup\0".as_ptr()) as *const u8), (1527 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d Failed removing RNDIS headers from IPA core. Continue anyway\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_cleanup\0".as_ptr()) as *const u8), (1527 as i32));
                }
            }
        }
    } else {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d RNDIS headers were removed from IPA core\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_cleanup\0".as_ptr()) as *const u8), (1529 as i32));
                }
            }
        }
    }
    rndis_ipa_debugfs_destroy(rndis_ipa_ctx);
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d debugfs remove was done\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_cleanup\0".as_ptr()) as *const u8), (1532 as i32));
                }
            }
        }
    }
    unregister_netdev((*(rndis_ipa_ctx)).net);
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d netdev unregistered\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_cleanup\0".as_ptr()) as *const u8), (1535 as i32));
                }
            }
        }
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(rndis_ipa_ctx)).state_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    next_state = ((rndis_ipa_next_state((*(rndis_ipa_ctx)).state, (((5 as i32)) as u32))) as i32);
    if ((next_state) == ((5 as i32))) {
        spin_unlock_irqrestore((((&raw mut (*(rndis_ipa_ctx)).state_lock)) as *mut spinlock), flags);
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"rndis_ipa_cleanup\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: use disconnect()before clean()\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_cleanup\0".as_ptr()) as *const u8), (1542 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
}
 };
            if !(ipa_rndis_logbuf).is_null() {
                {
                    if !(ipa_rndis_logbuf).is_null() {
                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d use disconnect()before clean()\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_cleanup\0".as_ptr()) as *const u8), (1542 as i32));
                    }
                }
            }
        }
        return;
    }
    (*(rndis_ipa_ctx)).state = ((next_state) as u32);
    spin_unlock_irqrestore((((&raw mut (*(rndis_ipa_ctx)).state_lock)) as *mut spinlock), flags);
    free_netdev((*(rndis_ipa_ctx)).net);
    { {
}
_printk(((b"\x016RNDIS_IPA NetDev was cleaned\n\0".as_ptr()) as *const u8)) };
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d end\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_cleanup\0".as_ptr()) as *const u8), (1550 as i32));
                }
            }
        }
    }
}

// source line 1554
unsafe extern "C" fn rndis_ipa_enable_data_path(mut rndis_ipa_ctx: *mut rndis_ipa_dev) {
    if ((*(rndis_ipa_ctx)).device_ready_notify).is_some() {
        (((*(rndis_ipa_ctx)).device_ready_notify).unwrap_unchecked())();
        {
            (0 as i32);
            if !(ipa_rndis_logbuf).is_null() {
                {
                    if !(ipa_rndis_logbuf).is_null() {
                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d USB device_ready_notify() was called\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_enable_data_path\0".as_ptr()) as *const u8), (1558 as i32));
                    }
                }
            }
        }
    } else {
        {
            (0 as i32);
            if !(ipa_rndis_logbuf).is_null() {
                {
                    if !(ipa_rndis_logbuf).is_null() {
                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d device_ready_notify() not supplied\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_enable_data_path\0".as_ptr()) as *const u8), (1560 as i32));
                    }
                }
            }
        }
    }
    qmap_hdr::__bf_set_segment_size((((&raw mut (qmap_template_hdr))) as *mut qmap_hdr), ((((__fswab16((((((((*((*(rndis_ipa_ctx)).net)).mtu) as u64)).wrapping_sub((8u64)))) as u16))) as i32)) as u16));
    netif_start_queue((*(rndis_ipa_ctx)).net);
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d netif_start_queue() was called\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_enable_data_path\0".as_ptr()) as *const u8), (1566 as i32));
                }
            }
        }
    }
}

// source line 1569
unsafe extern "C" fn rndis_ipa_xmit_error(mut skb: *mut sk_buff) {
    let mut retval: bool = false;
    let mut rndis_ipa_ctx: *mut rndis_ipa_dev = ((netdev_priv((((*(skb)).dev) as *const net_device))) as *mut rndis_ipa_dev);
    let mut delay_jiffies: u64 = 0 as u64;
    let mut rand_dealy_msec: u8 = 0 as u8;
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d begin\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_xmit_error\0".as_ptr()) as *const u8), (1576 as i32));
                }
            }
        }
    }
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d starting Tx-queue backoff\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_xmit_error\0".as_ptr()) as *const u8), (1578 as i32));
                }
            }
        }
    }
    netif_stop_queue((*(rndis_ipa_ctx)).net);
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d netif_stop_queue was called\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_xmit_error\0".as_ptr()) as *const u8), (1581 as i32));
                }
            }
        }
    }
    skb_pull(skb, (((44u64)) as u32));
    { let __lp = ((&raw mut ((*((*(rndis_ipa_ctx)).net)).stats).tx_errors)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    get_random_bytes((((((&raw mut (rand_dealy_msec))) as *mut u8)) as *mut core::ffi::c_void), (1u64));
    delay_jiffies = msecs_to_jiffies((((*(rndis_ipa_ctx)).error_msec_sleep_time).wrapping_add(((rand_dealy_msec) as u32))));
    retval = schedule_delayed_work((((&raw mut (*(rndis_ipa_ctx)).xmit_error_delayed_work)) as *mut delayed_work), delay_jiffies);
    if (!(retval)) {
        {
            { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: fail to schedule delayed work\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_xmit_error\0".as_ptr()) as *const u8), (1593 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
            if !(ipa_rndis_logbuf).is_null() {
                {
                    if !(ipa_rndis_logbuf).is_null() {
                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d fail to schedule delayed work\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_xmit_error\0".as_ptr()) as *const u8), (1593 as i32));
                    }
                }
            }
        }
        netif_start_queue((*(rndis_ipa_ctx)).net);
    } else {
        {
            (0 as i32);
            if !(ipa_rndis_logbuf).is_null() {
                {
                    if !(ipa_rndis_logbuf).is_null() {
                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d work scheduled to start Tx-queue in %d msec\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_xmit_error\0".as_ptr()) as *const u8), (1599 as i32), (((*(rndis_ipa_ctx)).error_msec_sleep_time).wrapping_add(((rand_dealy_msec) as u32))));
                    }
                }
            }
        }
        (*(rndis_ipa_ctx)).during_xmit_error = ((1 as i32)) != 0;
    }
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d end\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_xmit_error\0".as_ptr()) as *const u8), (1603 as i32));
                }
            }
        }
    }
}

// source line 1606
unsafe extern "C" fn rndis_ipa_xmit_error_aftercare_wq(mut work: *mut work_struct) {
    let mut rndis_ipa_ctx: *mut rndis_ipa_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rndis_ipa_dev);
    let mut delayed_work: *mut delayed_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut delayed_work);
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d begin\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_xmit_error_aftercare_wq\0".as_ptr()) as *const u8), (1611 as i32));
                }
            }
        }
    }
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d Starting queue after xmit error\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_xmit_error_aftercare_wq\0".as_ptr()) as *const u8), (1613 as i32));
                }
            }
        }
    }
    delayed_work = to_delayed_work(work);
    rndis_ipa_ctx = { {
}
(((((((delayed_work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((96 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rndis_ipa_dev) };
    if core::hint::unlikely((((*(rndis_ipa_ctx)).state) != ((((4 as i32)) as u32)))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"rndis_ipa_xmit_error_aftercare_wq\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: error aftercare handling in bad state (%d)\0".as_ptr()) as *const u8), ((b"rndis_ipa_xmit_error_aftercare_wq\0".as_ptr()) as *const u8), (1623 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8), (*(rndis_ipa_ctx)).state) };
}
 };
            if !(ipa_rndis_logbuf).is_null() {
                {
                    if !(ipa_rndis_logbuf).is_null() {
                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d error aftercare handling in bad state (%d)\0".as_ptr()) as *const u8), ((b"rndis_ipa_xmit_error_aftercare_wq\0".as_ptr()) as *const u8), (1623 as i32), (*(rndis_ipa_ctx)).state);
                    }
                }
            }
        }
        return;
    }
    (*(rndis_ipa_ctx)).during_xmit_error = ((0 as i32)) != 0;
    netif_start_queue((*(rndis_ipa_ctx)).net);
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d netif_start_queue() was called\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_xmit_error_aftercare_wq\0".as_ptr()) as *const u8), (1630 as i32));
                }
            }
        }
    }
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d end\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_xmit_error_aftercare_wq\0".as_ptr()) as *const u8), (1632 as i32));
                }
            }
        }
    }
}

// source line 1656
unsafe extern "C" fn rndis_ipa_prepare_header_insertion(mut eth_type: i32, mut hdr_name: *const u8, mut add_hdr: *mut ipa_hdr_add, mut dst_mac: *const core::ffi::c_void, mut src_mac: *const core::ffi::c_void, mut is_vlan_mode: bool) {
    let mut eth_hdr: *mut ethhdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ethhdr);
    let mut eth_vlan_hdr: *mut vlan_ethhdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vlan_ethhdr);
    (*(add_hdr)).hdr_len = (((44u64)) as u8);
    (*(add_hdr)).is_partial = (0 as u8);
    sized_strscpy((((&raw mut (*(add_hdr)).name)) as *mut u8), hdr_name, (((32 as i32)) as u64));
    memcpy((((((&raw mut (*(add_hdr)).hdr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (rndis_template_hdr))) as *mut rndis_pkt_hdr)) as *const core::ffi::c_void), (44u64));
    (*(add_hdr)).is_eth2_ofst_valid = (((1 as i32)) as u8);
    (*(add_hdr)).eth2_ofst = (((44u64)) as u16);
    if is_vlan_mode {
        eth_vlan_hdr = ((((((&raw mut (*(add_hdr)).hdr)) as *mut u8)).wrapping_offset(((44u64)) as isize)) as *mut vlan_ethhdr);
        memcpy((((((&raw mut (*(eth_vlan_hdr)).h_dest)) as *mut u8)) as *mut core::ffi::c_void), dst_mac, (((6 as i32)) as u64));
        memcpy((((((&raw mut (*(eth_vlan_hdr)).h_source)) as *mut u8)) as *mut core::ffi::c_void), src_mac, (((6 as i32)) as u64));
        (*(eth_vlan_hdr)).h_vlan_encapsulated_proto = ((((__fswab16(((eth_type) as u16))) as i32)) as u16);
        (*(eth_vlan_hdr)).h_vlan_proto = (((((((129 as i32)) as u16)) as i32)) as u16);
        { let __lp = ((&raw mut (*(add_hdr)).hdr_len)) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((18 as i32)) as u8)); *__lp = __nv; __nv };
        (*(add_hdr)).r#type = (((3 as i32)) as u32);
    } else {
        eth_hdr = ((((((&raw mut (*(add_hdr)).hdr)) as *mut u8)).wrapping_offset(((44u64)) as isize)) as *mut ethhdr);
        memcpy((((((&raw mut (*(eth_hdr)).h_dest)) as *mut u8)) as *mut core::ffi::c_void), dst_mac, (((6 as i32)) as u64));
        memcpy((((((&raw mut (*(eth_hdr)).h_source)) as *mut u8)) as *mut core::ffi::c_void), src_mac, (((6 as i32)) as u64));
        core::ptr::write_unaligned(((&raw mut (*(eth_hdr)).h_proto)) as *mut u16, ((((__fswab16(((eth_type) as u16))) as i32)) as u16));
        { let __lp = ((&raw mut (*(add_hdr)).hdr_len)) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((14 as i32)) as u8)); *__lp = __nv; __nv };
        (*(add_hdr)).r#type = (((1 as i32)) as u32);
    }
}

// source line 1701
unsafe extern "C" fn rndis_ipa_hdrs_hpc_cfg(mut rndis_ipa_ctx: *mut rndis_ipa_dev) -> i32 {
    let mut hdrs: *mut ipa_ioc_add_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_add_hdr);
    let mut rndis_hdr: *mut ipa_hdr_add = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_hdr_add);
    let mut lookup: ipa_pkt_init_ex_hdr_ofst_set = core::mem::zeroed::<ipa_pkt_init_ex_hdr_ofst_set>();
    let mut result: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail_mem: {
        '__lbl_fail_add_hdr: {
            result = (0 as i32);
            {
                (0 as i32);
                if !(ipa_rndis_logbuf).is_null() {
                    {
                        if !(ipa_rndis_logbuf).is_null() {
                            ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d begin\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_hdrs_hpc_cfg\0".as_ptr()) as *const u8), (1708 as i32));
                        }
                    }
                }
            }
            hdrs = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((312 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((312 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_ioc_add_hdr);
            if (!(!(hdrs).is_null())) {
                result = ((12 as i32)).wrapping_neg();
                break '__lbl_fail_mem;
            }
            rndis_hdr = (((((((&raw mut (*(hdrs)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((0 as i32)) as isize))) as *mut ipa_hdr_add);
            sized_strscpy((((&raw mut (*(rndis_hdr)).name)) as *mut u8), ((b"rndis\0".as_ptr()) as *const u8), (32 as u64));
            memcpy((((((&raw mut (*(rndis_hdr)).hdr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (rndis_template_hdr))) as *mut rndis_pkt_hdr)) as *const core::ffi::c_void), (44u64));
            (*(rndis_hdr)).hdr_len = (((44u64)) as u8);
            (*(rndis_hdr)).hdr_hdl = ((((1 as i32)).wrapping_neg()) as u32);
            (*(rndis_hdr)).is_partial = (0 as u8);
            (*(rndis_hdr)).status = ((1 as i32)).wrapping_neg();
            (*(hdrs)).num_hdrs = (((1 as i32)) as u8);
            (*(hdrs)).commit = (((1 as i32)) as u8);
            result = ipa3_add_hdr_hpc(hdrs);
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: Fail on Header-Insertion(%d)\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_hdrs_hpc_cfg\0".as_ptr()) as *const u8), (1727 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8), result) };
                    if !(ipa_rndis_logbuf).is_null() {
                        {
                            if !(ipa_rndis_logbuf).is_null() {
                                ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d Fail on Header-Insertion(%d)\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_hdrs_hpc_cfg\0".as_ptr()) as *const u8), (1727 as i32), result);
                            }
                        }
                    }
                }
                break '__lbl_fail_add_hdr;
            }
            if ((*(rndis_hdr)).status) != 0 {
                {
                    { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: Fail on Header-Insertion rndis(%d)\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_hdrs_hpc_cfg\0".as_ptr()) as *const u8), (1732 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8), (*(rndis_hdr)).status) };
                    if !(ipa_rndis_logbuf).is_null() {
                        {
                            if !(ipa_rndis_logbuf).is_null() {
                                ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d Fail on Header-Insertion rndis(%d)\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_hdrs_hpc_cfg\0".as_ptr()) as *const u8), (1732 as i32), (*(rndis_hdr)).status);
                            }
                        }
                    }
                }
                result = (*(rndis_hdr)).status;
                break '__lbl_fail_add_hdr;
            }
            (*(rndis_ipa_ctx)).rndis_hdr_hdl = (*(rndis_hdr)).hdr_hdl;
            (lookup).ep = (((19 as i32)) as u32);
            sized_strscpy((((&raw mut (lookup).name)) as *mut u8), ((b"rndis\0".as_ptr()) as *const u8), (32 as u64));
            if (ipa_set_pkt_init_ex_hdr_ofst((((&raw mut (lookup))) as *mut ipa_pkt_init_ex_hdr_ofst_set), ((1 as i32)) != 0)) != 0 {
                break '__lbl_fail_add_hdr;
            }
            {
                (0 as i32);
                if !(ipa_rndis_logbuf).is_null() {
                    {
                        if !(ipa_rndis_logbuf).is_null() {
                            ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d end\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_hdrs_hpc_cfg\0".as_ptr()) as *const u8), (1743 as i32));
                        }
                    }
                }
            }
        } // label: fail_add_hdr
        kfree(((hdrs) as *const core::ffi::c_void));
    } // label: fail_mem
    return result;
    0 as i32
}

// source line 1766
unsafe extern "C" fn rndis_ipa_hdrs_cfg(mut rndis_ipa_ctx: *mut rndis_ipa_dev, mut dst_mac: *const core::ffi::c_void, mut src_mac: *const core::ffi::c_void) -> i32 {
    let mut hdrs: *mut ipa_ioc_add_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_add_hdr);
    let mut ipv4_hdr: *mut ipa_hdr_add = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_hdr_add);
    let mut ipv6_hdr: *mut ipa_hdr_add = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_hdr_add);
    let mut result: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail_mem: {
        '__lbl_fail_add_hdr: {
            result = (0 as i32);
            {
                (0 as i32);
                if !(ipa_rndis_logbuf).is_null() {
                    {
                        if !(ipa_rndis_logbuf).is_null() {
                            ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d begin\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_hdrs_cfg\0".as_ptr()) as *const u8), (1775 as i32));
                        }
                    }
                }
            }
            hdrs = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((620 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((620 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_ioc_add_hdr);
            if (!(!(hdrs).is_null())) {
                result = ((12 as i32)).wrapping_neg();
                break '__lbl_fail_mem;
            }
            ipv4_hdr = (((((((&raw mut (*(hdrs)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((0 as i32)) as isize))) as *mut ipa_hdr_add);
            ipv6_hdr = (((((((&raw mut (*(hdrs)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((1 as i32)) as isize))) as *mut ipa_hdr_add);
            rndis_ipa_prepare_header_insertion((2048 as i32), ((b"rndis_eth_ipv4\0".as_ptr()) as *const u8), ipv4_hdr, dst_mac, src_mac, (*(rndis_ipa_ctx)).is_vlan_mode);
            rndis_ipa_prepare_header_insertion((34525 as i32), ((b"rndis_eth_ipv6\0".as_ptr()) as *const u8), ipv6_hdr, dst_mac, src_mac, (*(rndis_ipa_ctx)).is_vlan_mode);
            (*(hdrs)).num_hdrs = (((2 as i32)) as u8);
            (*(hdrs)).commit = (((1 as i32)) as u8);
            result = ipa_add_hdr(hdrs);
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: Fail on Header-Insertion(%d)\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_hdrs_cfg\0".as_ptr()) as *const u8), (1795 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8), result) };
                    if !(ipa_rndis_logbuf).is_null() {
                        {
                            if !(ipa_rndis_logbuf).is_null() {
                                ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d Fail on Header-Insertion(%d)\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_hdrs_cfg\0".as_ptr()) as *const u8), (1795 as i32), result);
                            }
                        }
                    }
                }
                break '__lbl_fail_add_hdr;
            }
            if ((*(ipv4_hdr)).status) != 0 {
                {
                    { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: Fail on Header-Insertion ipv4(%d)\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_hdrs_cfg\0".as_ptr()) as *const u8), (1800 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8), (*(ipv4_hdr)).status) };
                    if !(ipa_rndis_logbuf).is_null() {
                        {
                            if !(ipa_rndis_logbuf).is_null() {
                                ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d Fail on Header-Insertion ipv4(%d)\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_hdrs_cfg\0".as_ptr()) as *const u8), (1800 as i32), (*(ipv4_hdr)).status);
                            }
                        }
                    }
                }
                result = (*(ipv4_hdr)).status;
                break '__lbl_fail_add_hdr;
            }
            if ((*(ipv6_hdr)).status) != 0 {
                {
                    { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: Fail on Header-Insertion ipv6(%d)\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_hdrs_cfg\0".as_ptr()) as *const u8), (1806 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8), (*(ipv6_hdr)).status) };
                    if !(ipa_rndis_logbuf).is_null() {
                        {
                            if !(ipa_rndis_logbuf).is_null() {
                                ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d Fail on Header-Insertion ipv6(%d)\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_hdrs_cfg\0".as_ptr()) as *const u8), (1806 as i32), (*(ipv6_hdr)).status);
                            }
                        }
                    }
                }
                result = (*(ipv6_hdr)).status;
                break '__lbl_fail_add_hdr;
            }
            (*(rndis_ipa_ctx)).eth_ipv4_hdr_hdl = (*(ipv4_hdr)).hdr_hdl;
            (*(rndis_ipa_ctx)).eth_ipv6_hdr_hdl = (*(ipv6_hdr)).hdr_hdl;
            {
                (0 as i32);
                if !(ipa_rndis_logbuf).is_null() {
                    {
                        if !(ipa_rndis_logbuf).is_null() {
                            ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d end\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_hdrs_cfg\0".as_ptr()) as *const u8), (1813 as i32));
                        }
                    }
                }
            }
        } // label: fail_add_hdr
        kfree(((hdrs) as *const core::ffi::c_void));
    } // label: fail_mem
    return result;
    0 as i32
}

// source line 1829
unsafe extern "C" fn rndis_ipa_hdrs_destroy(mut rndis_ipa_ctx: *mut rndis_ipa_dev) -> i32 {
    let mut del_hdr: *mut ipa_ioc_del_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_del_hdr);
    let mut ipv4: *mut ipa_hdr_del = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_hdr_del);
    let mut ipv6: *mut ipa_hdr_del = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_hdr_del);
    let mut result: i32 = 0 as i32;
    del_hdr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((20 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((20 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_ioc_del_hdr);
    if (!(!(del_hdr).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(del_hdr)).commit = (((1 as i32)) as u8);
    (*(del_hdr)).num_hdls = (((2 as i32)) as u8);
    ipv4 = (((((((&raw mut (*(del_hdr)).hdl)) as *mut ipa_hdr_del)).wrapping_offset(((0 as i32)) as isize))) as *mut ipa_hdr_del);
    (*(ipv4)).hdl = (*(rndis_ipa_ctx)).eth_ipv4_hdr_hdl;
    ipv6 = (((((((&raw mut (*(del_hdr)).hdl)) as *mut ipa_hdr_del)).wrapping_offset(((1 as i32)) as isize))) as *mut ipa_hdr_del);
    (*(ipv6)).hdl = (*(rndis_ipa_ctx)).eth_ipv6_hdr_hdl;
    result = ipa_del_hdr(del_hdr);
    if (((((result) != 0) || (((*(ipv4)).status) != 0))) || (((*(ipv6)).status) != 0)) {
        { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: ipa_del_hdr failed\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_hdrs_destroy\0".as_ptr()) as *const u8), (1850 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d ipa_del_hdr failed\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_hdrs_destroy\0".as_ptr()) as *const u8), (1850 as i32));
                }
            }
        }
    } else {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d hdrs deletion done\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_hdrs_destroy\0".as_ptr()) as *const u8), (1852 as i32));
                }
            }
        }
    }
    kfree(((del_hdr) as *const core::ffi::c_void));
    return result;
}

// source line 1858
unsafe extern "C" fn rndis_ipa_get_stats(mut net: *mut net_device) -> *mut net_device_stats {
    return (((&raw mut (*(net)).stats)) as *mut net_device_stats);
}

// source line 1886
unsafe extern "C" fn rndis_ipa_register_properties(mut netdev_name: *mut u8, mut is_vlan_mode: bool) -> i32 {
    let mut tx_properties: ipa_tx_intf = { let mut __init: ipa_tx_intf = core::mem::zeroed();
__init.num_props = (0 as u32);
__init };
    let mut properties: [ipa_ioc_tx_intf_prop; 2] = { let mut __init: [ipa_ioc_tx_intf_prop; 2] = core::mem::zeroed();
__init[0].ip = (0 as u32);
__init[1].ip = (0 as u32);
__init };
    let mut ipv4_property: *mut ipa_ioc_tx_intf_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_tx_intf_prop);
    let mut ipv6_property: *mut ipa_ioc_tx_intf_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_tx_intf_prop);
    let mut rx_ioc_properties: [ipa_ioc_rx_intf_prop; 2] = { let mut __init: [ipa_ioc_rx_intf_prop; 2] = core::mem::zeroed();
__init[0].ip = (0 as u32);
__init[1].ip = (0 as u32);
__init };
    let mut rx_properties: ipa_rx_intf = { let mut __init: ipa_rx_intf = core::mem::zeroed();
__init.num_props = (0 as u32);
__init };
    let mut rx_ipv4_property: *mut ipa_ioc_rx_intf_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_rx_intf_prop);
    let mut rx_ipv6_property: *mut ipa_ioc_rx_intf_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_rx_intf_prop);
    let mut hdr_l2_type: u32 = (((1 as i32)) as u32);
    let mut result: i32 = (0 as i32);
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d begin\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_register_properties\0".as_ptr()) as *const u8), (1899 as i32));
                }
            }
        }
    }
    if is_vlan_mode {
        hdr_l2_type = (((3 as i32)) as u32);
    }
    (tx_properties).prop = (((&raw mut (properties))) as *mut ipa_ioc_tx_intf_prop);
    ipv4_property = (((((tx_properties).prop).wrapping_offset(((0 as i32)) as isize))) as *mut ipa_ioc_tx_intf_prop);
    (*(ipv4_property)).ip = (0 as u32);
    (*(ipv4_property)).dst_pipe = (((19 as i32)) as u32);
    sized_strscpy((((&raw mut (*(ipv4_property)).hdr_name)) as *mut u8), ((b"rndis_eth_ipv4\0".as_ptr()) as *const u8), (((32 as i32)) as u64));
    (*(ipv4_property)).hdr_l2_type = hdr_l2_type;
    ipv6_property = (((((tx_properties).prop).wrapping_offset(((1 as i32)) as isize))) as *mut ipa_ioc_tx_intf_prop);
    (*(ipv6_property)).ip = (((1 as i32)) as u32);
    (*(ipv6_property)).dst_pipe = (((19 as i32)) as u32);
    sized_strscpy((((&raw mut (*(ipv6_property)).hdr_name)) as *mut u8), ((b"rndis_eth_ipv6\0".as_ptr()) as *const u8), (((32 as i32)) as u64));
    (*(ipv6_property)).hdr_l2_type = hdr_l2_type;
    (tx_properties).num_props = (((2 as i32)) as u32);
    (rx_properties).prop = (((&raw mut (rx_ioc_properties))) as *mut ipa_ioc_rx_intf_prop);
    rx_ipv4_property = (((((rx_properties).prop).wrapping_offset(((0 as i32)) as isize))) as *mut ipa_ioc_rx_intf_prop);
    (*(rx_ipv4_property)).ip = (0 as u32);
    ((*(rx_ipv4_property)).attrib).attrib_mask = (0 as u32);
    (*(rx_ipv4_property)).src_pipe = (((18 as i32)) as u32);
    (*(rx_ipv4_property)).hdr_l2_type = hdr_l2_type;
    rx_ipv6_property = (((((rx_properties).prop).wrapping_offset(((1 as i32)) as isize))) as *mut ipa_ioc_rx_intf_prop);
    (*(rx_ipv6_property)).ip = (((1 as i32)) as u32);
    ((*(rx_ipv6_property)).attrib).attrib_mask = (0 as u32);
    (*(rx_ipv6_property)).src_pipe = (((18 as i32)) as u32);
    (*(rx_ipv6_property)).hdr_l2_type = hdr_l2_type;
    (rx_properties).num_props = (((2 as i32)) as u32);
    result = ipa_register_intf(((b"rndis0\0".as_ptr()) as *const u8), (((((&raw mut (tx_properties))) as *mut ipa_tx_intf)) as *const ipa_tx_intf), (((((&raw mut (rx_properties))) as *mut ipa_rx_intf)) as *const ipa_rx_intf));
    if (result) != 0 {
        { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: fail on Tx/Rx properties registration\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_register_properties\0".as_ptr()) as *const u8), (1936 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d fail on Tx/Rx properties registration\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_register_properties\0".as_ptr()) as *const u8), (1936 as i32));
                }
            }
        }
    } else {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d Tx/Rx properties registration done\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_register_properties\0".as_ptr()) as *const u8), (1938 as i32));
                }
            }
        }
    }
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d end\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_register_properties\0".as_ptr()) as *const u8), (1940 as i32));
                }
            }
        }
    }
    return result;
}

// source line 1951
unsafe extern "C" fn rndis_ipa_deregister_properties(mut netdev_name: *mut u8) -> i32 {
    let mut result: i32 = 0 as i32;
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d begin\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_deregister_properties\0".as_ptr()) as *const u8), (1955 as i32));
                }
            }
        }
    }
    result = ipa_deregister_intf(((netdev_name) as *const u8));
    if (result) != 0 {
        {
            (0 as i32);
            if !(ipa_rndis_logbuf).is_null() {
                {
                    if !(ipa_rndis_logbuf).is_null() {
                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d Fail on Tx prop deregister\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_deregister_properties\0".as_ptr()) as *const u8), (1959 as i32));
                    }
                }
            }
        }
        return result;
    }
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d end\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_deregister_properties\0".as_ptr()) as *const u8), (1962 as i32));
                }
            }
        }
    }
    return (0 as i32);
}

// source line 1967
unsafe extern "C" fn rndis_ipa_pm_cb(mut p: *mut core::ffi::c_void, mut event: u32) {
    let mut rndis_ipa_ctx: *mut rndis_ipa_dev = ((p) as *mut rndis_ipa_dev);
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d begin\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pm_cb\0".as_ptr()) as *const u8), (1971 as i32));
                }
            }
        }
    }
    if ((event) != ((0 as u32))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"rndis_ipa_pm_cb\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: unexpected event %d\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pm_cb\0".as_ptr()) as *const u8), (1974 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8), event) };
}
 };
            if !(ipa_rndis_logbuf).is_null() {
                {
                    if !(ipa_rndis_logbuf).is_null() {
                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d unexpected event %d\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pm_cb\0".as_ptr()) as *const u8), (1974 as i32), event);
                    }
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_rndis_ipa_225();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return;
    }
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d Resource Granted\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pm_cb\0".as_ptr()) as *const u8), (1978 as i32));
                }
            }
        }
    }
    if netif_queue_stopped((((*(rndis_ipa_ctx)).net) as *const net_device)) {
        {
            (0 as i32);
            if !(ipa_rndis_logbuf).is_null() {
                {
                    if !(ipa_rndis_logbuf).is_null() {
                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d starting queue\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pm_cb\0".as_ptr()) as *const u8), (1981 as i32));
                    }
                }
            }
        }
        netif_start_queue((*(rndis_ipa_ctx)).net);
    } else {
        {
            (0 as i32);
            if !(ipa_rndis_logbuf).is_null() {
                {
                    if !(ipa_rndis_logbuf).is_null() {
                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d queue already awake\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pm_cb\0".as_ptr()) as *const u8), (1984 as i32));
                    }
                }
            }
        }
    }
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d end\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_pm_cb\0".as_ptr()) as *const u8), (1987 as i32));
                }
            }
        }
    }
}

// source line 1990
unsafe extern "C" fn rndis_ipa_register_pm_client(mut rndis_ipa_ctx: *mut rndis_ipa_dev) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut pm_reg: ipa_pm_register_params = core::mem::zeroed::<ipa_pm_register_params>();
    memset((((((&raw mut (pm_reg))) as *mut ipa_pm_register_params)) as *mut core::ffi::c_void), (0 as i32), (32u64));
    (pm_reg).name = (((((&raw mut (*((*(rndis_ipa_ctx)).net)).name)) as *mut u8)) as *const u8);
    (pm_reg).user_data = ((rndis_ipa_ctx) as *mut core::ffi::c_void);
    (pm_reg).callback = Some(rndis_ipa_pm_cb);
    (pm_reg).group = (((1 as i32)) as u32);
    result = ipa_pm_register((((&raw mut (pm_reg))) as *mut ipa_pm_register_params), (((&raw mut (*(rndis_ipa_ctx)).pm_hdl)) as *mut u32));
    if (result) != 0 {
        {
            { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: failed to create IPA PM client %d\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_register_pm_client\0".as_ptr()) as *const u8), (2003 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8), result) };
            if !(ipa_rndis_logbuf).is_null() {
                {
                    if !(ipa_rndis_logbuf).is_null() {
                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d failed to create IPA PM client %d\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_register_pm_client\0".as_ptr()) as *const u8), (2003 as i32), result);
                    }
                }
            }
        }
        return result;
    }
    return (0 as i32);
}

// source line 2009
unsafe extern "C" fn rndis_ipa_deregister_pm_client(mut rndis_ipa_ctx: *mut rndis_ipa_dev) -> i32 {
    ipa_pm_deactivate_sync((*(rndis_ipa_ctx)).pm_hdl);
    ipa_pm_deregister((*(rndis_ipa_ctx)).pm_hdl);
    (*(rndis_ipa_ctx)).pm_hdl = (((!((0 as i32)))) as u32);
    return (0 as i32);
}

// source line 2027
unsafe extern "C" fn rndis_encapsulate_skb(mut skb: *mut sk_buff, mut rndis_ipa_ctx: *mut rndis_ipa_dev) -> *mut sk_buff {
    let mut rndis_hdr: *mut rndis_pkt_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rndis_pkt_hdr);
    let mut payload_byte_len: i32 = (((*(skb)).len) as i32);
    if core::hint::unlikely(((((skb_headroom(((skb) as *const sk_buff))) as u64)) < ((44u64)))) {
        let mut new_skb: *mut sk_buff = skb_copy_expand(((skb) as *const sk_buff), (((44u64)) as i32), (0 as i32), (2080 as u32));
        if (!(!(new_skb).is_null())) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"rndis_encapsulate_skb\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: no memory for skb expand\n\0".as_ptr()) as *const u8), ((b"rndis_encapsulate_skb\0".as_ptr()) as *const u8), (2039 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
}
 };
                if !(ipa_rndis_logbuf).is_null() {
                    {
                        if !(ipa_rndis_logbuf).is_null() {
                            ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d no memory for skb expand\n\0".as_ptr()) as *const u8), ((b"rndis_encapsulate_skb\0".as_ptr()) as *const u8), (2039 as i32));
                        }
                    }
                }
            }
            return skb;
        }
        {
            (0 as i32);
            if !(ipa_rndis_logbuf).is_null() {
                {
                    if !(ipa_rndis_logbuf).is_null() {
                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d skb expanded. old %pK new %pK\n\0".as_ptr()) as *const u8), ((b"rndis_encapsulate_skb\0".as_ptr()) as *const u8), (2043 as i32), skb, new_skb);
                    }
                }
            }
        }
        dev_kfree_skb_any(skb);
        skb = new_skb;
    }
    if (*(rndis_ipa_ctx)).is_vlan_mode {
        if core::hint::unlikely((((((*(skb)).protocol) as i32)) != ((((((((((129 as i32)) as u16)) as i32)) as u16)) as i32)))) {
            (0 as i32);
            if !(ipa_rndis_logbuf).is_null() {
                {
                    if !(ipa_rndis_logbuf).is_null() {
                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d ether_type != ETH_P_8021Q && vlan, prot = 0x%X\n\0".as_ptr()) as *const u8), ((b"rndis_encapsulate_skb\0".as_ptr()) as *const u8), (2052 as i32), (((*(skb)).protocol) as i32));
                    }
                }
            }
        }
    }
    rndis_hdr = ((skb_push(skb, (((44u64)) as u32))) as *mut rndis_pkt_hdr);
    memcpy(((rndis_hdr) as *mut core::ffi::c_void), (((((&raw mut (rndis_template_hdr))) as *mut rndis_pkt_hdr)) as *const core::ffi::c_void), (44u64));
    { let __lp = ((&raw mut (*(rndis_hdr)).msg_len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((payload_byte_len) as u32)); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(rndis_hdr)).data_len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((payload_byte_len) as u32)); *__lp = __nv; __nv };
    return skb;
}

// source line 2071
unsafe extern "C" fn rx_filter(mut skb: *mut sk_buff) -> bool {
    let mut rndis_ipa_ctx: *mut rndis_ipa_dev = ((netdev_priv((((*(skb)).dev) as *const net_device))) as *mut rndis_ipa_dev);
    return (*(rndis_ipa_ctx)).rx_filter;
}

// source line 2087
unsafe extern "C" fn tx_filter(mut skb: *mut sk_buff) -> bool {
    let mut rndis_ipa_ctx: *mut rndis_ipa_dev = ((netdev_priv((((*(skb)).dev) as *const net_device))) as *mut rndis_ipa_dev);
    let mut is_icmp: bool = false;
    if core::hint::likely((!((*(rndis_ipa_ctx)).tx_filter))) {
        return ((0 as i32)) != 0;
    }
    is_icmp = (((((((*(skb)).protocol) as i32)) == ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32)))) && ((((((*(ip_hdr(((skb) as *const sk_buff)))).protocol) as i32)) == ((1 as i32)))));
    if (((!((*(rndis_ipa_ctx)).icmp_filter))) && ((((is_icmp) as i32)) != 0)) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 2130
unsafe extern "C" fn rndis_ipa_ep_registers_cfg(mut usb_to_ipa_hdl: u32, mut ipa_to_usb_hdl: u32, mut max_xfer_size_bytes_to_dev: u32, mut max_xfer_size_bytes_to_host: u32, mut mtu: u32, mut deaggr_enable: bool, mut is_vlan_mode: bool) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut usb_to_ipa_ep_cfg: *mut ipa_ep_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ep_cfg);
    let mut add: i32 = (0 as i32);
    if deaggr_enable {
        usb_to_ipa_ep_cfg = (((&raw mut (usb_to_ipa_ep_cfg_deaggr_en))) as *mut ipa_ep_cfg);
        {
            (0 as i32);
            if !(ipa_rndis_logbuf).is_null() {
                {
                    if !(ipa_rndis_logbuf).is_null() {
                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d deaggregation enabled\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_ep_registers_cfg\0".as_ptr()) as *const u8), (2145 as i32));
                    }
                }
            }
        }
    } else {
        usb_to_ipa_ep_cfg = (((&raw mut (usb_to_ipa_ep_cfg_deaggr_dis))) as *mut ipa_ep_cfg);
        {
            (0 as i32);
            if !(ipa_rndis_logbuf).is_null() {
                {
                    if !(ipa_rndis_logbuf).is_null() {
                        ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d deaggregation disabled\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_ep_registers_cfg\0".as_ptr()) as *const u8), (2148 as i32));
                    }
                }
            }
        }
        add = (((44u64)) as i32);
    }
    if is_vlan_mode {
        ((*(usb_to_ipa_ep_cfg)).hdr).hdr_len = (((((18 as i32)).wrapping_add(add))) as u32);
        ((ipa_to_usb_ep_cfg).hdr).hdr_len = (((62 as u64)) as u32);
        ((ipa_to_usb_ep_cfg).hdr).hdr_additional_const_len = (((18 as i32)) as u32);
        qmap_hdr::__bf_set_additional_hdr_size((((&raw mut (qmap_template_hdr))) as *mut qmap_hdr), (((4 as i32)) as u16));
    } else {
        ((*(usb_to_ipa_ep_cfg)).hdr).hdr_len = (((((14 as i32)).wrapping_add(add))) as u32);
        ((ipa_to_usb_ep_cfg).hdr).hdr_len = (((58 as u64)) as u32);
        ((ipa_to_usb_ep_cfg).hdr).hdr_additional_const_len = (((14 as i32)) as u32);
    }
    ((*(usb_to_ipa_ep_cfg)).deaggr).max_packet_len = max_xfer_size_bytes_to_dev;
    result = ipa3_cfg_ep(usb_to_ipa_hdl, ((usb_to_ipa_ep_cfg) as *const ipa_ep_cfg));
    if (result) != 0 {
        { {
}
_printk(((b"\x013failed to configure USB to IPA point\n\0".as_ptr()) as *const u8)) };
        return result;
    }
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d IPA<-USB end-point configured\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_ep_registers_cfg\0".as_ptr()) as *const u8), (2173 as i32));
                }
            }
        }
    }
    ((ipa_to_usb_ep_cfg).aggr).aggr_byte_limit = { let __a: u32 = ((max_xfer_size_bytes_to_host).wrapping_sub(mtu)); let __b: u32 = (((1024 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    if ((((ipa_to_usb_ep_cfg).aggr).aggr_byte_limit) == ((0 as u32))) {
        ((ipa_to_usb_ep_cfg).aggr).aggr_time_limit = (0 as u32);
        ((ipa_to_usb_ep_cfg).aggr).aggr_pkt_limit = (((1 as i32)) as u32);
    } else {
        ((ipa_to_usb_ep_cfg).aggr).aggr_time_limit = (((1000 as i32)) as u32);
        ((ipa_to_usb_ep_cfg).aggr).aggr_pkt_limit = (0 as u32);
    }
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d RNDIS aggregation param: en=%d byte_limit=%d time_limit=%d pkt_limit=%d\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_ep_registers_cfg\0".as_ptr()) as *const u8), (2192 as i32), ((ipa_to_usb_ep_cfg).aggr).aggr_en, ((ipa_to_usb_ep_cfg).aggr).aggr_byte_limit, ((ipa_to_usb_ep_cfg).aggr).aggr_time_limit, ((ipa_to_usb_ep_cfg).aggr).aggr_pkt_limit);
                }
            }
        }
    }
    ((*(usb_to_ipa_ep_cfg)).hdr).hdr_metadata_reg_valid = (((1 as i32)) as u32);
    if ipa3_is_ulso_supported() {
        ((ipa_to_usb_ep_cfg).ulso).is_ulso_pipe = ((1 as i32)) != 0;
    }
    if is_vlan_mode {
        ((*(usb_to_ipa_ep_cfg)).hdr).hdr_ofst_metadata_valid = (((1 as i32)) as u32);
        ((*(usb_to_ipa_ep_cfg)).hdr).hdr_ofst_metadata = (((58 as u64)) as u32);
        ((*(usb_to_ipa_ep_cfg)).hdr).hdr_metadata_reg_valid = (0 as u32);
    }
    result = ipa3_cfg_ep(ipa_to_usb_hdl, (((((&raw mut (ipa_to_usb_ep_cfg))) as *mut ipa_ep_cfg)) as *const ipa_ep_cfg));
    if (result) != 0 {
        { {
}
_printk(((b"\x013failed to configure IPA to USB end-point\n\0".as_ptr()) as *const u8)) };
        return result;
    }
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d IPA->USB end-point configured\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_ep_registers_cfg\0".as_ptr()) as *const u8), (2213 as i32));
                }
            }
        }
    }
    return (0 as i32);
}

// source line 2224
unsafe extern "C" fn rndis_ipa_set_device_ethernet_addr(mut net: *mut net_device, mut device_ethaddr: *mut u8) -> i32 {
    if (!(is_valid_ether_addr(((device_ethaddr) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(net)).addr_len = (((6 as i32)) as u8);
    dev_addr_set(net, ((device_ethaddr) as *const u8));
    return (0 as i32);
}

// source line 2252
unsafe extern "C" fn rndis_ipa_next_state(mut current_state: u32, mut operation: u32) -> u32 {
    let mut next_state: i32 = (5 as i32);
    match ((current_state) as i128) {
        0 => '__kf_sw_1: {
            if ((operation) == ((0 as u32))) {
                next_state = (1 as i32);
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if ((operation) == ((((1 as i32)) as u32))) {
                next_state = (2 as i32);
            } else {
                if ((operation) == ((((2 as i32)) as u32))) {
                    next_state = (3 as i32);
                } else {
                    if ((operation) == ((((5 as i32)) as u32))) {
                        next_state = (0 as i32);
                    }
                }
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if ((operation) == ((((4 as i32)) as u32))) {
                next_state = (1 as i32);
            } else {
                if ((operation) == ((((2 as i32)) as u32))) {
                    next_state = (4 as i32);
                }
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if ((operation) == ((((3 as i32)) as u32))) {
                next_state = (1 as i32);
            } else {
                if ((operation) == ((((1 as i32)) as u32))) {
                    next_state = (4 as i32);
                } else {
                    if ((operation) == ((((5 as i32)) as u32))) {
                        next_state = (0 as i32);
                    }
                }
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            if ((operation) == ((((3 as i32)) as u32))) {
                next_state = (2 as i32);
            } else {
                if ((operation) == ((((4 as i32)) as u32))) {
                    next_state = (3 as i32);
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"rndis_ipa_next_state\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: State is not supported\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_next_state\0".as_ptr()) as *const u8), (2292 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
}
 };
                if !(ipa_rndis_logbuf).is_null() {
                    {
                        if !(ipa_rndis_logbuf).is_null() {
                            ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d State is not supported\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_next_state\0".as_ptr()) as *const u8), (2292 as i32));
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
    }
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d state transition ( %s -> %s )- %s\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_next_state\0".as_ptr()) as *const u8), (2301 as i32), rndis_ipa_state_string(current_state), rndis_ipa_state_string(((next_state) as u32)), (if ((next_state) == ((5 as i32))) { ((b"Forbidden\0".as_ptr()) as *mut u8) } else { ((b"Allowed\0".as_ptr()) as *mut u8) }));
                }
            }
        }
    }
    return ((next_state) as u32);
}

// source line 2310
unsafe extern "C" fn rndis_ipa_state_string(mut state: u32) -> *const u8 {
    match ((state) as i128) {
        0 => '__kf_sw_1: {
            return ((b"RNDIS_IPA_UNLOADED\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"RNDIS_IPA_INITIALIZED\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"RNDIS_IPA_CONNECTED\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"RNDIS_IPA_UP\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"RNDIS_IPA_CONNECTED_AND_UP\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"Not supported\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 2328
unsafe extern "C" fn rndis_ipa_dump_skb(mut skb: *mut sk_buff) {
    let mut i: i32 = 0 as i32;
    let mut cur: *mut u32 = (((*(skb)).data) as *mut u32);
    let mut byte: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d packet dump start for skb->len=%d\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_dump_skb\0".as_ptr()) as *const u8), (2336 as i32), (*(skb)).len);
                }
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ({ let __a: u32 = (*(skb)).len; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_1; }
            byte = (((cur).wrapping_offset((i) as isize)) as *mut u8);
            { {
}
_printk(((b"\x016%2d %08x   %02x %02x %02x %02x\n\0".as_ptr()) as *const u8), i, (*((cur).wrapping_offset((i) as isize))), (((*(byte).wrapping_offset(((0 as i32)) as isize))) as i32), (((*(byte).wrapping_offset(((1 as i32)) as isize))) as i32), (((*(byte).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(byte).wrapping_offset(((3 as i32)) as isize))) as i32)) };
        }
    }
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d packet dump ended for skb->len=%d\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_dump_skb\0".as_ptr()) as *const u8), (2346 as i32), (*(skb)).len);
                }
            }
        }
    }
}

// source line 2353
unsafe extern "C" fn rndis_ipa_debugfs_init(mut rndis_ipa_ctx: *mut rndis_ipa_dev) {
    let mut flags_read_write: u32 = 0 as u32;
    let mut flags_read_only: u32 = 0 as u32;
    let mut flags_write_only: u32 = 0 as u32;
    let mut file: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut aggr_directory: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    '__lbl_fail_directory: {
        '__lbl_fail_file: {
            flags_read_write = (((438 as i32)) as u32);
            flags_read_only = (((292 as i32)) as u32);
            flags_write_only = (((146 as i32)) as u32);
            {
                (0 as i32);
                if !(ipa_rndis_logbuf).is_null() {
                    {
                        if !(ipa_rndis_logbuf).is_null() {
                            ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d begin\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_debugfs_init\0".as_ptr()) as *const u8), (2361 as i32));
                        }
                    }
                }
            }
            if (!(!(rndis_ipa_ctx).is_null())) {
                return;
            }
            (*(rndis_ipa_ctx)).directory = debugfs_create_dir(((b"rndis_ipa\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
            if (!(!((*(rndis_ipa_ctx)).directory).is_null())) {
                {
                    { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: could not create debugfs directory entry\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_debugfs_init\0".as_ptr()) as *const u8), (2368 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
                    if !(ipa_rndis_logbuf).is_null() {
                        {
                            if !(ipa_rndis_logbuf).is_null() {
                                ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d could not create debugfs directory entry\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_debugfs_init\0".as_ptr()) as *const u8), (2368 as i32));
                            }
                        }
                    }
                }
                break '__lbl_fail_directory;
            }
            debugfs_create_bool(((b"tx_filter\0".as_ptr()) as *const u8), ((flags_read_write) as u16), (*(rndis_ipa_ctx)).directory, (((&raw mut (*(rndis_ipa_ctx)).tx_filter)) as *mut bool));
            debugfs_create_bool(((b"rx_filter\0".as_ptr()) as *const u8), ((flags_read_write) as u16), (*(rndis_ipa_ctx)).directory, (((&raw mut (*(rndis_ipa_ctx)).rx_filter)) as *mut bool));
            debugfs_create_bool(((b"icmp_filter\0".as_ptr()) as *const u8), ((flags_read_write) as u16), (*(rndis_ipa_ctx)).directory, (((&raw mut (*(rndis_ipa_ctx)).icmp_filter)) as *mut bool));
            debugfs_create_u32(((b"outstanding_high\0".as_ptr()) as *const u8), ((flags_read_write) as u16), (*(rndis_ipa_ctx)).directory, (((&raw mut (*(rndis_ipa_ctx)).outstanding_high)) as *mut u32));
            debugfs_create_u32(((b"outstanding_low\0".as_ptr()) as *const u8), ((flags_read_write) as u16), (*(rndis_ipa_ctx)).directory, (((&raw mut (*(rndis_ipa_ctx)).outstanding_low)) as *mut u32));
            file = debugfs_create_file_full(((b"outstanding\0".as_ptr()) as *const u8), ((flags_read_only) as u16), (*(rndis_ipa_ctx)).directory, ((rndis_ipa_ctx) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (rndis_ipa_debugfs_atomic_ops))) as *const file_operations));
            if (!(!(file).is_null())) {
                {
                    { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: could not create outstanding file\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_debugfs_init\0".as_ptr()) as *const u8), (2399 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
                    if !(ipa_rndis_logbuf).is_null() {
                        {
                            if !(ipa_rndis_logbuf).is_null() {
                                ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d could not create outstanding file\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_debugfs_init\0".as_ptr()) as *const u8), (2399 as i32));
                            }
                        }
                    }
                }
                break '__lbl_fail_file;
            }
            debugfs_create_u8(((b"state\0".as_ptr()) as *const u8), ((flags_read_only) as u16), (*(rndis_ipa_ctx)).directory, (((((&raw mut (*(rndis_ipa_ctx)).state)) as *mut u32)) as *mut u8));
            debugfs_create_u32(((b"tx_dropped\0".as_ptr()) as *const u8), ((flags_read_only) as u16), (*(rndis_ipa_ctx)).directory, (((&raw mut (*(rndis_ipa_ctx)).tx_dropped)) as *mut u32));
            debugfs_create_u32(((b"rx_dropped\0".as_ptr()) as *const u8), ((flags_read_only) as u16), (*(rndis_ipa_ctx)).directory, (((&raw mut (*(rndis_ipa_ctx)).rx_dropped)) as *mut u32));
            aggr_directory = debugfs_create_dir(((b"rndis_ipa_aggregation\0".as_ptr()) as *const u8), (*(rndis_ipa_ctx)).directory);
            if (!(!(aggr_directory).is_null())) {
                {
                    { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: could not create debugfs aggr entry\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_debugfs_init\0".as_ptr()) as *const u8), (2419 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
                    if !(ipa_rndis_logbuf).is_null() {
                        {
                            if !(ipa_rndis_logbuf).is_null() {
                                ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d could not create debugfs aggr entry\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_debugfs_init\0".as_ptr()) as *const u8), (2419 as i32));
                            }
                        }
                    }
                }
                break '__lbl_fail_directory;
            }
            file = debugfs_create_file_full(((b"aggr_value_set\0".as_ptr()) as *const u8), ((flags_write_only) as u16), aggr_directory, ((rndis_ipa_ctx) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (rndis_ipa_aggr_ops))) as *const file_operations));
            if (!(!(file).is_null())) {
                {
                    { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: could not create aggr_value_set file\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_debugfs_init\0".as_ptr()) as *const u8), (2428 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
                    if !(ipa_rndis_logbuf).is_null() {
                        {
                            if !(ipa_rndis_logbuf).is_null() {
                                ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d could not create aggr_value_set file\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_debugfs_init\0".as_ptr()) as *const u8), (2428 as i32));
                            }
                        }
                    }
                }
                break '__lbl_fail_file;
            }
            debugfs_create_u8(((b"aggr_enable\0".as_ptr()) as *const u8), ((flags_read_write) as u16), aggr_directory, (((((&raw mut ((ipa_to_usb_ep_cfg).aggr).aggr_en)) as *mut u32)) as *mut u8));
            debugfs_create_u8(((b"aggr_type\0".as_ptr()) as *const u8), ((flags_read_write) as u16), aggr_directory, (((((&raw mut ((ipa_to_usb_ep_cfg).aggr).aggr)) as *mut u32)) as *mut u8));
            debugfs_create_u32(((b"aggr_byte_limit\0".as_ptr()) as *const u8), ((flags_read_write) as u16), aggr_directory, (((&raw mut ((ipa_to_usb_ep_cfg).aggr).aggr_byte_limit)) as *mut u32));
            debugfs_create_u32(((b"aggr_time_limit\0".as_ptr()) as *const u8), ((flags_read_write) as u16), aggr_directory, (((&raw mut ((ipa_to_usb_ep_cfg).aggr).aggr_time_limit)) as *mut u32));
            debugfs_create_u32(((b"aggr_pkt_limit\0".as_ptr()) as *const u8), ((flags_read_write) as u16), aggr_directory, (((&raw mut ((ipa_to_usb_ep_cfg).aggr).aggr_pkt_limit)) as *mut u32));
            debugfs_create_bool(((b"tx_dump_enable\0".as_ptr()) as *const u8), ((flags_read_write) as u16), (*(rndis_ipa_ctx)).directory, (((&raw mut (*(rndis_ipa_ctx)).tx_dump_enable)) as *mut bool));
            debugfs_create_bool(((b"rx_dump_enable\0".as_ptr()) as *const u8), ((flags_read_write) as u16), (*(rndis_ipa_ctx)).directory, (((&raw mut (*(rndis_ipa_ctx)).rx_dump_enable)) as *mut bool));
            debugfs_create_bool(((b"deaggregation_enable\0".as_ptr()) as *const u8), ((flags_read_write) as u16), (*(rndis_ipa_ctx)).directory, (((&raw mut (*(rndis_ipa_ctx)).deaggregation_enable)) as *mut bool));
            debugfs_create_u32(((b"error_msec_sleep_time\0".as_ptr()) as *const u8), ((flags_read_write) as u16), (*(rndis_ipa_ctx)).directory, (((&raw mut (*(rndis_ipa_ctx)).error_msec_sleep_time)) as *mut u32));
            debugfs_create_bool(((b"during_xmit_error\0".as_ptr()) as *const u8), ((flags_read_only) as u16), (*(rndis_ipa_ctx)).directory, (((&raw mut (*(rndis_ipa_ctx)).during_xmit_error)) as *mut bool));
            debugfs_create_bool(((b"is_vlan_mode\0".as_ptr()) as *const u8), ((flags_read_only) as u16), (*(rndis_ipa_ctx)).directory, (((&raw mut (*(rndis_ipa_ctx)).is_vlan_mode)) as *mut bool));
            {
                (0 as i32);
                if !(ipa_rndis_logbuf).is_null() {
                    {
                        if !(ipa_rndis_logbuf).is_null() {
                            ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d debugfs entries were created\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_debugfs_init\0".as_ptr()) as *const u8), (2484 as i32));
                        }
                    }
                }
            }
            {
                (0 as i32);
                if !(ipa_rndis_logbuf).is_null() {
                    {
                        if !(ipa_rndis_logbuf).is_null() {
                            ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d end\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_debugfs_init\0".as_ptr()) as *const u8), (2485 as i32));
                        }
                    }
                }
            }
            return;
        } // label: fail_file
        debugfs_remove((*(rndis_ipa_ctx)).directory);
    } // label: fail_directory
    return;
}

// source line 2494
unsafe extern "C" fn rndis_ipa_debugfs_destroy(mut rndis_ipa_ctx: *mut rndis_ipa_dev) {
    debugfs_remove((*(rndis_ipa_ctx)).directory);
}

// source line 2507
unsafe extern "C" fn rndis_ipa_debugfs_aggr_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut rndis_ipa_ctx: *mut rndis_ipa_dev = (((*(inode)).i_private) as *mut rndis_ipa_dev);
    (*(file)).private_data = ((rndis_ipa_ctx) as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 2518
unsafe extern "C" fn rndis_ipa_debugfs_aggr_write(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut rndis_ipa_ctx: *mut rndis_ipa_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rndis_ipa_dev);
    let mut result: i32 = 0 as i32;
    if ((file) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut file))) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    rndis_ipa_ctx = (((*(file)).private_data) as *mut rndis_ipa_dev);
    result = ipa3_cfg_ep((*(rndis_ipa_ctx)).usb_to_ipa_hdl, (((((&raw mut (ipa_to_usb_ep_cfg))) as *mut ipa_ep_cfg)) as *const ipa_ep_cfg));
    if (result) != 0 {
        { {
}
_printk(((b"\x013failed to re-configure USB to IPA point\n\0".as_ptr()) as *const u8)) };
        return ((result) as i64);
    }
    { {
}
_printk(((b"\x016IPA<-USB end-point re-configured\n\0".as_ptr()) as *const u8)) };
    return ((count) as i64);
}

// source line 2539
unsafe extern "C" fn rndis_ipa_debugfs_atomic_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut rndis_ipa_ctx: *mut rndis_ipa_dev = (((*(inode)).i_private) as *mut rndis_ipa_dev);
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d begin\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_debugfs_atomic_open\0".as_ptr()) as *const u8), (2543 as i32));
                }
            }
        }
    }
    (*(file)).private_data = (((((&raw mut (*(rndis_ipa_ctx)).outstanding_pkts)) as *mut atomic_t)) as *mut core::ffi::c_void);
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d end\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_debugfs_atomic_open\0".as_ptr()) as *const u8), (2547 as i32));
                }
            }
        }
    }
    return (0 as i32);
}

// source line 2552
unsafe extern "C" fn rndis_ipa_debugfs_atomic_read(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut nbytes: i32 = 0 as i32;
    let mut atomic_str: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut atomic_var: *mut atomic_t = (((*(file)).private_data) as *mut atomic_t);
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d begin\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_debugfs_atomic_read\0".as_ptr()) as *const u8), (2559 as i32));
                }
            }
        }
    }
    nbytes = scnprintf((((&raw mut (atomic_str))) as *mut u8), (4u64), ((b"%d\n\0".as_ptr()) as *const u8), atomic_read(((atomic_var) as *const atomic_t)));
    {
        (0 as i32);
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d end\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_debugfs_atomic_read\0".as_ptr()) as *const u8), (2565 as i32));
                }
            }
        }
    }
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (atomic_str))) as *mut u8)) as *const core::ffi::c_void), ((nbytes) as u64));
}

// source line 2570
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rndis_ipa_init_module() -> i32 {
    ipa_rndis_logbuf = ipc_log_context_create((50 as i32), ((b"ipa_rndis\0".as_ptr()) as *const u8), (((65536 as i32)) as u32));
    if ((ipa_rndis_logbuf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        { {
}
_printk(((b"\x013RNDIS_IPA@%s@%d@ctx:%s: failed to create IPC log, continue...\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init_module\0".as_ptr()) as *const u8), (2575 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
        if !(ipa_rndis_logbuf).is_null() {
            {
                if !(ipa_rndis_logbuf).is_null() {
                    ipc_log_string(ipa_rndis_logbuf, ((b"RNDIS_IPA %s:%d failed to create IPC log, continue...\n\0".as_ptr()) as *const u8), ((b"rndis_ipa_init_module\0".as_ptr()) as *const u8), (2575 as i32));
                }
            }
        }
    }
    { {
}
_printk(((b"\x016RNDIS_IPA module is loaded.\n\0".as_ptr()) as *const u8)) };
    return (0 as i32);
}

// source line 2582
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rndis_ipa_cleanup_module() {
    if !(ipa_rndis_logbuf).is_null() {
        ipc_log_context_destroy(ipa_rndis_logbuf);
    }
    ipa_rndis_logbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    { {
}
_printk(((b"\x016RNDIS_IPA module is unloaded.\n\0".as_ptr()) as *const u8)) };
}

