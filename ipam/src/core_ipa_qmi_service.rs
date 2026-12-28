// ===========================================================================
// LAYER 1: Module Core Logic — ipa_qmi_service
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_qmi_service.c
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
    pub static mut ipa3_svc_handle: *mut qmi_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmi_handle);
    pub static mut ipa_clnt_req_workqueue: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    pub static mut ipa3_qmi_modem_init_fin: bool = false;
    pub static mut ipa3_qmi_indication_fin: bool = false;
    pub static mut ipa3_qmi_service_init_work: work_struct = unsafe { core::mem::zeroed() };
    pub static mut ipa_wan_platform: u32 = 0 as u32;
    #[unsafe(no_mangle)]
    pub static mut ipa3_qmi_ctx: *mut ipa3_qmi_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_qmi_context);
    pub static mut workqueues_stopped: bool = false;
    pub static mut ipa3_modem_init_cmplt: bool = false;
    pub static mut first_time_handshake: bool = false;
    pub static mut send_qmi_init_q6: bool = false;
    pub static mut nat_move_qmi_disabled: bool = false;
    #[unsafe(no_mangle)]
    pub static mut ipa3_qmi_lock: mutex = unsafe { core::mem::zeroed() };
    pub static mut aggr_req: ipa_mhi_prime_aggr_info_req_msg_v01 = unsafe { { let mut __init: ipa_mhi_prime_aggr_info_req_msg_v01 = core::mem::zeroed();
__init.aggr_info_valid = (((1 as i32)) as u8);
__init.aggr_info_len = (((5 as i32)) as u32);
__init.aggr_info[0].ic_type = (2 as i32);
__init.aggr_info[0].ep_type = (5 as i32);
__init.aggr_info[0].bytes_count = (((16 as i32)) as u32);
__init.aggr_info[1].ic_type = (2 as i32);
__init.aggr_info[1].ep_type = (6 as i32);
__init.aggr_info[1].bytes_count = (((24 as i32)) as u32);
__init.aggr_info[1].aggr_type = (2 as i32);
__init.aggr_info[2].ic_type = (2 as i32);
__init.aggr_info[2].ep_type = (7 as i32);
__init.aggr_info[2].bytes_count = (((16 as i32)) as u32);
__init.aggr_info[2].aggr_type = (2 as i32);
__init.aggr_info[3].ic_type = (2 as i32);
__init.aggr_info[3].ep_type = (8 as i32);
__init.aggr_info[3].bytes_count = (((31 as i32)) as u32);
__init.aggr_info[3].aggr_type = (2 as i32);
__init.aggr_info[4].ic_type = (2 as i32);
__init.aggr_info[4].ep_type = (9 as i32);
__init.aggr_info[4].bytes_count = (((31 as i32)) as u32);
__init.aggr_info[4].aggr_type = (2 as i32);
__init } };
    pub static mut ipa3_work_svc_arrive: delayed_work = unsafe { { let mut __init: delayed_work = core::mem::zeroed();
__init.work.data.counter = (((4503599625273344 as u64)) as i64);
__init.work.entry.next = (((&raw mut ((ipa3_work_svc_arrive).work).entry)) as *mut list_head);
__init.work.entry.prev = (((&raw mut ((ipa3_work_svc_arrive).work).entry)) as *mut list_head);
__init.work.func = Some(ipa3_q6_clnt_svc_arrive);
__init.timer.entry.next = (((((16045481047390946048 as u64)) as *mut core::ffi::c_void)) as *mut hlist_node);
__init.timer.function = Some(delayed_work_timer_fn);
__init.timer.flags = (((2097152 as i32)) as u32);
__init } };
    pub static mut ipa3_work_svc_exit: delayed_work = unsafe { { let mut __init: delayed_work = core::mem::zeroed();
__init.work.data.counter = (((4503599625273344 as u64)) as i64);
__init.work.entry.next = (((&raw mut ((ipa3_work_svc_exit).work).entry)) as *mut list_head);
__init.work.entry.prev = (((&raw mut ((ipa3_work_svc_exit).work).entry)) as *mut list_head);
__init.work.func = Some(ipa3_q6_clnt_svc_exit);
__init.timer.entry.next = (((((16045481047390946048 as u64)) as *mut core::ffi::c_void)) as *mut hlist_node);
__init.timer.function = Some(delayed_work_timer_fn);
__init.timer.flags = (((2097152 as i32)) as u32);
__init } };
    pub static mut ipa_q6_clnt: *mut qmi_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmi_handle);
    pub static mut server_ops: qmi_ops = unsafe { { let mut __init: qmi_ops = core::mem::zeroed();
__init.del_client = Some(ipa3_a5_svc_disconnect_cb);
__init } };
    pub static mut client_ops: qmi_ops = unsafe { { let mut __init: qmi_ops = core::mem::zeroed();
__init.new_server = Some(ipa3_q6_clnt_svc_event_notify_svc_new);
__init.del_server = Some(ipa3_q6_clnt_svc_event_notify_svc_exit);
__init.net_reset = Some(ipa3_q6_clnt_svc_event_notify_net_reset);
__init } };
    pub static mut server_handlers: [qmi_msg_handler; 16] = unsafe { { let mut __init: [qmi_msg_handler; 16] = core::mem::zeroed();
__init[0].r#type = (0 as u32);
__init[0].msg_id = (((32 as i32)) as u32);
__init[0].ei = (((((&raw mut (ipa3_indication_reg_req_msg_data_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[0].decoded_size = (10u64);
__init[0].r#fn = Some(ipa3_handle_indication_req);
__init[1].r#type = (0 as u32);
__init[1].msg_id = (((35 as i32)) as u32);
__init[1].ei = (((((&raw mut (ipa3_install_fltr_rule_req_msg_data_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[1].decoded_size = (41792u64);
__init[1].r#fn = Some(ipa3_handle_install_filter_rule_req);
__init[2].r#type = (0 as u32);
__init[2].msg_id = (((36 as i32)) as u32);
__init[2].ei = (((((&raw mut (ipa3_fltr_installed_notif_req_msg_data_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[2].decoded_size = (1908u64);
__init[2].r#fn = Some(ipa3_handle_filter_installed_notify_req);
__init[3].r#type = (0 as u32);
__init[3].msg_id = (((39 as i32)) as u32);
__init[3].ei = (((((&raw mut (ipa3_config_req_msg_data_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[3].decoded_size = (112u64);
__init[3].r#fn = Some(handle_ipa_config_req);
__init[4].r#type = (0 as u32);
__init[4].msg_id = (((53 as i32)) as u32);
__init[4].ei = (((((&raw mut (ipa3_init_modem_driver_cmplt_req_msg_data_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[4].decoded_size = (1u64);
__init[4].r#fn = Some(ipa3_handle_modem_init_cmplt_req);
__init[5].r#type = (0 as u32);
__init[5].msg_id = (((61 as i32)) as u32);
__init[5].ei = (((((&raw mut (ipa_mhi_alloc_channel_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[5].decoded_size = (848u64);
__init[5].r#fn = Some(ipa3_handle_mhi_alloc_channel_req);
__init[6].r#type = (0 as u32);
__init[6].msg_id = (((59 as i32)) as u32);
__init[6].ei = (((((&raw mut (ipa_mhi_clk_vote_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[6].decoded_size = (16u64);
__init[6].r#fn = Some(ipa3_handle_mhi_vote_req);
__init[7].r#type = (0 as u32);
__init[7].msg_id = (((70 as i32)) as u32);
__init[7].ei = (((((&raw mut (ipa_move_nat_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[7].decoded_size = (4u64);
__init[7].r#fn = Some(ipa3_handle_move_nat_req);
__init[8].r#type = (0 as u32);
__init[8].msg_id = (((73 as i32)) as u32);
__init[8].ei = (((((&raw mut (ipa_wlan_opt_dp_rsrv_filter_req_msg_data_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[8].decoded_size = (12u64);
__init[8].r#fn = Some(ipa3_handle_ipa_wlan_opt_dp_rsrv_filter_req);
__init[9].r#type = (0 as u32);
__init[9].msg_id = (((74 as i32)) as u32);
__init[9].ei = (((((&raw mut (ipa_wlan_opt_dp_add_filter_req_msg_data_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[9].decoded_size = (64u64);
__init[9].r#fn = Some(ipa3_handle_ipa_wlan_opt_dp_add_filter_req);
__init[10].r#type = (0 as u32);
__init[10].msg_id = (((75 as i32)) as u32);
__init[10].ei = (((((&raw mut (ipa_wlan_opt_dp_remove_filter_req_msg_data_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[10].decoded_size = (8u64);
__init[10].r#fn = Some(ipa3_handle_ipa_wlan_opt_dp_remove_filter_req);
__init[11].r#type = (0 as u32);
__init[11].msg_id = (((76 as i32)) as u32);
__init[11].ei = (((((&raw mut (ipa_wlan_opt_dp_remove_all_filter_req_msg_data_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[11].decoded_size = (2u64);
__init[11].r#fn = Some(ipa3_handle_ipa_wlan_opt_dp_remove_all_filter_req);
__init[12].r#type = (0 as u32);
__init[12].msg_id = (((79 as i32)) as u32);
__init[12].ei = (((((&raw mut (ipa_wlan_opt_dp_wlan_ctrl_pkt_rcvd_req_msg_data_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[12].decoded_size = (4u64);
__init[12].r#fn = Some(ipa3_handle_ipa_wlan_opt_dp_wlan_ctrl_pkt_rcvd_req);
__init[13].r#type = (0 as u32);
__init[13].msg_id = (((80 as i32)) as u32);
__init[13].ei = (((((&raw mut (ipa_wlan_opt_dp_add_filter_req_msg_data_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[13].decoded_size = (64u64);
__init[13].r#fn = Some(ipa3_handle_ipa_wlan_opt_dp_add_ctrl_filter_req);
__init[14].r#type = (0 as u32);
__init[14].msg_id = (((81 as i32)) as u32);
__init[14].ei = (((((&raw mut (ipa_wlan_opt_dp_remove_filter_req_msg_data_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[14].decoded_size = (8u64);
__init[14].r#fn = Some(ipa3_handle_ipa_wlan_opt_dp_remove_ctrl_filter_req);
__init } };
    pub static mut client_handlers: [qmi_msg_handler; 4] = unsafe { { let mut __init: [qmi_msg_handler; 4] = core::mem::zeroed();
__init[0].r#type = (((4 as i32)) as u32);
__init[0].msg_id = (((51 as i32)) as u32);
__init[0].ei = (((((&raw mut (ipa3_data_usage_quota_reached_ind_msg_data_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[0].decoded_size = (24u64);
__init[0].r#fn = Some(ipa3_q6_clnt_quota_reached_ind_cb);
__init[1].r#type = (((4 as i32)) as u32);
__init[1].msg_id = (((58 as i32)) as u32);
__init[1].ei = (((((&raw mut (ipa3_install_fltr_rule_req_msg_data_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[1].decoded_size = (8u64);
__init[1].r#fn = Some(ipa3_q6_clnt_install_firewall_rules_ind_cb);
__init[2].r#type = (((4 as i32)) as u32);
__init[2].msg_id = (((68 as i32)) as u32);
__init[2].ei = (((((&raw mut (ipa_bw_change_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[2].decoded_size = (((14 as i32)) as u64);
__init[2].r#fn = Some(ipa3_q6_clnt_bw_change_ind_cb);
__init } };
}
use __globals::ipa3_svc_handle;
use __globals::ipa_clnt_req_workqueue;
use __globals::ipa3_qmi_modem_init_fin;
use __globals::ipa3_qmi_indication_fin;
use __globals::ipa3_qmi_service_init_work;
use __globals::ipa_wan_platform;
pub use __globals::ipa3_qmi_ctx;
use __globals::workqueues_stopped;
use __globals::ipa3_modem_init_cmplt;
use __globals::first_time_handshake;
use __globals::send_qmi_init_q6;
use __globals::nat_move_qmi_disabled;
pub use __globals::ipa3_qmi_lock;
use __globals::aggr_req;
use __globals::ipa3_work_svc_arrive;
use __globals::ipa3_work_svc_exit;
use __globals::ipa_q6_clnt;
use __globals::server_ops;
use __globals::client_ops;
use __globals::server_handlers;
use __globals::client_handlers;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_qmi_enable_force_clear_datapath_send: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_qmi_enable_force_clear_datapath_send ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_qmi_disable_force_clear_datapath_send: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_qmi_disable_force_clear_datapath_send ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_handle_ipa_wlan_opt_dp_set_wlan_ctrl_ready_req: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_handle_ipa_wlan_opt_dp_set_wlan_ctrl_ready_req ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_qmi_send_wdi_opt_dpath_rsrv_flt_ind: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_qmi_send_wdi_opt_dpath_rsrv_flt_ind ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_qmi_send_wdi_opt_dpath_rmv_all_flt_ind: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_qmi_send_wdi_opt_dpath_rmv_all_flt_ind ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_qmi_send_wdi_opt_dpath_rmv_ctrl_flt_ind: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_qmi_send_wdi_opt_dpath_rmv_ctrl_flt_ind ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_qmi_send_wdi_opt_dpath_ep_info: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_qmi_send_wdi_opt_dpath_ep_info ; .previous");

// source line 94
unsafe extern "C" fn ipa3_handle_indication_req(mut qmi_handle: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut decoded_msg: *const core::ffi::c_void) {
    let mut indication_req: *mut ipa_indication_reg_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_indication_reg_req_msg_v01);
    let mut resp: ipa_indication_reg_resp_msg_v01 = core::mem::zeroed::<ipa_indication_reg_resp_msg_v01>();
    let mut ind: ipa_master_driver_init_complt_ind_msg_v01 = core::mem::zeroed::<ipa_master_driver_init_complt_ind_msg_v01>();
    let mut rc: i32 = 0 as i32;
    indication_req = ((decoded_msg) as *mut ipa_indication_reg_req_msg_v01);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Received INDICATION Request\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_indication_req\0".as_ptr()) as *const u8), (105 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Received INDICATION Request\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_indication_req\0".as_ptr()) as *const u8), (105 as i32));
            }
        }
    }
    memcpy((((((&raw mut (*(ipa3_qmi_ctx)).client_sq)) as *mut sockaddr_qrtr)) as *mut core::ffi::c_void), ((sq) as *const core::ffi::c_void), (12u64));
    memset((((((&raw mut (resp))) as *mut ipa_indication_reg_resp_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    ((resp).resp).result = (0 as u16);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d qmi_snd_rsp: result %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_indication_req\0".as_ptr()) as *const u8), (114 as i32), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d qmi_snd_rsp: result %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_indication_req\0".as_ptr()) as *const u8), (114 as i32), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32));
            }
        }
    }
    rc = ((qmi_send_response(qmi_handle, sq, txn, (32 as i32), (((7 as i32)) as u64), (((((&raw mut (ipa3_indication_reg_resp_msg_data_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (resp))) as *mut ipa_indication_reg_resp_msg_v01)) as *const core::ffi::c_void))) as i32);
    if ((rc) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d send response for Indication register failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_indication_req\0".as_ptr()) as *const u8), (122 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d send response for Indication register failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_indication_req\0".as_ptr()) as *const u8), (122 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d send response for Indication register failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_indication_req\0".as_ptr()) as *const u8), (122 as i32));
                }
            }
        }
        return;
    }
    ipa3_qmi_indication_fin = ((1 as i32)) != 0;
    if ipa3_qmi_modem_init_fin {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d send indication to modem (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_indication_req\0".as_ptr()) as *const u8), (131 as i32), ((ipa3_qmi_modem_init_fin) as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d send indication to modem (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_indication_req\0".as_ptr()) as *const u8), (131 as i32), ((ipa3_qmi_modem_init_fin) as i32));
                }
            }
        }
        memset((((((&raw mut (ind))) as *mut ipa_master_driver_init_complt_ind_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (4u64));
        ((ind).master_driver_init_status).result = (0 as u16);
        rc = ((qmi_send_indication(qmi_handle, (((&raw mut (*(ipa3_qmi_ctx)).client_sq)) as *mut sockaddr_qrtr), (34 as i32), (((7 as i32)) as u64), (((((&raw mut (ipa3_master_driver_init_complt_ind_msg_data_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (ind))) as *mut ipa_master_driver_init_complt_ind_msg_v01)) as *const core::ffi::c_void))) as i32);
        if ((rc) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013ipa-wan %s:%d send indication failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_indication_req\0".as_ptr()) as *const u8), (145 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d send indication failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_indication_req\0".as_ptr()) as *const u8), (145 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d send indication failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_indication_req\0".as_ptr()) as *const u8), (145 as i32));
                    }
                }
            }
            ipa3_qmi_indication_fin = ((0 as i32)) != 0;
        }
    } else {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d not send indication\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_indication_req\0".as_ptr()) as *const u8), (149 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d not send indication\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_indication_req\0".as_ptr()) as *const u8), (149 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d not send indication\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_indication_req\0".as_ptr()) as *const u8), (149 as i32));
                }
            }
        }
    }
}

// source line 153
unsafe extern "C" fn ipa3_handle_install_filter_rule_req(mut qmi_handle: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut decoded_msg: *const core::ffi::c_void) {
    let mut rule_req: *mut ipa_install_fltr_rule_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_install_fltr_rule_req_msg_v01);
    let mut resp: ipa_install_fltr_rule_resp_msg_v01 = core::mem::zeroed::<ipa_install_fltr_rule_resp_msg_v01>();
    let mut rule_hdl: [u32; 35] = core::mem::zeroed::<[u32; 35]>();
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    rule_req = ((decoded_msg) as *mut ipa_install_fltr_rule_req_msg_v01);
    memset((((((&raw mut (rule_hdl))) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (140u64));
    memset((((((&raw mut (resp))) as *mut ipa_install_fltr_rule_resp_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (788u64));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Received install filter Request\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_install_filter_rule_req\0".as_ptr()) as *const u8), (166 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Received install filter Request\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_install_filter_rule_req\0".as_ptr()) as *const u8), (166 as i32));
            }
        }
    }
    rc = ipa3_copy_ul_filter_rule_to_ipa(((decoded_msg) as *mut ipa_install_fltr_rule_req_msg_v01));
    if (rc) != 0 {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d copy UL rules from modem is failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_install_filter_rule_req\0".as_ptr()) as *const u8), (172 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d copy UL rules from modem is failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_install_filter_rule_req\0".as_ptr()) as *const u8), (172 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d copy UL rules from modem is failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_install_filter_rule_req\0".as_ptr()) as *const u8), (172 as i32));
                }
            }
        }
        return;
    }
    ((resp).resp).result = (0 as u16);
    if (((((*(rule_req)).filter_spec_ex_list_valid) as i32)) == ((1 as i32))) {
        (resp).rule_id_valid = (((1 as i32)) as u8);
        if (((*(rule_req)).filter_spec_ex_list_len) > ((((35 as i32)) as u32))) {
            (resp).rule_id_len = (((35 as i32)) as u32);
            {
                { {
}
_printk(((b"\x013ipa-wan %s:%d installed (%d) max Q6-UL rules \0".as_ptr()) as *const u8), ((b"ipa3_handle_install_filter_rule_req\0".as_ptr()) as *const u8), (182 as i32), (35 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d installed (%d) max Q6-UL rules \0".as_ptr()) as *const u8), ((b"ipa3_handle_install_filter_rule_req\0".as_ptr()) as *const u8), (182 as i32), (35 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d installed (%d) max Q6-UL rules \0".as_ptr()) as *const u8), ((b"ipa3_handle_install_filter_rule_req\0".as_ptr()) as *const u8), (182 as i32), (35 as i32));
                    }
                }
            }
            {
                { {
}
_printk(((b"\x013ipa-wan %s:%d but modem gives total (%u)\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_install_filter_rule_req\0".as_ptr()) as *const u8), (184 as i32), (*(rule_req)).filter_spec_ex_list_len) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d but modem gives total (%u)\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_install_filter_rule_req\0".as_ptr()) as *const u8), (184 as i32), (*(rule_req)).filter_spec_ex_list_len);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d but modem gives total (%u)\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_install_filter_rule_req\0".as_ptr()) as *const u8), (184 as i32), (*(rule_req)).filter_spec_ex_list_len);
                    }
                }
            }
        } else {
            (resp).rule_id_len = (*(rule_req)).filter_spec_ex_list_len;
        }
    } else {
        (resp).rule_id_valid = (0 as u8);
        (resp).rule_id_len = (0 as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((resp).rule_id_len))) { break '__kf_loop_1; }
            (*((((&raw mut (resp).rule_id)) as *mut u32)).wrapping_offset((i) as isize)) = ((*((((&raw mut (*(rule_req)).filter_spec_ex_list)) as *mut ipa_filter_spec_ex_type_v01)).wrapping_offset((i) as isize))).rule_id;
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d qmi_snd_rsp: result %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_install_filter_rule_req\0".as_ptr()) as *const u8), (201 as i32), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d qmi_snd_rsp: result %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_install_filter_rule_req\0".as_ptr()) as *const u8), (201 as i32), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32));
            }
        }
    }
    rc = ((qmi_send_response(qmi_handle, sq, txn, (35 as i32), (((783 as i32)) as u64), (((((&raw mut (ipa3_install_fltr_rule_resp_msg_data_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (resp))) as *mut ipa_install_fltr_rule_resp_msg_v01)) as *const core::ffi::c_void))) as i32);
    if ((rc) < ((0 as i32))) {
        { {
}
_printk(((b"\x013ipa-wan %s:%d install filter rules failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_install_filter_rule_req\0".as_ptr()) as *const u8), (209 as i32)) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d install filter rules failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_install_filter_rule_req\0".as_ptr()) as *const u8), (209 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d install filter rules failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_install_filter_rule_req\0".as_ptr()) as *const u8), (209 as i32));
            }
        }
    } else {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Replied to install filter request\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_install_filter_rule_req\0".as_ptr()) as *const u8), (211 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Replied to install filter request\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_install_filter_rule_req\0".as_ptr()) as *const u8), (211 as i32));
            }
        }
    }
}

// source line 214
unsafe extern "C" fn ipa3_handle_filter_installed_notify_req(mut qmi_handle: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut decoded_msg: *const core::ffi::c_void) {
    let mut resp: ipa_fltr_installed_notif_resp_msg_v01 = core::mem::zeroed::<ipa_fltr_installed_notif_resp_msg_v01>();
    let mut rc: i32 = (0 as i32);
    memset((((((&raw mut (resp))) as *mut ipa_fltr_installed_notif_resp_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Received filter_install_notify Request\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_filter_installed_notify_req\0".as_ptr()) as *const u8), (224 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Received filter_install_notify Request\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_filter_installed_notify_req\0".as_ptr()) as *const u8), (224 as i32));
            }
        }
    }
    ((resp).resp).result = (0 as u16);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d qmi_snd_rsp: result %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_filter_installed_notify_req\0".as_ptr()) as *const u8), (228 as i32), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d qmi_snd_rsp: result %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_filter_installed_notify_req\0".as_ptr()) as *const u8), (228 as i32), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32));
            }
        }
    }
    rc = ((qmi_send_response(qmi_handle, sq, txn, (36 as i32), (((7 as i32)) as u64), (((((&raw mut (ipa3_fltr_installed_notif_resp_msg_data_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (resp))) as *mut ipa_fltr_installed_notif_resp_msg_v01)) as *const core::ffi::c_void))) as i32);
    if ((rc) < ((0 as i32))) {
        { {
}
_printk(((b"\x013ipa-wan %s:%d handle filter rules failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_filter_installed_notify_req\0".as_ptr()) as *const u8), (236 as i32)) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d handle filter rules failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_filter_installed_notify_req\0".as_ptr()) as *const u8), (236 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d handle filter rules failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_filter_installed_notify_req\0".as_ptr()) as *const u8), (236 as i32));
            }
        }
    } else {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Responsed filter_install_notify Request\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_filter_installed_notify_req\0".as_ptr()) as *const u8), (238 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Responsed filter_install_notify Request\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_filter_installed_notify_req\0".as_ptr()) as *const u8), (238 as i32));
            }
        }
    }
}

// source line 241
unsafe extern "C" fn handle_ipa_config_req(mut qmi_handle: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut decoded_msg: *const core::ffi::c_void) {
    let mut resp: ipa_config_resp_msg_v01 = core::mem::zeroed::<ipa_config_resp_msg_v01>();
    let mut rc: i32 = 0 as i32;
    memset((((((&raw mut (resp))) as *mut ipa_config_resp_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    ((resp).resp).result = (0 as u16);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Received IPA CONFIG Request\n\0".as_ptr()) as *const u8), ((b"handle_ipa_config_req\0".as_ptr()) as *const u8), (251 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Received IPA CONFIG Request\n\0".as_ptr()) as *const u8), ((b"handle_ipa_config_req\0".as_ptr()) as *const u8), (251 as i32));
            }
        }
    }
    rc = ipa_mhi_handle_ipa_config_req(((decoded_msg) as *mut ipa_config_req_msg_v01));
    if (rc) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d ipa3_mhi_handle_ipa_config_req failed %d\n\0".as_ptr()) as *const u8), ((b"handle_ipa_config_req\0".as_ptr()) as *const u8), (255 as i32), rc) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa3_mhi_handle_ipa_config_req failed %d\n\0".as_ptr()) as *const u8), ((b"handle_ipa_config_req\0".as_ptr()) as *const u8), (255 as i32), rc);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa3_mhi_handle_ipa_config_req failed %d\n\0".as_ptr()) as *const u8), ((b"handle_ipa_config_req\0".as_ptr()) as *const u8), (255 as i32), rc);
                    }
                }
            }
        }
        ((resp).resp).result = (((1 as i32)) as u16);
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d qmi_snd_rsp: result %d, err %d\n\0".as_ptr()) as *const u8), ((b"handle_ipa_config_req\0".as_ptr()) as *const u8), (260 as i32), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d qmi_snd_rsp: result %d, err %d\n\0".as_ptr()) as *const u8), ((b"handle_ipa_config_req\0".as_ptr()) as *const u8), (260 as i32), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32));
            }
        }
    }
    rc = ((qmi_send_response(qmi_handle, sq, txn, (39 as i32), (((7 as i32)) as u64), (((((&raw mut (ipa3_config_resp_msg_data_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (resp))) as *mut ipa_config_resp_msg_v01)) as *const core::ffi::c_void))) as i32);
    if ((rc) < ((0 as i32))) {
        { {
}
_printk(((b"\x013ipa-wan %s:%d QMI_IPA_CONFIG_RESP_V01 failed\n\0".as_ptr()) as *const u8), ((b"handle_ipa_config_req\0".as_ptr()) as *const u8), (268 as i32)) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d QMI_IPA_CONFIG_RESP_V01 failed\n\0".as_ptr()) as *const u8), ((b"handle_ipa_config_req\0".as_ptr()) as *const u8), (268 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI_IPA_CONFIG_RESP_V01 failed\n\0".as_ptr()) as *const u8), ((b"handle_ipa_config_req\0".as_ptr()) as *const u8), (268 as i32));
            }
        }
    } else {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Responsed QMI_IPA_CONFIG_RESP_V01\n\0".as_ptr()) as *const u8), ((b"handle_ipa_config_req\0".as_ptr()) as *const u8), (270 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Responsed QMI_IPA_CONFIG_RESP_V01\n\0".as_ptr()) as *const u8), ((b"handle_ipa_config_req\0".as_ptr()) as *const u8), (270 as i32));
            }
        }
    }
}

// source line 273
unsafe extern "C" fn ipa3_handle_modem_init_cmplt_req(mut qmi_handle: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut decoded_msg: *const core::ffi::c_void) {
    let mut cmplt_req: *mut ipa_init_modem_driver_cmplt_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_init_modem_driver_cmplt_req_msg_v01);
    let mut resp: ipa_init_modem_driver_cmplt_resp_msg_v01 = core::mem::zeroed::<ipa_init_modem_driver_cmplt_resp_msg_v01>();
    let mut rc: i32 = 0 as i32;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Received QMI_IPA_INIT_MODEM_DRIVER_CMPLT_REQ_V01\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_modem_init_cmplt_req\0".as_ptr()) as *const u8), (282 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Received QMI_IPA_INIT_MODEM_DRIVER_CMPLT_REQ_V01\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_modem_init_cmplt_req\0".as_ptr()) as *const u8), (282 as i32));
            }
        }
    }
    cmplt_req = ((decoded_msg) as *mut ipa_init_modem_driver_cmplt_req_msg_v01);
    if (!(ipa3_modem_init_cmplt)) {
        ipa3_modem_init_cmplt = ((1 as i32)) != 0;
        if ((((((*(ipa3_ctx)).apply_rg10_wa) as i32)) != 0) && (((((ipa3_qmi_modem_init_fin) as i32)) == ((1 as i32))))) {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d load uc related registers (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_modem_init_cmplt_req\0".as_ptr()) as *const u8), (290 as i32), ((ipa3_qmi_modem_init_fin) as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d load uc related registers (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_modem_init_cmplt_req\0".as_ptr()) as *const u8), (290 as i32), ((ipa3_qmi_modem_init_fin) as i32));
                    }
                }
            }
            ipa3_uc_load_notify();
        }
    }
    memset((((((&raw mut (resp))) as *mut ipa_init_modem_driver_cmplt_resp_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    ((resp).resp).result = (0 as u16);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d qmi_snd_rsp: result %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_modem_init_cmplt_req\0".as_ptr()) as *const u8), (299 as i32), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d qmi_snd_rsp: result %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_modem_init_cmplt_req\0".as_ptr()) as *const u8), (299 as i32), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32));
            }
        }
    }
    rc = ((qmi_send_response(qmi_handle, sq, txn, (53 as i32), (((7 as i32)) as u64), (((((&raw mut (ipa3_init_modem_driver_cmplt_resp_msg_data_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (resp))) as *mut ipa_init_modem_driver_cmplt_resp_msg_v01)) as *const core::ffi::c_void))) as i32);
    if ((rc) < ((0 as i32))) {
        { {
}
_printk(((b"\x013ipa-wan %s:%d QMI_IPA_INIT_MODEM_DRIVER_CMPLT_RESP_V01 failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_modem_init_cmplt_req\0".as_ptr()) as *const u8), (308 as i32)) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d QMI_IPA_INIT_MODEM_DRIVER_CMPLT_RESP_V01 failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_modem_init_cmplt_req\0".as_ptr()) as *const u8), (308 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI_IPA_INIT_MODEM_DRIVER_CMPLT_RESP_V01 failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_modem_init_cmplt_req\0".as_ptr()) as *const u8), (308 as i32));
            }
        }
    } else {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Sent QMI_IPA_INIT_MODEM_DRIVER_CMPLT_RESP_V01\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_modem_init_cmplt_req\0".as_ptr()) as *const u8), (310 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Sent QMI_IPA_INIT_MODEM_DRIVER_CMPLT_RESP_V01\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_modem_init_cmplt_req\0".as_ptr()) as *const u8), (310 as i32));
            }
        }
    }
}

// source line 313
unsafe extern "C" fn ipa3_handle_mhi_alloc_channel_req(mut qmi_handle: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut decoded_msg: *const core::ffi::c_void) {
    let mut ch_alloc_req: *mut ipa_mhi_alloc_channel_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_mhi_alloc_channel_req_msg_v01);
    let mut resp: *mut ipa_mhi_alloc_channel_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_mhi_alloc_channel_resp_msg_v01);
    let mut rc: i32 = 0 as i32;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Received QMI_IPA_MHI_ALLOC_CHANNEL_REQ_V01\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_alloc_channel_req\0".as_ptr()) as *const u8), (322 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Received QMI_IPA_MHI_ALLOC_CHANNEL_REQ_V01\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_alloc_channel_req\0".as_ptr()) as *const u8), (322 as i32));
            }
        }
    }
    ch_alloc_req = ((decoded_msg) as *mut ipa_mhi_alloc_channel_req_msg_v01);
    resp = imp_handle_allocate_channel_req(ch_alloc_req);
    if (!(!(resp).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d imp handle allocate channel req fails\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_alloc_channel_req\0".as_ptr()) as *const u8), (327 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d imp handle allocate channel req fails\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_alloc_channel_req\0".as_ptr()) as *const u8), (327 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d imp handle allocate channel req fails\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_alloc_channel_req\0".as_ptr()) as *const u8), (327 as i32));
                }
            }
        }
        return;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d qmi_snd_rsp: result %d, err %d, arr_vald: %d, arr_len %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_alloc_channel_req\0".as_ptr()) as *const u8), (333 as i32), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32), (((*(resp)).alloc_resp_arr_valid) as i32), (*(resp)).alloc_resp_arr_len);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d qmi_snd_rsp: result %d, err %d, arr_vald: %d, arr_len %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_alloc_channel_req\0".as_ptr()) as *const u8), (333 as i32), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32), (((*(resp)).alloc_resp_arr_valid) as i32), (*(resp)).alloc_resp_arr_len);
            }
        }
    }
    rc = ((qmi_send_response(qmi_handle, sq, txn, (61 as i32), (((23 as i32)) as u64), (((((&raw mut (ipa_mhi_alloc_channel_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *const core::ffi::c_void))) as i32);
    if ((rc) < ((0 as i32))) {
        { {
}
_printk(((b"\x013ipa-wan %s:%d QMI_IPA_MHI_ALLOC_CHANNEL_RESP_V01 failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_alloc_channel_req\0".as_ptr()) as *const u8), (341 as i32)) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d QMI_IPA_MHI_ALLOC_CHANNEL_RESP_V01 failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_alloc_channel_req\0".as_ptr()) as *const u8), (341 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI_IPA_MHI_ALLOC_CHANNEL_RESP_V01 failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_alloc_channel_req\0".as_ptr()) as *const u8), (341 as i32));
            }
        }
    } else {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Sent QMI_IPA_MHI_ALLOC_CHANNEL_RESP_V01\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_alloc_channel_req\0".as_ptr()) as *const u8), (343 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Sent QMI_IPA_MHI_ALLOC_CHANNEL_RESP_V01\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_alloc_channel_req\0".as_ptr()) as *const u8), (343 as i32));
            }
        }
    }
}

// source line 346
unsafe extern "C" fn ipa3_handle_mhi_vote_req(mut qmi_handle: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut decoded_msg: *const core::ffi::c_void) {
    let mut vote_req: *mut ipa_mhi_clk_vote_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_mhi_clk_vote_req_msg_v01);
    let mut resp: *mut ipa_mhi_clk_vote_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_mhi_clk_vote_resp_msg_v01);
    let mut resp2: ipa_mhi_clk_vote_resp_msg_v01 = core::mem::zeroed::<ipa_mhi_clk_vote_resp_msg_v01>();
    let mut rc: i32 = 0 as i32;
    let mut bw_mbps: u32 = (0 as u32);
    vote_req = ((decoded_msg) as *mut ipa_mhi_clk_vote_req_msg_v01);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Received QMI_IPA_MHI_CLK_VOTE_REQ_V01(%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_vote_req\0".as_ptr()) as *const u8), (358 as i32), (((*(vote_req)).mhi_vote) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Received QMI_IPA_MHI_CLK_VOTE_REQ_V01(%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_vote_req\0".as_ptr()) as *const u8), (358 as i32), (((*(vote_req)).mhi_vote) as i32));
            }
        }
    }
    memset((((((&raw mut (resp2))) as *mut ipa_mhi_clk_vote_resp_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    if ipa3_is_apq() {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Throughput(%d:%d) clk-rate(%d:%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_vote_req\0".as_ptr()) as *const u8), (368 as i32), (((*(vote_req)).tput_value_valid) as i32), (*(vote_req)).tput_value, (((*(vote_req)).clk_rate_valid) as i32), (*(vote_req)).clk_rate);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Throughput(%d:%d) clk-rate(%d:%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_vote_req\0".as_ptr()) as *const u8), (368 as i32), (((*(vote_req)).tput_value_valid) as i32), (*(vote_req)).tput_value, (((*(vote_req)).clk_rate_valid) as i32), (*(vote_req)).clk_rate);
                }
            }
        }
        if ((*(vote_req)).clk_rate_valid) != 0 {
            match (((*(vote_req)).clk_rate) as i128) {
                1 => '__kf_sw_1: {
                    bw_mbps = (0 as u32);
                    break '__kf_sw_1;
                },
                2 => '__kf_sw_1: {
                    bw_mbps = (((350 as i32)) as u32);
                    break '__kf_sw_1;
                },
                3 => '__kf_sw_1: {
                    bw_mbps = (((690 as i32)) as u32);
                    break '__kf_sw_1;
                },
                4 => '__kf_sw_1: {
                    bw_mbps = (((1200 as i32)) as u32);
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    {
                        { {
}
_printk(((b"\x013ipa-wan %s:%d Note supported clk_rate (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_vote_req\0".as_ptr()) as *const u8), (385 as i32), (*(vote_req)).clk_rate) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Note supported clk_rate (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_vote_req\0".as_ptr()) as *const u8), (385 as i32), (*(vote_req)).clk_rate);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Note supported clk_rate (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_vote_req\0".as_ptr()) as *const u8), (385 as i32), (*(vote_req)).clk_rate);
                            }
                        }
                    }
                    bw_mbps = (0 as u32);
                    ((resp2).resp).result = (((1 as i32)) as u16);
                    ((resp2).resp).error = (((94 as i32)) as u16);
                    break '__kf_sw_1;
                },
            }
            if (ipa3_vote_for_bus_bw((((&raw mut (bw_mbps))) as *mut u32))) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d Failed to vote BW (%u)\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_vote_req\0".as_ptr()) as *const u8), (393 as i32), bw_mbps) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Failed to vote BW (%u)\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_vote_req\0".as_ptr()) as *const u8), (393 as i32), bw_mbps);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Failed to vote BW (%u)\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_vote_req\0".as_ptr()) as *const u8), (393 as i32), bw_mbps);
                        }
                    }
                }
                ((resp2).resp).result = (((1 as i32)) as u16);
                ((resp2).resp).error = (((94 as i32)) as u16);
            }
            resp = (((&raw mut (resp2))) as *mut ipa_mhi_clk_vote_resp_msg_v01);
        } else {
            {
                { {
}
_printk(((b"\x013ipa-wan %s:%d clk_rate_valid is false\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_vote_req\0".as_ptr()) as *const u8), (400 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d clk_rate_valid is false\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_vote_req\0".as_ptr()) as *const u8), (400 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d clk_rate_valid is false\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_vote_req\0".as_ptr()) as *const u8), (400 as i32));
                    }
                }
            }
            return;
        }
    } else {
        resp = imp_handle_vote_req(((*(vote_req)).mhi_vote) != 0);
        if (!(!(resp).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa-wan %s:%d imp handle vote req fails\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_vote_req\0".as_ptr()) as *const u8), (406 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d imp handle vote req fails\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_vote_req\0".as_ptr()) as *const u8), (406 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d imp handle vote req fails\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_vote_req\0".as_ptr()) as *const u8), (406 as i32));
                    }
                }
            }
            return;
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d start sending QMI_IPA_MHI_CLK_VOTE_RESP_V01\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_vote_req\0".as_ptr()) as *const u8), (409 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d start sending QMI_IPA_MHI_CLK_VOTE_RESP_V01\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_vote_req\0".as_ptr()) as *const u8), (409 as i32));
                }
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d qmi_snd_rsp: result %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_vote_req\0".as_ptr()) as *const u8), (413 as i32), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d qmi_snd_rsp: result %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_vote_req\0".as_ptr()) as *const u8), (413 as i32), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
            }
        }
    }
    rc = ((qmi_send_response(qmi_handle, sq, txn, (59 as i32), (((7 as i32)) as u64), (((((&raw mut (ipa_mhi_clk_vote_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *const core::ffi::c_void))) as i32);
    if ((rc) < ((0 as i32))) {
        { {
}
_printk(((b"\x013ipa-wan %s:%d QMI_IPA_MHI_CLK_VOTE_RESP_V01 failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_vote_req\0".as_ptr()) as *const u8), (421 as i32)) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d QMI_IPA_MHI_CLK_VOTE_RESP_V01 failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_vote_req\0".as_ptr()) as *const u8), (421 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI_IPA_MHI_CLK_VOTE_RESP_V01 failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_vote_req\0".as_ptr()) as *const u8), (421 as i32));
            }
        }
    } else {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Finished senting QMI_IPA_MHI_CLK_VOTE_RESP_V01\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_vote_req\0".as_ptr()) as *const u8), (423 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Finished senting QMI_IPA_MHI_CLK_VOTE_RESP_V01\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_mhi_vote_req\0".as_ptr()) as *const u8), (423 as i32));
            }
        }
    }
}

// source line 426
unsafe extern "C" fn ipa3_qmi_msg_free_cb(mut buff: *mut core::ffi::c_void, mut len: u32, mut r#type: u32) {
    kfree(((buff) as *const core::ffi::c_void));
}

// source line 431
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_disable_move_nat_resp() {
    nat_move_qmi_disabled = ((1 as i32)) != 0;
}

// source line 436
unsafe extern "C" fn ipa3_handle_move_nat_req(mut qmi_handle: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut decoded_msg: *const core::ffi::c_void) {
    let mut move_req: *mut ipa_move_nat_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_move_nat_req_msg_v01);
    let mut req_data: *mut ipa_move_nat_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_move_nat_req_msg_v01);
    let mut resp: ipa_move_nat_resp_msg_v01 = core::mem::zeroed::<ipa_move_nat_resp_msg_v01>();
    let mut msg_meta: ipa_msg_meta = core::mem::zeroed::<ipa_msg_meta>();
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_send_resp: {
        move_req = ((decoded_msg) as *mut ipa_move_nat_req_msg_v01);
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Received IPA_MOVE_NAT_REQ_MSG_V01(%s)\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_move_nat_req\0".as_ptr()) as *const u8), (449 as i32), (if (((*(move_req)).nat_move_direction) == ((0 as u32))) { ((b"TO_DDR\0".as_ptr()) as *mut u8) } else { ((b"TO_SRAM\0".as_ptr()) as *mut u8) }));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Received IPA_MOVE_NAT_REQ_MSG_V01(%s)\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_move_nat_req\0".as_ptr()) as *const u8), (449 as i32), (if (((*(move_req)).nat_move_direction) == ((0 as u32))) { ((b"TO_DDR\0".as_ptr()) as *mut u8) } else { ((b"TO_SRAM\0".as_ptr()) as *mut u8) }));
                }
            }
        }
        memset((((((&raw mut (resp))) as *mut ipa_move_nat_resp_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (4u64));
        ((resp).resp).result = (0 as u16);
        req_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_move_nat_req_msg_v01);
        if (!(!(req_data).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa-wan %s:%d allocation failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_move_nat_req\0".as_ptr()) as *const u8), (457 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d allocation failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_move_nat_req\0".as_ptr()) as *const u8), (457 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d allocation failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_move_nat_req\0".as_ptr()) as *const u8), (457 as i32));
                    }
                }
            }
            ((resp).resp).result = (((1 as i32)) as u16);
            ((resp).resp).error = (((2 as i32)) as u16);
            break '__lbl_send_resp;
        }
        memset((((((&raw mut (msg_meta))) as *mut ipa_msg_meta)) as *mut core::ffi::c_void), (0 as i32), (4u64));
        (msg_meta).msg_type = (((51 as i32)) as u8);
        (msg_meta).msg_len = (((4u64)) as u16);
        (*(req_data)).nat_move_direction = (*(move_req)).nat_move_direction;
        nat_move_qmi_disabled = ((0 as i32)) != 0;
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        rc = ipa_send_msg((((&raw mut (msg_meta))) as *mut ipa_msg_meta), ((req_data) as *mut core::ffi::c_void), Some(ipa3_qmi_msg_free_cb));
        if (rc) != 0 {
            {
                { {
}
_printk(((b"\x013ipa-wan %s:%d ipa_send_msg failed: %d, notify Q6\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_move_nat_req\0".as_ptr()) as *const u8), (479 as i32), rc) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ipa_send_msg failed: %d, notify Q6\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_move_nat_req\0".as_ptr()) as *const u8), (479 as i32), rc);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ipa_send_msg failed: %d, notify Q6\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_move_nat_req\0".as_ptr()) as *const u8), (479 as i32), rc);
                    }
                }
            }
            ((resp).resp).result = (((1 as i32)) as u16);
        }
    } // label: send_resp
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d qmi_snd_rsp: result %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_move_nat_req\0".as_ptr()) as *const u8), (484 as i32), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d qmi_snd_rsp: result %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_move_nat_req\0".as_ptr()) as *const u8), (484 as i32), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32));
            }
        }
    }
    rc = ((qmi_send_response(qmi_handle, sq, txn, (70 as i32), (((7 as i32)) as u64), (((((&raw mut (ipa_move_nat_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (resp))) as *mut ipa_move_nat_resp_msg_v01)) as *const core::ffi::c_void))) as i32);
    if ((rc) < ((0 as i32))) {
        { {
}
_printk(((b"\x013ipa-wan %s:%d QMI_IPA_MOVE_NAT_RESP_V01 failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_move_nat_req\0".as_ptr()) as *const u8), (493 as i32)) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d QMI_IPA_MOVE_NAT_RESP_V01 failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_move_nat_req\0".as_ptr()) as *const u8), (493 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI_IPA_MOVE_NAT_RESP_V01 failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_move_nat_req\0".as_ptr()) as *const u8), (493 as i32));
            }
        }
    } else {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Finished sending QMI_IPA_MOVE_NAT_RESP_V01, res %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_move_nat_req\0".as_ptr()) as *const u8), (497 as i32), ((((resp).resp).result) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Finished sending QMI_IPA_MOVE_NAT_RESP_V01, res %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_move_nat_req\0".as_ptr()) as *const u8), (497 as i32), ((((resp).resp).result) as i32));
            }
        }
    }
}

// source line 500
unsafe extern "C" fn ipa3_a5_svc_disconnect_cb(mut qmi: *mut qmi_handle, mut node: u32, mut port: u32) {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Received QMI client disconnect\n\0".as_ptr()) as *const u8), ((b"ipa3_a5_svc_disconnect_cb\0".as_ptr()) as *const u8), (503 as i32));
            }
        }
    }
}

// source line 516
unsafe extern "C" fn ipa3_check_qmi_response(mut rc: i32, mut req_id: i32, mut result: i32, mut error: i32, mut resp_type: *mut u8) -> i32 {
    if ((rc) < ((0 as i32))) {
        if ((((rc) == (((110 as i32)).wrapping_neg()))) && (((((ipa3_rmnet_ctx).ipa_rmnet_ssr) as i32)) != 0)) {
            {
                { {
}
_printk(((b"\x013ipa-wan %s:%d Timeout for qmi request id %d\n\0".as_ptr()) as *const u8), ((b"ipa3_check_qmi_response\0".as_ptr()) as *const u8), (525 as i32), req_id) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Timeout for qmi request id %d\n\0".as_ptr()) as *const u8), ((b"ipa3_check_qmi_response\0".as_ptr()) as *const u8), (525 as i32), req_id);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Timeout for qmi request id %d\n\0".as_ptr()) as *const u8), ((b"ipa3_check_qmi_response\0".as_ptr()) as *const u8), (525 as i32), req_id);
                    }
                }
            }
            return rc;
        }
        if ((((((rc) == (((102 as i32)).wrapping_neg()))) || (((rc) == (((19 as i32)).wrapping_neg()))))) || (((rc) == (((104 as i32)).wrapping_neg())))) {
            {
                { {
}
_printk(((b"\x013ipa-wan %s:%d SSR while waiting for qmi request id %d\n\0".as_ptr()) as *const u8), ((b"ipa3_check_qmi_response\0".as_ptr()) as *const u8), (530 as i32), req_id) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d SSR while waiting for qmi request id %d\n\0".as_ptr()) as *const u8), ((b"ipa3_check_qmi_response\0".as_ptr()) as *const u8), (530 as i32), req_id);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d SSR while waiting for qmi request id %d\n\0".as_ptr()) as *const u8), ((b"ipa3_check_qmi_response\0".as_ptr()) as *const u8), (530 as i32), req_id);
                    }
                }
            }
            return rc;
        }
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Error sending qmi request id %d, rc = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_check_qmi_response\0".as_ptr()) as *const u8), (534 as i32), req_id, rc) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Error sending qmi request id %d, rc = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_check_qmi_response\0".as_ptr()) as *const u8), (534 as i32), req_id, rc);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Error sending qmi request id %d, rc = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_check_qmi_response\0".as_ptr()) as *const u8), (534 as i32), req_id, rc);
                }
            }
        }
        return rc;
    }
    if ((((result) != ((0 as i32)))) && (((((ipa3_rmnet_ctx).ipa_rmnet_ssr) as i32)) != 0)) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Got bad response %d from request id %d (error %d)\n\0".as_ptr()) as *const u8), ((b"ipa3_check_qmi_response\0".as_ptr()) as *const u8), (541 as i32), req_id, result, error) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Got bad response %d from request id %d (error %d)\n\0".as_ptr()) as *const u8), ((b"ipa3_check_qmi_response\0".as_ptr()) as *const u8), (541 as i32), req_id, result, error);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Got bad response %d from request id %d (error %d)\n\0".as_ptr()) as *const u8), ((b"ipa3_check_qmi_response\0".as_ptr()) as *const u8), (541 as i32), req_id, result, error);
                }
            }
        }
        return result;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Received %s successfully\n\0".as_ptr()) as *const u8), ((b"ipa3_check_qmi_response\0".as_ptr()) as *const u8), (544 as i32), resp_type);
            }
        }
    }
    return (0 as i32);
}

// source line 548
unsafe extern "C" fn ipa3_qmi_send_req_wait(mut client_handle: *mut qmi_handle, mut req_desc: *mut ipa_msg_desc, mut req: *mut core::ffi::c_void, mut resp_desc: *mut ipa_msg_desc, mut resp: *mut core::ffi::c_void, mut timeout_ms: u64) -> i32 {
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut ret: i32 = 0 as i32;
    mutex_lock((((&raw mut (ipa3_qmi_lock))) as *mut mutex));
    if (((!(!(client_handle).is_null()))) || (((client_handle) != (ipa_q6_clnt)))) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Q6 QMI client pointer already freed\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_req_wait\0".as_ptr()) as *const u8), (559 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Q6 QMI client pointer already freed\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_req_wait\0".as_ptr()) as *const u8), (559 as i32));
                    }
                }
            }
        }
        mutex_unlock((((&raw mut (ipa3_qmi_lock))) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    ret = qmi_txn_init(client_handle, (((&raw mut (txn))) as *mut qmi_txn), (((*(resp_desc)).ei_array) as *const qmi_elem_info), resp);
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d QMI txn init failed, ret= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_req_wait\0".as_ptr()) as *const u8), (567 as i32), ret) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d QMI txn init failed, ret= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_req_wait\0".as_ptr()) as *const u8), (567 as i32), ret);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI txn init failed, ret= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_req_wait\0".as_ptr()) as *const u8), (567 as i32), ret);
                }
            }
        }
        mutex_unlock((((&raw mut (ipa3_qmi_lock))) as *mut mutex));
        return ret;
    }
    ret = ((qmi_send_request(client_handle, (((&raw mut (*(ipa3_qmi_ctx)).server_sq)) as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (((*(req_desc)).msg_id) as i32), (((*(req_desc)).max_msg_len) as u64), (((*(req_desc)).ei_array) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
    if ((ret) < ((0 as i32))) {
        qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
        mutex_unlock((((&raw mut (ipa3_qmi_lock))) as *mut mutex));
        return ret;
    }
    ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), msecs_to_jiffies(((timeout_ms) as u32)));
    mutex_unlock((((&raw mut (ipa3_qmi_lock))) as *mut mutex));
    return ret;
}

// source line 593
unsafe extern "C" fn ipa3_qmi_init_modem_send_sync_msg() -> i32 {
    let mut req: ipa_init_modem_driver_req_msg_v01 = core::mem::zeroed::<ipa_init_modem_driver_req_msg_v01>();
    let mut resp: ipa_init_modem_driver_resp_msg_v01 = core::mem::zeroed::<ipa_init_modem_driver_resp_msg_v01>();
    let mut req_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut resp_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut rc: i32 = 0 as i32;
    let mut smem_restr_bytes: u16 = ipa3_get_smem_restr_bytes();
    let mut wan_cons_ep: i32 = 0 as i32;
    memset((((((&raw mut (req))) as *mut ipa_init_modem_driver_req_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (216u64));
    memset((((((&raw mut (resp))) as *mut ipa_init_modem_driver_resp_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (24u64));
    (req).platform_type_valid = (((1 as i32)) as u8);
    (req).platform_type = ((ipa_wan_platform) as i32);
    (req).hdr_tbl_info_valid = (((((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).modem_hdr_size) != ((0 as u32)))) as u8);
    ((req).hdr_tbl_info).modem_offset_start = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).modem_hdr_ofst).wrapping_add(((smem_restr_bytes) as u32)));
    ((req).hdr_tbl_info).modem_offset_end = (((((((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).modem_hdr_ofst).wrapping_add(((smem_restr_bytes) as u32)))).wrapping_add((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).modem_hdr_size))).wrapping_sub((((1 as i32)) as u32)));
    (req).v4_route_tbl_info_valid = (((1 as i32)) as u8);
    ((req).v4_route_tbl_info).route_tbl_start_addr = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v4_rt_nhash_ofst).wrapping_add(((smem_restr_bytes) as u32)));
    ((req).v4_route_tbl_info).num_indices = (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v4_modem_rt_index_hi;
    (req).v6_route_tbl_info_valid = (((1 as i32)) as u8);
    ((req).v6_route_tbl_info).route_tbl_start_addr = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v6_rt_nhash_ofst).wrapping_add(((smem_restr_bytes) as u32)));
    ((req).v6_route_tbl_info).num_indices = (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v6_modem_rt_index_hi;
    (req).v4_filter_tbl_start_addr_valid = (((1 as i32)) as u8);
    (req).v4_filter_tbl_start_addr = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v4_flt_nhash_ofst).wrapping_add(((smem_restr_bytes) as u32)));
    (req).v6_filter_tbl_start_addr_valid = (((1 as i32)) as u8);
    (req).v6_filter_tbl_start_addr = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v6_flt_nhash_ofst).wrapping_add(((smem_restr_bytes) as u32)));
    (req).modem_mem_info_valid = (((((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).modem_size) != ((0 as u32)))) as u8);
    ((req).modem_mem_info).block_start_addr = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).modem_ofst).wrapping_add(((smem_restr_bytes) as u32)));
    ((req).modem_mem_info).size = (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).modem_size;
    wan_cons_ep = ipa_get_ep_mapping((((35 as i32)) as u32));
    if ((wan_cons_ep) == (((1 as i32)).wrapping_neg())) {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d APPS_WAN_CONS is not valid\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (641 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d APPS_WAN_CONS is not valid\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (641 as i32));
                }
            }
        }
        (req).ctrl_comm_dest_end_pt_valid = (0 as u8);
        (req).ctrl_comm_dest_end_pt = (0 as u32);
    } else {
        (req).ctrl_comm_dest_end_pt_valid = (((1 as i32)) as u8);
        (req).ctrl_comm_dest_end_pt = ((ipa_get_ep_mapping((((35 as i32)) as u32))) as u32);
    }
    (req).hdr_proc_ctx_tbl_info_valid = (((((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).modem_hdr_proc_ctx_size) != ((0 as u32)))) as u8);
    ((req).hdr_proc_ctx_tbl_info).modem_offset_start = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).modem_hdr_proc_ctx_ofst).wrapping_add(((smem_restr_bytes) as u32)));
    ((req).hdr_proc_ctx_tbl_info).modem_offset_end = (((((((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).modem_hdr_proc_ctx_ofst).wrapping_add((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).modem_hdr_proc_ctx_size))).wrapping_add(((smem_restr_bytes) as u32)))).wrapping_sub((((1 as i32)) as u32)));
    (req).zip_tbl_info_valid = (((((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).modem_comp_decomp_size) != ((0 as u32)))) as u8);
    ((req).zip_tbl_info).modem_offset_start = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).modem_comp_decomp_size).wrapping_add(((smem_restr_bytes) as u32)));
    ((req).zip_tbl_info).modem_offset_end = (((((((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).modem_comp_decomp_ofst).wrapping_add((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).modem_comp_decomp_size))).wrapping_add(((smem_restr_bytes) as u32)))).wrapping_sub((((1 as i32)) as u32)));
    if (!(ipa3_ctx_get_flag((((3 as i32)) as u32)))) {
        (req).v4_hash_route_tbl_info_valid = (((1 as i32)) as u8);
        ((req).v4_hash_route_tbl_info).route_tbl_start_addr = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v4_rt_hash_ofst).wrapping_add(((smem_restr_bytes) as u32)));
        ((req).v4_hash_route_tbl_info).num_indices = (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v4_modem_rt_index_hi;
        (req).v6_hash_route_tbl_info_valid = (((1 as i32)) as u8);
        ((req).v6_hash_route_tbl_info).route_tbl_start_addr = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v6_rt_hash_ofst).wrapping_add(((smem_restr_bytes) as u32)));
        ((req).v6_hash_route_tbl_info).num_indices = (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v6_modem_rt_index_hi;
        (req).v4_hash_filter_tbl_start_addr_valid = (((1 as i32)) as u8);
        (req).v4_hash_filter_tbl_start_addr = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v4_flt_hash_ofst).wrapping_add(((smem_restr_bytes) as u32)));
        (req).v6_hash_filter_tbl_start_addr_valid = (((1 as i32)) as u8);
        (req).v6_hash_filter_tbl_start_addr = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v6_flt_hash_ofst).wrapping_add(((smem_restr_bytes) as u32)));
    }
    (req).hw_stats_quota_base_addr_valid = (((1 as i32)) as u8);
    (req).hw_stats_quota_base_addr = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_quota_q6_ofst).wrapping_add(((smem_restr_bytes) as u32)));
    (req).hw_stats_quota_size_valid = (((1 as i32)) as u8);
    (req).hw_stats_quota_size = (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_quota_q6_size;
    (req).hw_drop_stats_base_addr_valid = (((1 as i32)) as u8);
    (req).hw_drop_stats_base_addr = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_drop_ofst).wrapping_add(((smem_restr_bytes) as u32)));
    (req).hw_drop_stats_table_size_valid = (((1 as i32)) as u8);
    (req).hw_drop_stats_table_size = (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_drop_size;
    if (((*(ipa3_ctx)).platform_type) != ((((2 as i32)) as u32))) {
        (req).per_stats_smem_info_valid = (((1 as i32)) as u8);
        ((req).per_stats_smem_info).size = (((2048 as i32)) as u32);
        ((req).per_stats_smem_info).block_start_addr = (((*(ipa3_ctx)).per_stats_smem_pa) as u32);
    }
    if (!((ipa3_uc_loaded_check()) != 0)) {
        (req).is_ssr_bootup_valid = (0 as u8);
        (req).is_ssr_bootup = (0 as u8);
    } else {
        (req).is_ssr_bootup_valid = (((1 as i32)) as u8);
        (req).is_ssr_bootup = (((1 as i32)) as u8);
    }
    (req).hw_fiter_stats_info_valid = (((1 as i32)) as u8);
    ((req).hw_filter_stats_info).hw_filter_stats_start_addr = (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_fnr_ofst;
    ((req).hw_filter_stats_info).hw_filter_stats_size = (((1088 as i32)) as u32);
    ((req).hw_filter_stats_info).hw_filter_stats_start_index = (((128 as i32)) as u8);
    ((req).hw_filter_stats_info).hw_filter_stats_end_index = (((195 as i32)) as u8);
    (req).smem_info_valid = (((1 as i32)) as u8);
    ((req).smem_info).size = (*(ipa3_ctx)).ipa_smem_size;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d hw_flt stats: hw_filter_start_address = %u\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (727 as i32), ((req).hw_filter_stats_info).hw_filter_stats_start_addr);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d hw_flt stats: hw_filter_start_address = %u\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (727 as i32), ((req).hw_filter_stats_info).hw_filter_stats_start_addr);
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d hw_flt stats: hw_filter_stats_size = %u\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (728 as i32), ((req).hw_filter_stats_info).hw_filter_stats_size);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d hw_flt stats: hw_filter_stats_size = %u\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (728 as i32), ((req).hw_filter_stats_info).hw_filter_stats_size);
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d hw_flt stats: hw_filter_stats_start_index  = %u\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (729 as i32), ((((req).hw_filter_stats_info).hw_filter_stats_start_index) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d hw_flt stats: hw_filter_stats_start_index  = %u\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (729 as i32), ((((req).hw_filter_stats_info).hw_filter_stats_start_index) as i32));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d platform_type %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (730 as i32), (req).platform_type);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d platform_type %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (730 as i32), (req).platform_type);
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d hdr_tbl_info.modem_offset_start %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (732 as i32), ((req).hdr_tbl_info).modem_offset_start);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d hdr_tbl_info.modem_offset_start %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (732 as i32), ((req).hdr_tbl_info).modem_offset_start);
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d hdr_tbl_info.modem_offset_end %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (734 as i32), ((req).hdr_tbl_info).modem_offset_end);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d hdr_tbl_info.modem_offset_end %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (734 as i32), ((req).hdr_tbl_info).modem_offset_end);
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d v4_route_tbl_info.route_tbl_start_addr %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (736 as i32), ((req).v4_route_tbl_info).route_tbl_start_addr);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d v4_route_tbl_info.route_tbl_start_addr %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (736 as i32), ((req).v4_route_tbl_info).route_tbl_start_addr);
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d v4_route_tbl_info.num_indices %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (738 as i32), ((req).v4_route_tbl_info).num_indices);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d v4_route_tbl_info.num_indices %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (738 as i32), ((req).v4_route_tbl_info).num_indices);
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d v6_route_tbl_info.route_tbl_start_addr %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (740 as i32), ((req).v6_route_tbl_info).route_tbl_start_addr);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d v6_route_tbl_info.route_tbl_start_addr %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (740 as i32), ((req).v6_route_tbl_info).route_tbl_start_addr);
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d v6_route_tbl_info.num_indices %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (742 as i32), ((req).v6_route_tbl_info).num_indices);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d v6_route_tbl_info.num_indices %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (742 as i32), ((req).v6_route_tbl_info).num_indices);
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d v4_filter_tbl_start_addr %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (744 as i32), (req).v4_filter_tbl_start_addr);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d v4_filter_tbl_start_addr %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (744 as i32), (req).v4_filter_tbl_start_addr);
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d v6_filter_tbl_start_addr %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (746 as i32), (req).v6_filter_tbl_start_addr);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d v6_filter_tbl_start_addr %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (746 as i32), (req).v6_filter_tbl_start_addr);
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d modem_mem_info.block_start_addr %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (748 as i32), ((req).modem_mem_info).block_start_addr);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d modem_mem_info.block_start_addr %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (748 as i32), ((req).modem_mem_info).block_start_addr);
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d modem_mem_info.size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (750 as i32), ((req).modem_mem_info).size);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d modem_mem_info.size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (750 as i32), ((req).modem_mem_info).size);
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ctrl_comm_dest_end_pt %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (752 as i32), (req).ctrl_comm_dest_end_pt);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ctrl_comm_dest_end_pt %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (752 as i32), (req).ctrl_comm_dest_end_pt);
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d is_ssr_bootup %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (754 as i32), (((req).is_ssr_bootup) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d is_ssr_bootup %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (754 as i32), (((req).is_ssr_bootup) as i32));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d v4_hash_route_tbl_info.route_tbl_start_addr %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (756 as i32), ((req).v4_hash_route_tbl_info).route_tbl_start_addr);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d v4_hash_route_tbl_info.route_tbl_start_addr %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (756 as i32), ((req).v4_hash_route_tbl_info).route_tbl_start_addr);
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d v4_hash_route_tbl_info.num_indices %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (758 as i32), ((req).v4_hash_route_tbl_info).num_indices);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d v4_hash_route_tbl_info.num_indices %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (758 as i32), ((req).v4_hash_route_tbl_info).num_indices);
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d v6_hash_route_tbl_info.route_tbl_start_addr %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (760 as i32), ((req).v6_hash_route_tbl_info).route_tbl_start_addr);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d v6_hash_route_tbl_info.route_tbl_start_addr %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (760 as i32), ((req).v6_hash_route_tbl_info).route_tbl_start_addr);
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d v6_hash_route_tbl_info.num_indices %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (762 as i32), ((req).v6_hash_route_tbl_info).num_indices);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d v6_hash_route_tbl_info.num_indices %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (762 as i32), ((req).v6_hash_route_tbl_info).num_indices);
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d v4_hash_filter_tbl_start_addr %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (764 as i32), (req).v4_hash_filter_tbl_start_addr);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d v4_hash_filter_tbl_start_addr %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (764 as i32), (req).v4_hash_filter_tbl_start_addr);
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d v6_hash_filter_tbl_start_addr %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (766 as i32), (req).v6_hash_filter_tbl_start_addr);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d v6_hash_filter_tbl_start_addr %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (766 as i32), (req).v6_hash_filter_tbl_start_addr);
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ipa_smem_info.size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (768 as i32), ((req).smem_info).size);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ipa_smem_info.size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (768 as i32), ((req).smem_info).size);
            }
        }
    }
    (req_desc).max_msg_len = (197 as i32);
    (req_desc).msg_id = (((33 as i32)) as u16);
    (req_desc).ei_array = (((&raw mut (ipa3_init_modem_driver_req_msg_data_v01_ei))) as *mut qmi_elem_info);
    (resp_desc).max_msg_len = (25 as i32);
    (resp_desc).msg_id = (((33 as i32)) as u16);
    (resp_desc).ei_array = (((&raw mut (ipa3_init_modem_driver_resp_msg_data_v01_ei))) as *mut qmi_elem_info);
    { {
}
_printk(((b"\x016Sending QMI_IPA_INIT_MODEM_DRIVER_REQ_V01\n\0".as_ptr()) as *const u8)) };
    if core::hint::unlikely((!(!(ipa_q6_clnt).is_null()))) {
        return ((110 as i32)).wrapping_neg();
    }
    rc = ipa3_qmi_send_req_wait(ipa_q6_clnt, (((&raw mut (req_desc))) as *mut ipa_msg_desc), (((((&raw mut (req))) as *mut ipa_init_modem_driver_req_msg_v01)) as *mut core::ffi::c_void), (((&raw mut (resp_desc))) as *mut ipa_msg_desc), (((((&raw mut (resp))) as *mut ipa_init_modem_driver_resp_msg_v01)) as *mut core::ffi::c_void), (((10000 as i32)) as u64));
    if ((rc) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (789 as i32), (33 as i32), rc) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (789 as i32), (33 as i32), rc);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_init_modem_send_sync_msg\0".as_ptr()) as *const u8), (789 as i32), (33 as i32), rc);
                }
            }
        }
        return rc;
    }
    { {
}
_printk(((b"\x016QMI_IPA_INIT_MODEM_DRIVER_REQ_V01 response received\n\0".as_ptr()) as *const u8)) };
    return ipa3_check_qmi_response(rc, (33 as i32), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32), ((b"ipa_init_modem_driver_resp_msg_v01\0".as_ptr()) as *mut u8));
}

// source line 800
unsafe extern "C" fn ipa3_qmi_filter_request_ex_calc_length(mut req: *mut ipa_install_fltr_rule_req_ex_msg_v01) -> i32 {
    let mut len: i32 = (0 as i32);
    { let __old = len; let __nv = __old.wrapping_add((((1336 as u64)) as i32)); len = __nv; __nv };
    if ((((((*(req)).filter_spec_ex_list_valid) as i32)) != 0) && ((((*(req)).filter_spec_ex_list_len) > ((0 as u32))))) {
        { let __old = len; let __nv = __old.wrapping_add((((((216u64)).wrapping_mul((((*(req)).filter_spec_ex_list_len) as u64)))) as i32)); len = __nv; __nv };
    }
    if ((((((*(req)).xlat_filter_indices_list_valid) as i32)) != 0) && ((((*(req)).xlat_filter_indices_list_len) > ((0 as u32))))) {
        { let __old = len; let __nv = __old.wrapping_add((((((4u64)).wrapping_mul((((*(req)).xlat_filter_indices_list_len) as u64)))) as i32)); len = __nv; __nv };
    }
    if ((((((*(req)).filter_spec_ex2_list_valid) as i32)) != 0) && ((((*(req)).filter_spec_ex2_list_len) > ((0 as u32))))) {
        { let __old = len; let __nv = __old.wrapping_add((((((216u64)).wrapping_mul((((*(req)).filter_spec_ex2_list_len) as u64)))) as i32)); len = __nv; __nv };
    }
    if ((((((*(req)).ul_firewall_indices_list_valid) as i32)) != 0) && ((((*(req)).ul_firewall_indices_list_len) > ((0 as u32))))) {
        { let __old = len; let __nv = __old.wrapping_add((((((4u64)).wrapping_mul((((*(req)).ul_firewall_indices_list_len) as u64)))) as i32)); len = __nv; __nv };
    }
    return len;
}

// source line 839
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_qmi_filter_request_ex_send(mut req: *mut ipa_install_fltr_rule_req_ex_msg_v01) -> i32 {
    let mut resp: ipa_install_fltr_rule_resp_ex_msg_v01 = core::mem::zeroed::<ipa_install_fltr_rule_resp_ex_msg_v01>();
    let mut req_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut resp_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    static mut cache_filter_max_flag: bool = ((0 as i32)) != 0;
    if (((((!(ipa3_qmi_indication_fin))) || ((!(ipa3_qmi_modem_init_fin))))) || ((!(!(ipa_q6_clnt).is_null())))) {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d modem QMI haven't up yet\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_request_ex_send\0".as_ptr()) as *const u8), (852 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d modem QMI haven't up yet\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_request_ex_send\0".as_ptr()) as *const u8), (852 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(req)).filter_spec_ex_list_len) == ((0 as u32))) {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPACM pass zero rules to Q6\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_request_ex_send\0".as_ptr()) as *const u8), (858 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPACM pass zero rules to Q6\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_request_ex_send\0".as_ptr()) as *const u8), (858 as i32));
                }
            }
        }
    } else {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPACM pass %u rule to Q6\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_request_ex_send\0".as_ptr()) as *const u8), (861 as i32), (*(req)).filter_spec_ex_list_len);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPACM pass %u rule to Q6\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_request_ex_send\0".as_ptr()) as *const u8), (861 as i32), (*(req)).filter_spec_ex_list_len);
                }
            }
        }
    }
    if ((((((*(req)).filter_spec_ex_list_valid) as i32)) != 0) && ((((*(req)).filter_spec_ex_list_len) > ((((128 as i32)) as u32))))) {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPACM pass the number of filtering rules exceed limit\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_request_ex_send\0".as_ptr()) as *const u8), (866 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPACM pass the number of filtering rules exceed limit\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_request_ex_send\0".as_ptr()) as *const u8), (866 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    } else {
        if (((((*(req)).source_pipe_index_valid) as i32)) != ((0 as i32))) {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPACM passes source_pipe_index_valid not zero 0 !=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_request_ex_send\0".as_ptr()) as *const u8), (871 as i32), (((*(req)).source_pipe_index_valid) as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPACM passes source_pipe_index_valid not zero 0 !=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_request_ex_send\0".as_ptr()) as *const u8), (871 as i32), (((*(req)).source_pipe_index_valid) as i32));
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    if ((((((*(req)).xlat_filter_indices_list_valid) as i32)) != 0) && ((((*(req)).xlat_filter_indices_list_len) > ((((128 as i32)) as u32))))) {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPACM pass the number of filtering rules exceed limit\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_request_ex_send\0".as_ptr()) as *const u8), (878 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPACM pass the number of filtering rules exceed limit\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_request_ex_send\0".as_ptr()) as *const u8), (878 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((*(req)).filter_spec_ex2_list_valid) as i32)) != 0) && ((((*(req)).filter_spec_ex2_list_len) > ((((64 as i32)) as u32))))) {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPACM pass the number of filtering rules exceed limit\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_request_ex_send\0".as_ptr()) as *const u8), (884 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPACM pass the number of filtering rules exceed limit\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_request_ex_send\0".as_ptr()) as *const u8), (884 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((*(req)).ul_firewall_indices_list_valid) as i32)) != 0) && ((((*(req)).ul_firewall_indices_list_len) > ((((64 as i32)) as u32))))) {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPACM pass the number of filtering rules exceed limit\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_request_ex_send\0".as_ptr()) as *const u8), (890 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPACM pass the number of filtering rules exceed limit\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_request_ex_send\0".as_ptr()) as *const u8), (890 as i32));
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
            if !(((((i) as u32)) < ((*(req)).filter_spec_ex_list_len))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (*(req)).filter_spec_ex_list)) as *mut ipa_filter_spec_ex_type_v01)).wrapping_offset((i) as isize))).ip_type) != ((1 as i32)))) && (((((*((((&raw mut (*(req)).filter_spec_ex_list)) as *mut ipa_filter_spec_ex_type_v01)).wrapping_offset((i) as isize))).ip_type) != ((2 as i32))))) {
                return ((22 as i32)).wrapping_neg();
            }
            if ((((((*((((&raw mut (*(req)).filter_spec_ex_list)) as *mut ipa_filter_spec_ex_type_v01)).wrapping_offset((i) as isize))).is_mux_id_valid) as i32)) == ((0 as i32))) {
                return ((22 as i32)).wrapping_neg();
            }
            if ((((((*((((&raw mut (*(req)).filter_spec_ex_list)) as *mut ipa_filter_spec_ex_type_v01)).wrapping_offset((i) as isize))).filter_action) <= ((0 as i32)))) || (((((*((((&raw mut (*(req)).filter_spec_ex_list)) as *mut ipa_filter_spec_ex_type_v01)).wrapping_offset((i) as isize))).filter_action) > ((4 as i32))))) {
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    mutex_lock((((&raw mut (ipa3_qmi_lock))) as *mut mutex));
    if ((ipa3_qmi_ctx) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_qmi_context))) {
        if ((((cache_filter_max_flag) as i32)) != ((1 as i32))) {
            (*((((&raw mut (*(ipa3_qmi_ctx)).ipa_install_fltr_rule_req_ex_msg_cache_ptr)) as *mut *mut ipa_install_fltr_rule_req_ex_msg_v01)).wrapping_offset(((*(ipa3_qmi_ctx)).num_ipa_install_fltr_rule_req_ex_msg) as isize)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vmalloc_noprof((42296u64));
    {
    }
} else {
    _res = vmalloc_noprof((42296u64));
}
_res } }) as *mut ipa_install_fltr_rule_req_ex_msg_v01);
        }
        if (((*((((&raw mut (*(ipa3_qmi_ctx)).ipa_install_fltr_rule_req_ex_msg_cache_ptr)) as *mut *mut ipa_install_fltr_rule_req_ex_msg_v01)).wrapping_offset(((*(ipa3_qmi_ctx)).num_ipa_install_fltr_rule_req_ex_msg) as isize))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_install_fltr_rule_req_ex_msg_v01))) {
            {
                { {
}
_printk(((b"\x013ipa-wan %s:%d  Memory Allocation  failed \n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_request_ex_send\0".as_ptr()) as *const u8), (919 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d  Memory Allocation  failed \n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_request_ex_send\0".as_ptr()) as *const u8), (919 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d  Memory Allocation  failed \n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_request_ex_send\0".as_ptr()) as *const u8), (919 as i32));
                    }
                }
            }
        } else {
            memcpy((((*((((&raw mut (*(ipa3_qmi_ctx)).ipa_install_fltr_rule_req_ex_msg_cache_ptr)) as *mut *mut ipa_install_fltr_rule_req_ex_msg_v01)).wrapping_offset(((*(ipa3_qmi_ctx)).num_ipa_install_fltr_rule_req_ex_msg) as isize))) as *mut core::ffi::c_void), ((req) as *const core::ffi::c_void), (42296u64));
            { let __lp = ((&raw mut (*(ipa3_qmi_ctx)).num_ipa_install_fltr_rule_req_ex_msg)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        if (((*(ipa3_qmi_ctx)).num_ipa_install_fltr_rule_req_ex_msg) == ((10 as i32))) {
            cache_filter_max_flag = ((1 as i32)) != 0;
        }
        { let __lp = ((&raw mut (*(ipa3_qmi_ctx)).num_ipa_install_fltr_rule_req_ex_msg)) as *mut i32; let __old = *__lp; let __nv = { let __b: i32 = (10 as i32); if __b == 0 || (__old == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __old % __b }; *__lp = __nv; __nv };
    }
    mutex_unlock((((&raw mut (ipa3_qmi_lock))) as *mut mutex));
    (req_desc).max_msg_len = ipa3_qmi_filter_request_ex_calc_length(req);
    if (((req_desc).max_msg_len) < ((0 as i32))) {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d QMI send request length = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_request_ex_send\0".as_ptr()) as *const u8), (937 as i32), (req_desc).max_msg_len);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI send request length = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_request_ex_send\0".as_ptr()) as *const u8), (937 as i32), (req_desc).max_msg_len);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    } else {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d QMI send request length = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_request_ex_send\0".as_ptr()) as *const u8), (941 as i32), (req_desc).max_msg_len);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI send request length = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_request_ex_send\0".as_ptr()) as *const u8), (941 as i32), (req_desc).max_msg_len);
                }
            }
        }
    }
    (req_desc).msg_id = (((55 as i32)) as u16);
    (req_desc).ei_array = (((&raw mut (ipa3_install_fltr_rule_req_ex_msg_data_v01_ei))) as *mut qmi_elem_info);
    memset((((((&raw mut (resp))) as *mut ipa_install_fltr_rule_resp_ex_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (524u64));
    (resp_desc).max_msg_len = (523 as i32);
    (resp_desc).msg_id = (((55 as i32)) as u16);
    (resp_desc).ei_array = (((&raw mut (ipa3_install_fltr_rule_resp_ex_msg_data_v01_ei))) as *mut qmi_elem_info);
    rc = ipa3_qmi_send_req_wait(ipa_q6_clnt, (((&raw mut (req_desc))) as *mut ipa_msg_desc), ((req) as *mut core::ffi::c_void), (((&raw mut (resp_desc))) as *mut ipa_msg_desc), (((((&raw mut (resp))) as *mut ipa_install_fltr_rule_resp_ex_msg_v01)) as *mut core::ffi::c_void), (((10000 as i32)) as u64));
    if ((rc) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_request_ex_send\0".as_ptr()) as *const u8), (961 as i32), (55 as i32), rc) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_request_ex_send\0".as_ptr()) as *const u8), (961 as i32), (55 as i32), rc);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_request_ex_send\0".as_ptr()) as *const u8), (961 as i32), (55 as i32), rc);
                }
            }
        }
        return rc;
    }
    return ipa3_check_qmi_response(rc, (55 as i32), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32), ((b"ipa_install_filter\0".as_ptr()) as *mut u8));
}

// source line 971
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_qmi_add_offload_request_send(mut req: *mut ipa_add_offload_connection_req_msg_v01) -> i32 {
    let mut resp: ipa_add_offload_connection_resp_msg_v01 = core::mem::zeroed::<ipa_add_offload_connection_resp_msg_v01>();
    let mut req_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut resp_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut id: u32 = 0 as u32;
    if (((!(ipa3_qmi_modem_init_fin))) || ((!(!(ipa_q6_clnt).is_null())))) {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d modem QMI haven't up yet\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_add_offload_request_send\0".as_ptr()) as *const u8), (983 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d modem QMI haven't up yet\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_add_offload_request_send\0".as_ptr()) as *const u8), (983 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(req)).filter_spec_ex2_list_len) < ((0 as u32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d IPACM pass invalid num of rules\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_add_offload_request_send\0".as_ptr()) as *const u8), (989 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPACM pass invalid num of rules\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_add_offload_request_send\0".as_ptr()) as *const u8), (989 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPACM pass invalid num of rules\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_add_offload_request_send\0".as_ptr()) as *const u8), (989 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    } else {
        if (((*(req)).filter_spec_ex2_list_len) == ((0 as u32))) {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPACM pass zero rules to Q6\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_add_offload_request_send\0".as_ptr()) as *const u8), (992 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPACM pass zero rules to Q6\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_add_offload_request_send\0".as_ptr()) as *const u8), (992 as i32));
                    }
                }
            }
        } else {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPACM pass %u rules to Q6\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_add_offload_request_send\0".as_ptr()) as *const u8), (995 as i32), (*(req)).filter_spec_ex2_list_len);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPACM pass %u rules to Q6\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_add_offload_request_send\0".as_ptr()) as *const u8), (995 as i32), (*(req)).filter_spec_ex2_list_len);
                    }
                }
            }
        }
    }
    if (((((*(ipa3_qmi_ctx)).num_ipa_offload_connection) < ((0 as i32)))) || ((((*(req)).filter_spec_ex2_list_len) >= ((((((64 as i32)).wrapping_sub((*(ipa3_qmi_ctx)).num_ipa_offload_connection))) as u32))))) {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d cur(%d), req(%d), exceed limit (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_add_offload_request_send\0".as_ptr()) as *const u8), (1007 as i32), (*(ipa3_qmi_ctx)).num_ipa_offload_connection, (*(req)).filter_spec_ex2_list_len, (64 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d cur(%d), req(%d), exceed limit (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_add_offload_request_send\0".as_ptr()) as *const u8), (1007 as i32), (*(ipa3_qmi_ctx)).num_ipa_offload_connection, (*(req)).filter_spec_ex2_list_len, (64 as i32));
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
            if !(((((i) as u32)) < ((*(req)).filter_spec_ex2_list_len))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (*(req)).filter_spec_ex2_list)) as *mut ipa_filter_spec_ex2_type_v01)).wrapping_offset((i) as isize))).ip_type) != ((1 as i32)))) && (((((*((((&raw mut (*(req)).filter_spec_ex2_list)) as *mut ipa_filter_spec_ex2_type_v01)).wrapping_offset((i) as isize))).ip_type) != ((2 as i32))))) {
                return ((22 as i32)).wrapping_neg();
            }
            if ((((((*((((&raw mut (*(req)).filter_spec_ex2_list)) as *mut ipa_filter_spec_ex2_type_v01)).wrapping_offset((i) as isize))).is_mux_id_valid) as i32)) == ((0 as i32))) {
                return ((22 as i32)).wrapping_neg();
            }
            if ((((((*((((&raw mut (*(req)).filter_spec_ex2_list)) as *mut ipa_filter_spec_ex2_type_v01)).wrapping_offset((i) as isize))).filter_action) <= ((0 as i32)))) || (((((*((((&raw mut (*(req)).filter_spec_ex2_list)) as *mut ipa_filter_spec_ex2_type_v01)).wrapping_offset((i) as isize))).filter_action) > ((4 as i32))))) {
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    (req_desc).max_msg_len = (11361 as i32);
    (req_desc).msg_id = (((65 as i32)) as u16);
    (req_desc).ei_array = (((&raw mut (ipa_add_offload_connection_req_msg_v01_ei))) as *mut qmi_elem_info);
    memset((((((&raw mut (resp))) as *mut ipa_add_offload_connection_resp_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (524u64));
    (resp_desc).max_msg_len = (523 as i32);
    (resp_desc).msg_id = (((65 as i32)) as u16);
    (resp_desc).ei_array = (((&raw mut (ipa_add_offload_connection_resp_msg_v01_ei))) as *mut qmi_elem_info);
    rc = ipa3_qmi_send_req_wait(ipa_q6_clnt, (((&raw mut (req_desc))) as *mut ipa_msg_desc), ((req) as *mut core::ffi::c_void), (((&raw mut (resp_desc))) as *mut ipa_msg_desc), (((((&raw mut (resp))) as *mut ipa_add_offload_connection_resp_msg_v01)) as *mut core::ffi::c_void), (((10000 as i32)) as u64));
    if ((rc) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_add_offload_request_send\0".as_ptr()) as *const u8), (1046 as i32), (65 as i32), rc) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_add_offload_request_send\0".as_ptr()) as *const u8), (1046 as i32), (65 as i32), rc);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_add_offload_request_send\0".as_ptr()) as *const u8), (1046 as i32), (65 as i32), rc);
                }
            }
        }
        return rc;
    }
    rc = ipa3_check_qmi_response(rc, (65 as i32), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32), ((b"ipa_add_offload_connection\0".as_ptr()) as *mut u8));
    if (rc) != 0 {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d QMI get Response %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_add_offload_request_send\0".as_ptr()) as *const u8), (1057 as i32), (65 as i32), rc) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d QMI get Response %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_add_offload_request_send\0".as_ptr()) as *const u8), (1057 as i32), (65 as i32), rc);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI get Response %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_add_offload_request_send\0".as_ptr()) as *const u8), (1057 as i32), (65 as i32), rc);
                }
            }
        }
        return rc;
    }
    if (!(((resp).filter_handle_list_valid) != 0)) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d QMI resp invalid %d failed\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_add_offload_request_send\0".as_ptr()) as *const u8), (1064 as i32), (((resp).filter_handle_list_valid) as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d QMI resp invalid %d failed\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_add_offload_request_send\0".as_ptr()) as *const u8), (1064 as i32), (((resp).filter_handle_list_valid) as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI resp invalid %d failed\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_add_offload_request_send\0".as_ptr()) as *const u8), (1064 as i32), (((resp).filter_handle_list_valid) as i32));
                }
            }
        }
        return ((34 as i32)).wrapping_neg();
    }
    if (((resp).filter_handle_list_len) != ((*(req)).filter_spec_ex2_list_len)) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d QMI resp invalid size %d req %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_add_offload_request_send\0".as_ptr()) as *const u8), (1072 as i32), (resp).filter_handle_list_len, (*(req)).filter_spec_ex2_list_len) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d QMI resp invalid size %d req %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_add_offload_request_send\0".as_ptr()) as *const u8), (1072 as i32), (resp).filter_handle_list_len, (*(req)).filter_spec_ex2_list_len);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI resp invalid size %d req %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_add_offload_request_send\0".as_ptr()) as *const u8), (1072 as i32), (resp).filter_handle_list_len, (*(req)).filter_spec_ex2_list_len);
                }
            }
        }
        return ((34 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (ipa3_qmi_lock))) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(req)).filter_spec_ex2_list_len))) { break '__kf_loop_2; }
            id = ((*((((&raw mut (resp).filter_handle_list)) as *mut ipa_filter_rule_identifier_to_handle_map_v01)).wrapping_offset((i) as isize))).filter_spec_identifier;
            if ((((*((((&raw mut (*(req)).filter_spec_ex2_list)) as *mut ipa_filter_spec_ex2_type_v01)).wrapping_offset((i) as isize))).rule_id) != (id)) {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d QMI error (%d)st-(%d) rule-id (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_add_offload_request_send\0".as_ptr()) as *const u8), (1085 as i32), i, id, ((*((((&raw mut (*(req)).filter_spec_ex2_list)) as *mut ipa_filter_spec_ex2_type_v01)).wrapping_offset((i) as isize))).rule_id) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d QMI error (%d)st-(%d) rule-id (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_add_offload_request_send\0".as_ptr()) as *const u8), (1085 as i32), i, id, ((*((((&raw mut (*(req)).filter_spec_ex2_list)) as *mut ipa_filter_spec_ex2_type_v01)).wrapping_offset((i) as isize))).rule_id);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI error (%d)st-(%d) rule-id (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_add_offload_request_send\0".as_ptr()) as *const u8), (1085 as i32), i, id, ((*((((&raw mut (*(req)).filter_spec_ex2_list)) as *mut ipa_filter_spec_ex2_type_v01)).wrapping_offset((i) as isize))).rule_id);
                        }
                    }
                }
                mutex_unlock((((&raw mut (ipa3_qmi_lock))) as *mut mutex));
                return ((22 as i32)).wrapping_neg();
            }
            {
                j = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((64 as i32)))) { break '__kf_loop_3; }
                    if (!(((*((((&raw mut (*(ipa3_qmi_ctx)).ipa_offload_cache)) as *mut ipa_offload_connection_val)).wrapping_offset((j) as isize))).valid)) {
                        break '__kf_loop_3;
                    }
                }
            }
            if ((j) == ((64 as i32))) {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d can't find free spot for rule-id %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_add_offload_request_send\0".as_ptr()) as *const u8), (1097 as i32), id) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d can't find free spot for rule-id %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_add_offload_request_send\0".as_ptr()) as *const u8), (1097 as i32), id);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d can't find free spot for rule-id %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_add_offload_request_send\0".as_ptr()) as *const u8), (1097 as i32), id);
                        }
                    }
                }
                mutex_unlock((((&raw mut (ipa3_qmi_lock))) as *mut mutex));
                return ((22 as i32)).wrapping_neg();
            }
            ((*((((&raw mut (*(ipa3_qmi_ctx)).ipa_offload_cache)) as *mut ipa_offload_connection_val)).wrapping_offset((j) as isize))).rule_id = ((*((((&raw mut (resp).filter_handle_list)) as *mut ipa_filter_rule_identifier_to_handle_map_v01)).wrapping_offset((i) as isize))).filter_spec_identifier;
            ((*((((&raw mut (*(ipa3_qmi_ctx)).ipa_offload_cache)) as *mut ipa_offload_connection_val)).wrapping_offset((j) as isize))).rule_hdl = ((*((((&raw mut (resp).filter_handle_list)) as *mut ipa_filter_rule_identifier_to_handle_map_v01)).wrapping_offset((i) as isize))).filter_handle;
            ((*((((&raw mut (*(ipa3_qmi_ctx)).ipa_offload_cache)) as *mut ipa_offload_connection_val)).wrapping_offset((j) as isize))).valid = ((1 as i32)) != 0;
            ((*((((&raw mut (*(ipa3_qmi_ctx)).ipa_offload_cache)) as *mut ipa_offload_connection_val)).wrapping_offset((j) as isize))).ip_type = ((*((((&raw mut (*(req)).filter_spec_ex2_list)) as *mut ipa_filter_spec_ex2_type_v01)).wrapping_offset((i) as isize))).ip_type;
            { let __lp = ((&raw mut (*(ipa3_qmi_ctx)).num_ipa_offload_connection)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    }
    mutex_unlock((((&raw mut (ipa3_qmi_lock))) as *mut mutex));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Update cached conntrack entries (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_add_offload_request_send\0".as_ptr()) as *const u8), (1114 as i32), (*(ipa3_qmi_ctx)).num_ipa_offload_connection);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Update cached conntrack entries (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_add_offload_request_send\0".as_ptr()) as *const u8), (1114 as i32), (*(ipa3_qmi_ctx)).num_ipa_offload_connection);
            }
        }
    }
    return rc;
}

// source line 1119
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_qmi_rmv_offload_request_send(mut req: *mut ipa_remove_offload_connection_req_msg_v01) -> i32 {
    let mut resp: ipa_remove_offload_connection_resp_msg_v01 = core::mem::zeroed::<ipa_remove_offload_connection_resp_msg_v01>();
    let mut req_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut resp_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut id: u32 = 0 as u32;
    if (((!(ipa3_qmi_modem_init_fin))) || ((!(!(ipa_q6_clnt).is_null())))) {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d modem QMI haven't up yet\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_rmv_offload_request_send\0".as_ptr()) as *const u8), (1131 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d modem QMI haven't up yet\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_rmv_offload_request_send\0".as_ptr()) as *const u8), (1131 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(((*(req)).clean_all_rules_valid) != 0))) && ((((*(req)).filter_handle_list_len) == ((0 as u32))))) {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPACM deleted zero rules !\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_rmv_offload_request_send\0".as_ptr()) as *const u8), (1137 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPACM deleted zero rules !\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_rmv_offload_request_send\0".as_ptr()) as *const u8), (1137 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPACM pass (%d) rules handles to Q6, cur (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_rmv_offload_request_send\0".as_ptr()) as *const u8), (1143 as i32), (*(req)).filter_handle_list_len, (*(ipa3_qmi_ctx)).num_ipa_offload_connection);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPACM pass (%d) rules handles to Q6, cur (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_rmv_offload_request_send\0".as_ptr()) as *const u8), (1143 as i32), (*(req)).filter_handle_list_len, (*(ipa3_qmi_ctx)).num_ipa_offload_connection);
            }
        }
    }
    if (((*(req)).filter_handle_list_len) > ((((*(ipa3_qmi_ctx)).num_ipa_offload_connection) as u32))) {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d cur(%d), req_rmv(%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_rmv_offload_request_send\0".as_ptr()) as *const u8), (1151 as i32), (*(ipa3_qmi_ctx)).num_ipa_offload_connection, (*(req)).filter_handle_list_len);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d cur(%d), req_rmv(%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_rmv_offload_request_send\0".as_ptr()) as *const u8), (1151 as i32), (*(ipa3_qmi_ctx)).num_ipa_offload_connection, (*(req)).filter_handle_list_len);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (ipa3_qmi_lock))) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(req)).filter_handle_list_len))) { break '__kf_loop_1; }
            id = ((*((((&raw mut (*(req)).filter_handle_list)) as *mut ipa_filter_rule_identifier_to_handle_map_v01)).wrapping_offset((i) as isize))).filter_spec_identifier;
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((64 as i32)))) { break '__kf_loop_2; }
                    if (((((((*((((&raw mut (*(ipa3_qmi_ctx)).ipa_offload_cache)) as *mut ipa_offload_connection_val)).wrapping_offset((j) as isize))).valid) as i32)) != 0) && (((((*((((&raw mut (*(ipa3_qmi_ctx)).ipa_offload_cache)) as *mut ipa_offload_connection_val)).wrapping_offset((j) as isize))).rule_id) == (id)))) {
                        break '__kf_loop_2;
                    }
                }
            }
            if ((j) == ((64 as i32))) {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d can't find rule-id %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_rmv_offload_request_send\0".as_ptr()) as *const u8), (1168 as i32), id) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d can't find rule-id %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_rmv_offload_request_send\0".as_ptr()) as *const u8), (1168 as i32), id);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d can't find rule-id %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_rmv_offload_request_send\0".as_ptr()) as *const u8), (1168 as i32), id);
                        }
                    }
                }
                mutex_unlock((((&raw mut (ipa3_qmi_lock))) as *mut mutex));
                return ((22 as i32)).wrapping_neg();
            }
            ((*((((&raw mut (*(req)).filter_handle_list)) as *mut ipa_filter_rule_identifier_to_handle_map_v01)).wrapping_offset((i) as isize))).filter_handle = ((*((((&raw mut (*(ipa3_qmi_ctx)).ipa_offload_cache)) as *mut ipa_offload_connection_val)).wrapping_offset((j) as isize))).rule_hdl;
            ((*((((&raw mut (*(ipa3_qmi_ctx)).ipa_offload_cache)) as *mut ipa_offload_connection_val)).wrapping_offset((j) as isize))).valid = ((0 as i32)) != 0;
            { let __lp = ((&raw mut (*(ipa3_qmi_ctx)).num_ipa_offload_connection)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        }
    }
    mutex_unlock((((&raw mut (ipa3_qmi_lock))) as *mut mutex));
    (req_desc).max_msg_len = (520 as i32);
    (req_desc).msg_id = (((66 as i32)) as u16);
    (req_desc).ei_array = (((&raw mut (ipa_remove_offload_connection_req_msg_v01_ei))) as *mut qmi_elem_info);
    if ((*(req)).clean_all_rules) != 0 {
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((64 as i32)))) { break '__kf_loop_3; }
                if ((*((((&raw mut (*(ipa3_qmi_ctx)).ipa_offload_cache)) as *mut ipa_offload_connection_val)).wrapping_offset((i) as isize))).valid {
                    ((*((((&raw mut (*(ipa3_qmi_ctx)).ipa_offload_cache)) as *mut ipa_offload_connection_val)).wrapping_offset((i) as isize))).valid = ((0 as i32)) != 0;
                }
            }
        }
    }
    memset((((((&raw mut (resp))) as *mut ipa_remove_offload_connection_resp_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (6u64));
    (resp_desc).max_msg_len = (7 as i32);
    (resp_desc).msg_id = (((66 as i32)) as u16);
    (resp_desc).ei_array = (((&raw mut (ipa_remove_offload_connection_resp_msg_v01_ei))) as *mut qmi_elem_info);
    rc = ipa3_qmi_send_req_wait(ipa_q6_clnt, (((&raw mut (req_desc))) as *mut ipa_msg_desc), ((req) as *mut core::ffi::c_void), (((&raw mut (resp_desc))) as *mut ipa_msg_desc), (((((&raw mut (resp))) as *mut ipa_remove_offload_connection_resp_msg_v01)) as *mut core::ffi::c_void), (((10000 as i32)) as u64));
    if ((rc) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_rmv_offload_request_send\0".as_ptr()) as *const u8), (1210 as i32), (66 as i32), rc) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_rmv_offload_request_send\0".as_ptr()) as *const u8), (1210 as i32), (66 as i32), rc);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_rmv_offload_request_send\0".as_ptr()) as *const u8), (1210 as i32), (66 as i32), rc);
                }
            }
        }
        return rc;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d left cached conntrack entries (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_rmv_offload_request_send\0".as_ptr()) as *const u8), (1214 as i32), (*(ipa3_qmi_ctx)).num_ipa_offload_connection);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d left cached conntrack entries (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_rmv_offload_request_send\0".as_ptr()) as *const u8), (1214 as i32), (*(ipa3_qmi_ctx)).num_ipa_offload_connection);
            }
        }
    }
    return ipa3_check_qmi_response(rc, (66 as i32), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32), ((b"ipa_rmv_offload_connection\0".as_ptr()) as *mut u8));
}

// source line 1222
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_qmi_ul_filter_request_send(mut req: *mut ipa_configure_ul_firewall_rules_req_msg_v01) -> i32 {
    let mut resp: ipa_configure_ul_firewall_rules_resp_msg_v01 = core::mem::zeroed::<ipa_configure_ul_firewall_rules_resp_msg_v01>();
    let mut req_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut resp_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    static mut cache_max_flag: bool = ((0 as i32)) != 0;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPACM pass %u rules to Q6\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_ul_filter_request_send\0".as_ptr()) as *const u8), (1231 as i32), (*(req)).firewall_rules_list_len);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPACM pass %u rules to Q6\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_ul_filter_request_send\0".as_ptr()) as *const u8), (1231 as i32), (*(req)).firewall_rules_list_len);
            }
        }
    }
    mutex_lock((((&raw mut (ipa3_qmi_lock))) as *mut mutex));
    if ((ipa3_qmi_ctx) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_qmi_context))) {
        if ((((cache_max_flag) as i32)) != ((1 as i32))) {
            (*((((&raw mut (*(ipa3_qmi_ctx)).ipa_configure_ul_firewall_rules_req_msg_cache_ptr)) as *mut *mut ipa_configure_ul_firewall_rules_req_msg_v01)).wrapping_offset(((*(ipa3_qmi_ctx)).num_ipa_configure_ul_firewall_rules_req_msg) as isize)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vmalloc_noprof((12044u64));
    {
    }
} else {
    _res = vmalloc_noprof((12044u64));
}
_res } }) as *mut ipa_configure_ul_firewall_rules_req_msg_v01);
        }
        if (((*((((&raw mut (*(ipa3_qmi_ctx)).ipa_configure_ul_firewall_rules_req_msg_cache_ptr)) as *mut *mut ipa_configure_ul_firewall_rules_req_msg_v01)).wrapping_offset(((*(ipa3_qmi_ctx)).num_ipa_configure_ul_firewall_rules_req_msg) as isize))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_configure_ul_firewall_rules_req_msg_v01))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_qmi_ul_filter_request_send\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d  Memory Allocation  failed \n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_ul_filter_request_send\0".as_ptr()) as *const u8), (1244 as i32)) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d  Memory Allocation  failed \n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_ul_filter_request_send\0".as_ptr()) as *const u8), (1244 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d  Memory Allocation  failed \n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_ul_filter_request_send\0".as_ptr()) as *const u8), (1244 as i32));
                    }
                }
            }
        } else {
            memcpy((((*((((&raw mut (*(ipa3_qmi_ctx)).ipa_configure_ul_firewall_rules_req_msg_cache_ptr)) as *mut *mut ipa_configure_ul_firewall_rules_req_msg_v01)).wrapping_offset(((*(ipa3_qmi_ctx)).num_ipa_configure_ul_firewall_rules_req_msg) as isize))) as *mut core::ffi::c_void), ((req) as *const core::ffi::c_void), (12044u64));
            { let __lp = ((&raw mut (*(ipa3_qmi_ctx)).num_ipa_configure_ul_firewall_rules_req_msg)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        if (((*(ipa3_qmi_ctx)).num_ipa_configure_ul_firewall_rules_req_msg) == ((10 as i32))) {
            cache_max_flag = ((1 as i32)) != 0;
        }
        { let __lp = ((&raw mut (*(ipa3_qmi_ctx)).num_ipa_configure_ul_firewall_rules_req_msg)) as *mut i32; let __old = *__lp; let __nv = { let __b: i32 = (10 as i32); if __b == 0 || (__old == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __old % __b }; *__lp = __nv; __nv };
    }
    mutex_unlock((((&raw mut (ipa3_qmi_lock))) as *mut mutex));
    if (((((!(ipa3_qmi_indication_fin))) || ((!(ipa3_qmi_modem_init_fin))))) || ((!(!(ipa_q6_clnt).is_null())))) {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d modem QMI service is not up yet\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_ul_filter_request_send\0".as_ptr()) as *const u8), (1266 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d modem QMI service is not up yet\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_ul_filter_request_send\0".as_ptr()) as *const u8), (1266 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(req)).firewall_rules_list_len) == ((0 as u32))) {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPACM passed 0 rules to Q6\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_ul_filter_request_send\0".as_ptr()) as *const u8), (1272 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPACM passed 0 rules to Q6\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_ul_filter_request_send\0".as_ptr()) as *const u8), (1272 as i32));
            }
        }
    }
    if (((*(req)).firewall_rules_list_len) >= ((((64 as i32)) as u32))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_qmi_ul_filter_request_send\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d Number of rules passed by IPACM, %d, exceed limit %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_ul_filter_request_send\0".as_ptr()) as *const u8), (1278 as i32), (*(req)).firewall_rules_list_len, (64 as i32)) };
}
 };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Number of rules passed by IPACM, %d, exceed limit %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_ul_filter_request_send\0".as_ptr()) as *const u8), (1278 as i32), (*(req)).firewall_rules_list_len, (64 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Number of rules passed by IPACM, %d, exceed limit %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_ul_filter_request_send\0".as_ptr()) as *const u8), (1278 as i32), (*(req)).firewall_rules_list_len, (64 as i32));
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
            if !(((((i) as u32)) < ((*(req)).firewall_rules_list_len))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (*(req)).firewall_rules_list)) as *mut ipa_ul_firewall_rule_type_v01)).wrapping_offset((i) as isize))).ip_type) != ((1 as i32)))) && (((((*((((&raw mut (*(req)).firewall_rules_list)) as *mut ipa_ul_firewall_rule_type_v01)).wrapping_offset((i) as isize))).ip_type) != ((2 as i32))))) {
                {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_qmi_ul_filter_request_send\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d Invalid IP type %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_ul_filter_request_send\0".as_ptr()) as *const u8), (1289 as i32), ((*((((&raw mut (*(req)).firewall_rules_list)) as *mut ipa_ul_firewall_rule_type_v01)).wrapping_offset((i) as isize))).ip_type) };
}
 };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Invalid IP type %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_ul_filter_request_send\0".as_ptr()) as *const u8), (1289 as i32), ((*((((&raw mut (*(req)).firewall_rules_list)) as *mut ipa_ul_firewall_rule_type_v01)).wrapping_offset((i) as isize))).ip_type);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Invalid IP type %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_ul_filter_request_send\0".as_ptr()) as *const u8), (1289 as i32), ((*((((&raw mut (*(req)).firewall_rules_list)) as *mut ipa_ul_firewall_rule_type_v01)).wrapping_offset((i) as isize))).ip_type);
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    (req_desc).max_msg_len = (9875 as i32);
    (req_desc).msg_id = (((58 as i32)) as u16);
    (req_desc).ei_array = (((&raw mut (ipa3_configure_ul_firewall_rules_req_msg_data_v01_ei))) as *mut qmi_elem_info);
    memset((((((&raw mut (resp))) as *mut ipa_configure_ul_firewall_rules_resp_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    (resp_desc).max_msg_len = (7 as i32);
    (resp_desc).msg_id = (((58 as i32)) as u16);
    (resp_desc).ei_array = (((&raw mut (ipa3_configure_ul_firewall_rules_resp_msg_data_v01_ei))) as *mut qmi_elem_info);
    rc = ipa3_qmi_send_req_wait(ipa_q6_clnt, (((&raw mut (req_desc))) as *mut ipa_msg_desc), ((req) as *mut core::ffi::c_void), (((&raw mut (resp_desc))) as *mut ipa_msg_desc), (((((&raw mut (resp))) as *mut ipa_configure_ul_firewall_rules_resp_msg_v01)) as *mut core::ffi::c_void), (((10000 as i32)) as u64));
    if ((rc) < ((0 as i32))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_qmi_ul_filter_request_send\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_ul_filter_request_send\0".as_ptr()) as *const u8), (1314 as i32), (58 as i32), rc) };
}
 };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_ul_filter_request_send\0".as_ptr()) as *const u8), (1314 as i32), (58 as i32), rc);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_ul_filter_request_send\0".as_ptr()) as *const u8), (1314 as i32), (58 as i32), rc);
                }
            }
        }
        return rc;
    }
    return ipa3_check_qmi_response(rc, (58 as i32), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32), ((b"ipa_received_ul_firewall_filter\0".as_ptr()) as *mut u8));
}

// source line 1324
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_qmi_enable_force_clear_datapath_send(mut req: *mut ipa_enable_force_clear_datapath_req_msg_v01) -> i32 {
    let mut resp: ipa_enable_force_clear_datapath_resp_msg_v01 = core::mem::zeroed::<ipa_enable_force_clear_datapath_resp_msg_v01>();
    let mut req_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut resp_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut rc: i32 = (0 as i32);
    if (((!(!(req).is_null()))) || ((!((((((((*(ipa3_ctx)).ipa_hw_type) < ((((21 as i32)) as u32)))) && (((*(req)).source_pipe_bitmask) != 0))) || ((((((((*(ipa3_ctx)).ipa_hw_type) >= ((((21 as i32)) as u32)))) && (((((*(req)).source_pipe_bitmask_ext_valid) as i32)) != 0))) && (((((((((*((((&raw mut (*(req)).source_pipe_bitmask_ext)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != 0) || (((*((((&raw mut (*(req)).source_pipe_bitmask_ext)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) != 0))) || (((*((((&raw mut (*(req)).source_pipe_bitmask_ext)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) != 0))) || (((*((((&raw mut (*(req)).source_pipe_bitmask_ext)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) != 0)))))))))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_enable_force_clear_datapath_send\0".as_ptr()) as *const u8), (1340 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_enable_force_clear_datapath_send\0".as_ptr()) as *const u8), (1340 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_enable_force_clear_datapath_send\0".as_ptr()) as *const u8), (1340 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((ipa3_ctx_get_type((((2 as i32)) as u32))) == ((1 as i32)))) || (((ipa3_ctx_get_type((((2 as i32)) as u32))) == ((3 as i32))))) {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Simulating success on emu/virt mode\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_enable_force_clear_datapath_send\0".as_ptr()) as *const u8), (1346 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Simulating success on emu/virt mode\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_enable_force_clear_datapath_send\0".as_ptr()) as *const u8), (1346 as i32));
                }
            }
        }
        return (0 as i32);
    }
    (req_desc).max_msg_len = (37 as i32);
    (req_desc).msg_id = (((37 as i32)) as u16);
    (req_desc).ei_array = (((&raw mut (ipa3_enable_force_clear_datapath_req_msg_data_v01_ei))) as *mut qmi_elem_info);
    memset((((((&raw mut (resp))) as *mut ipa_enable_force_clear_datapath_resp_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    (resp_desc).max_msg_len = (7 as i32);
    (resp_desc).msg_id = (((37 as i32)) as u16);
    (resp_desc).ei_array = (((&raw mut (ipa3_enable_force_clear_datapath_resp_msg_data_v01_ei))) as *mut qmi_elem_info);
    if core::hint::unlikely((!(!(ipa_q6_clnt).is_null()))) {
        return ((110 as i32)).wrapping_neg();
    }
    rc = ipa3_qmi_send_req_wait(ipa_q6_clnt, (((&raw mut (req_desc))) as *mut ipa_msg_desc), ((req) as *mut core::ffi::c_void), (((&raw mut (resp_desc))) as *mut ipa_msg_desc), (((((&raw mut (resp))) as *mut ipa_enable_force_clear_datapath_resp_msg_v01)) as *mut core::ffi::c_void), (((1000 as i32)) as u64));
    if ((rc) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_enable_force_clear_datapath_send\0".as_ptr()) as *const u8), (1373 as i32), (37 as i32), rc) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_enable_force_clear_datapath_send\0".as_ptr()) as *const u8), (1373 as i32), (37 as i32), rc);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_enable_force_clear_datapath_send\0".as_ptr()) as *const u8), (1373 as i32), (37 as i32), rc);
                }
            }
        }
        return rc;
    }
    if ((((((resp).resp).result) as i32)) != ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d filter_notify failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_enable_force_clear_datapath_send\0".as_ptr()) as *const u8), (1379 as i32), ((((resp).resp).result) as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d filter_notify failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_enable_force_clear_datapath_send\0".as_ptr()) as *const u8), (1379 as i32), ((((resp).resp).result) as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d filter_notify failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_enable_force_clear_datapath_send\0".as_ptr()) as *const u8), (1379 as i32), ((((resp).resp).result) as i32));
                }
            }
        }
        return ((((resp).resp).result) as i32);
    }
    return ipa3_check_qmi_response(rc, (37 as i32), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32), ((b"ipa_enable_force_clear_datapath\0".as_ptr()) as *mut u8));
}

// source line 1390
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_qmi_disable_force_clear_datapath_send(mut req: *mut ipa_disable_force_clear_datapath_req_msg_v01) -> i32 {
    let mut resp: ipa_disable_force_clear_datapath_resp_msg_v01 = core::mem::zeroed::<ipa_disable_force_clear_datapath_resp_msg_v01>();
    let mut req_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut resp_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut rc: i32 = (0 as i32);
    if (!(!(req).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_disable_force_clear_datapath_send\0".as_ptr()) as *const u8), (1399 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_disable_force_clear_datapath_send\0".as_ptr()) as *const u8), (1399 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_disable_force_clear_datapath_send\0".as_ptr()) as *const u8), (1399 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((ipa3_ctx_get_type((((2 as i32)) as u32))) == ((1 as i32)))) || (((ipa3_ctx_get_type((((2 as i32)) as u32))) == ((3 as i32))))) {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Simulating success on emu/virt mode\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_disable_force_clear_datapath_send\0".as_ptr()) as *const u8), (1405 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Simulating success on emu/virt mode\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_disable_force_clear_datapath_send\0".as_ptr()) as *const u8), (1405 as i32));
                }
            }
        }
        return (0 as i32);
    }
    (req_desc).max_msg_len = (7 as i32);
    (req_desc).msg_id = (((38 as i32)) as u16);
    (req_desc).ei_array = (((&raw mut (ipa3_disable_force_clear_datapath_req_msg_data_v01_ei))) as *mut qmi_elem_info);
    memset((((((&raw mut (resp))) as *mut ipa_disable_force_clear_datapath_resp_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    (resp_desc).max_msg_len = (7 as i32);
    (resp_desc).msg_id = (((38 as i32)) as u16);
    (resp_desc).ei_array = (((&raw mut (ipa3_disable_force_clear_datapath_resp_msg_data_v01_ei))) as *mut qmi_elem_info);
    if core::hint::unlikely((!(!(ipa_q6_clnt).is_null()))) {
        return ((110 as i32)).wrapping_neg();
    }
    rc = ipa3_qmi_send_req_wait(ipa_q6_clnt, (((&raw mut (req_desc))) as *mut ipa_msg_desc), ((req) as *mut core::ffi::c_void), (((&raw mut (resp_desc))) as *mut ipa_msg_desc), (((((&raw mut (resp))) as *mut ipa_disable_force_clear_datapath_resp_msg_v01)) as *mut core::ffi::c_void), (((1000 as i32)) as u64));
    if ((rc) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_disable_force_clear_datapath_send\0".as_ptr()) as *const u8), (1431 as i32), (38 as i32), rc) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_disable_force_clear_datapath_send\0".as_ptr()) as *const u8), (1431 as i32), (38 as i32), rc);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_disable_force_clear_datapath_send\0".as_ptr()) as *const u8), (1431 as i32), (38 as i32), rc);
                }
            }
        }
        return rc;
    }
    if ((((((resp).resp).result) as i32)) != ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d filter_notify failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_disable_force_clear_datapath_send\0".as_ptr()) as *const u8), (1437 as i32), ((((resp).resp).result) as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d filter_notify failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_disable_force_clear_datapath_send\0".as_ptr()) as *const u8), (1437 as i32), ((((resp).resp).result) as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d filter_notify failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_disable_force_clear_datapath_send\0".as_ptr()) as *const u8), (1437 as i32), ((((resp).resp).result) as i32));
                }
            }
        }
        return ((((resp).resp).result) as i32);
    }
    return ipa3_check_qmi_response(rc, (38 as i32), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32), ((b"ipa_disable_force_clear_datapath\0".as_ptr()) as *mut u8));
}

// source line 1449
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_qmi_filter_notify_send(mut req: *mut ipa_fltr_installed_notif_req_msg_v01) -> i32 {
    let mut resp: ipa_fltr_installed_notif_resp_msg_v01 = core::mem::zeroed::<ipa_fltr_installed_notif_resp_msg_v01>();
    let mut req_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut resp_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut rc: i32 = (0 as i32);
    if (((*(req)).rule_id_len) == ((0 as u32))) {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d  delete UL filter rule for pipe %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_notify_send\0".as_ptr()) as *const u8), (1459 as i32), (*(req)).source_pipe_index);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d  delete UL filter rule for pipe %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_notify_send\0".as_ptr()) as *const u8), (1459 as i32), (*(req)).source_pipe_index);
                }
            }
        }
    } else {
        if (((*(req)).rule_id_len) > ((((64 as i32)) as u32))) {
            {
                { {
}
_printk(((b"\x013ipa-wan %s:%d  UL filter rule for pipe %d exceed max (%u)\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_notify_send\0".as_ptr()) as *const u8), (1463 as i32), (*(req)).source_pipe_index, (*(req)).rule_id_len) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d  UL filter rule for pipe %d exceed max (%u)\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_notify_send\0".as_ptr()) as *const u8), (1463 as i32), (*(req)).source_pipe_index, (*(req)).rule_id_len);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d  UL filter rule for pipe %d exceed max (%u)\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_notify_send\0".as_ptr()) as *const u8), (1463 as i32), (*(req)).source_pipe_index, (*(req)).rule_id_len);
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    if (((*(req)).rule_id_ex_len) == ((0 as u32))) {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d  delete UL filter rule for pipe %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_notify_send\0".as_ptr()) as *const u8), (1469 as i32), (*(req)).source_pipe_index);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d  delete UL filter rule for pipe %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_notify_send\0".as_ptr()) as *const u8), (1469 as i32), (*(req)).source_pipe_index);
                }
            }
        }
    } else {
        if (((*(req)).rule_id_ex_len) > ((((256 as i32)) as u32))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_qmi_filter_notify_send\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d  UL filter rule for pipe %d exceed max (%u)\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_notify_send\0".as_ptr()) as *const u8), (1473 as i32), (*(req)).source_pipe_index, (*(req)).rule_id_ex_len) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d  UL filter rule for pipe %d exceed max (%u)\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_notify_send\0".as_ptr()) as *const u8), (1473 as i32), (*(req)).source_pipe_index, (*(req)).rule_id_ex_len);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d  UL filter rule for pipe %d exceed max (%u)\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_notify_send\0".as_ptr()) as *const u8), (1473 as i32), (*(req)).source_pipe_index, (*(req)).rule_id_ex_len);
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    if (((*(req)).install_status) != ((0 as i32))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_qmi_filter_notify_send\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d  UL filter rule for pipe %d install_status = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_notify_send\0".as_ptr()) as *const u8), (1479 as i32), (*(req)).source_pipe_index, (*(req)).install_status) };
}
 };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d  UL filter rule for pipe %d install_status = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_notify_send\0".as_ptr()) as *const u8), (1479 as i32), (*(req)).source_pipe_index, (*(req)).install_status);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d  UL filter rule for pipe %d install_status = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_notify_send\0".as_ptr()) as *const u8), (1479 as i32), (*(req)).source_pipe_index, (*(req)).install_status);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    } else {
        if (((((((*(req)).rule_id_valid) as i32)) != ((1 as i32)))) && ((((((*(req)).rule_id_ex_valid) as i32)) != ((1 as i32))))) {
            {
                { {
}
_printk(((b"\x013ipa-wan %s:%d  UL filter rule for pipe %d rule_id_valid = %d/%d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_notify_send\0".as_ptr()) as *const u8), (1485 as i32), (*(req)).source_pipe_index, (((*(req)).rule_id_valid) as i32), (((*(req)).rule_id_ex_valid) as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d  UL filter rule for pipe %d rule_id_valid = %d/%d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_notify_send\0".as_ptr()) as *const u8), (1485 as i32), (*(req)).source_pipe_index, (((*(req)).rule_id_valid) as i32), (((*(req)).rule_id_ex_valid) as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d  UL filter rule for pipe %d rule_id_valid = %d/%d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_notify_send\0".as_ptr()) as *const u8), (1485 as i32), (*(req)).source_pipe_index, (((*(req)).rule_id_valid) as i32), (((*(req)).rule_id_ex_valid) as i32));
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        } else {
            if (((*(req)).source_pipe_index) >= (ipa3_ctx_get_num_pipes())) {
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPACM passes source pipe index not valid ID = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_notify_send\0".as_ptr()) as *const u8), (1490 as i32), (*(req)).source_pipe_index);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPACM passes source pipe index not valid ID = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_notify_send\0".as_ptr()) as *const u8), (1490 as i32), (*(req)).source_pipe_index);
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            } else {
                if (((((((((*(req)).embedded_pipe_index_valid) as i32)) != ((1 as i32)))) || ((((((*(req)).embedded_call_mux_id_valid) as i32)) != ((1 as i32)))))) && ((((((((*(req)).embedded_pipe_index_valid) as i32)) != ((0 as i32)))) || ((((((*(req)).embedded_call_mux_id_valid) as i32)) != ((0 as i32))))))) {
                    {
                        { {
}
_printk(((b"\x013ipa-wan %s:%d IPACM passes embedded pipe and mux valid not valid\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_notify_send\0".as_ptr()) as *const u8), (1497 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPACM passes embedded pipe and mux valid not valid\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_notify_send\0".as_ptr()) as *const u8), (1497 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPACM passes embedded pipe and mux valid not valid\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_notify_send\0".as_ptr()) as *const u8), (1497 as i32));
                            }
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                } else {
                    if (((*(req)).embedded_pipe_index) >= (ipa3_ctx_get_num_pipes())) {
                        {
                            { {
}
_printk(((b"\x013ipa-wan %s:%d IPACM passes source pipe index not valid ID = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_notify_send\0".as_ptr()) as *const u8), (1501 as i32), (*(req)).source_pipe_index) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPACM passes source pipe index not valid ID = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_notify_send\0".as_ptr()) as *const u8), (1501 as i32), (*(req)).source_pipe_index);
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPACM passes source pipe index not valid ID = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_notify_send\0".as_ptr()) as *const u8), (1501 as i32), (*(req)).source_pipe_index);
                                }
                            }
                        }
                        return ((22 as i32)).wrapping_neg();
                    }
                }
            }
        }
    }
    if (((*(req)).source_pipe_index) == (((((1 as i32)).wrapping_neg()) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Source pipe index invalid\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_notify_send\0".as_ptr()) as *const u8), (1506 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Source pipe index invalid\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_notify_send\0".as_ptr()) as *const u8), (1506 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Source pipe index invalid\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_notify_send\0".as_ptr()) as *const u8), (1506 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (ipa3_qmi_lock))) as *mut mutex));
    if ((ipa3_qmi_ctx) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_qmi_context))) {
        memcpy((((((((((&raw mut (*(ipa3_qmi_ctx)).ipa_fltr_installed_notif_req_msg_cache)) as *mut ipa_fltr_installed_notif_req_msg_v01)).wrapping_offset(((*(ipa3_qmi_ctx)).num_ipa_fltr_installed_notif_req_msg) as isize))) as *mut ipa_fltr_installed_notif_req_msg_v01)) as *mut core::ffi::c_void), ((req) as *const core::ffi::c_void), (1908u64));
        { let __lp = ((&raw mut (*(ipa3_qmi_ctx)).num_ipa_fltr_installed_notif_req_msg)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { let __lp = ((&raw mut (*(ipa3_qmi_ctx)).num_ipa_fltr_installed_notif_req_msg)) as *mut i32; let __old = *__lp; let __nv = { let __b: i32 = (10 as i32); if __b == 0 || (__old == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __old % __b }; *__lp = __nv; __nv };
    }
    mutex_unlock((((&raw mut (ipa3_qmi_lock))) as *mut mutex));
    (req_desc).max_msg_len = (1899 as i32);
    (req_desc).msg_id = (((36 as i32)) as u16);
    (req_desc).ei_array = (((&raw mut (ipa3_fltr_installed_notif_req_msg_data_v01_ei))) as *mut qmi_elem_info);
    memset((((((&raw mut (resp))) as *mut ipa_fltr_installed_notif_resp_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    (resp_desc).max_msg_len = (7 as i32);
    (resp_desc).msg_id = (((36 as i32)) as u16);
    (resp_desc).ei_array = (((&raw mut (ipa3_fltr_installed_notif_resp_msg_data_v01_ei))) as *mut qmi_elem_info);
    if core::hint::unlikely((!(!(ipa_q6_clnt).is_null()))) {
        return ((110 as i32)).wrapping_neg();
    }
    rc = ipa3_qmi_send_req_wait(ipa_q6_clnt, (((&raw mut (req_desc))) as *mut ipa_msg_desc), ((req) as *mut core::ffi::c_void), (((&raw mut (resp_desc))) as *mut ipa_msg_desc), (((((&raw mut (resp))) as *mut ipa_fltr_installed_notif_resp_msg_v01)) as *mut core::ffi::c_void), (((10000 as i32)) as u64));
    if ((rc) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_notify_send\0".as_ptr()) as *const u8), (1543 as i32), (36 as i32), rc) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_notify_send\0".as_ptr()) as *const u8), (1543 as i32), (36 as i32), rc);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_filter_notify_send\0".as_ptr()) as *const u8), (1543 as i32), (36 as i32), rc);
                }
            }
        }
        return rc;
    }
    return ipa3_check_qmi_response(rc, (36 as i32), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32), ((b"ipa_fltr_installed_notif_resp\0".as_ptr()) as *mut u8));
}

// source line 1553
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_ipa3_notify_nat_move_res(mut failure: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ind: ipa_move_nat_table_complt_ind_msg_v01 = core::mem::zeroed::<ipa_move_nat_table_complt_ind_msg_v01>();
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d send nat table move indication to modem (%d)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_notify_nat_move_res\0".as_ptr()) as *const u8), (1559 as i32), ((failure) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d send nat table move indication to modem (%d)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_notify_nat_move_res\0".as_ptr()) as *const u8), (1559 as i32), ((failure) as i32));
            }
        }
    }
    if nat_move_qmi_disabled {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d not sending nat table move indication, nat_move_qmi_disabled is true\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_notify_nat_move_res\0".as_ptr()) as *const u8), (1564 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d not sending nat table move indication, nat_move_qmi_disabled is true\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_notify_nat_move_res\0".as_ptr()) as *const u8), (1564 as i32));
                }
            }
        }
        return (0 as i32);
    }
    memset((((((&raw mut (ind))) as *mut ipa_move_nat_table_complt_ind_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    if (!(failure)) {
        ((ind).nat_table_move_status).result = (0 as u16);
    } else {
        ((ind).nat_table_move_status).result = (((1 as i32)) as u16);
    }
    if core::hint::unlikely((!(!(ipa3_svc_handle).is_null()))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Invalid svc handle.Ignore sending ind.\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_notify_nat_move_res\0".as_ptr()) as *const u8), (1577 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Invalid svc handle.Ignore sending ind.\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_notify_nat_move_res\0".as_ptr()) as *const u8), (1577 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Invalid svc handle.Ignore sending ind.\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_notify_nat_move_res\0".as_ptr()) as *const u8), (1577 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    rc = ((qmi_send_indication(ipa3_svc_handle, (((&raw mut (*(ipa3_qmi_ctx)).client_sq)) as *mut sockaddr_qrtr), (70 as i32), (((7 as i32)) as u64), (((((&raw mut (ipa_move_nat_table_complt_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (ind))) as *mut ipa_move_nat_table_complt_ind_msg_v01)) as *const core::ffi::c_void))) as i32);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013ipa-wan %s:%d qmi indication not succesfull %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_notify_nat_move_res\0".as_ptr()) as *const u8), (1588 as i32), rc) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d qmi indication not succesfull %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_notify_nat_move_res\0".as_ptr()) as *const u8), (1588 as i32), rc);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d qmi indication not succesfull %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_notify_nat_move_res\0".as_ptr()) as *const u8), (1588 as i32), rc);
            }
        }
    } else {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d qmi indication sent succesfully\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_notify_nat_move_res\0".as_ptr()) as *const u8), (1590 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d qmi indication sent succesfully\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_notify_nat_move_res\0".as_ptr()) as *const u8), (1590 as i32));
            }
        }
    }
    return rc;
}

// source line 1595
unsafe extern "C" fn ipa3_q6_clnt_quota_reached_ind_cb(mut handle: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut qmi_ind: *mut ipa_data_usage_quota_reached_ind_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_data_usage_quota_reached_ind_msg_v01);
    let mut data_warning: bool = ((0 as i32)) != 0;
    if ((handle) != (ipa_q6_clnt)) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Wrong client\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_quota_reached_ind_cb\0".as_ptr()) as *const u8), (1604 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Wrong client\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_quota_reached_ind_cb\0".as_ptr()) as *const u8), (1604 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Wrong client\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_quota_reached_ind_cb\0".as_ptr()) as *const u8), (1604 as i32));
                }
            }
        }
        return;
    }
    qmi_ind = ((data) as *mut ipa_data_usage_quota_reached_ind_msg_v01);
    data_warning = ((((((*(qmi_ind)).is_warning_limit_valid) as i32)) != 0) && (((((*(qmi_ind)).is_warning_limit) as i32)) != 0));
    if ((((((*(qmi_ind)).is_warning_limit_valid) as i32)) != 0) && (((((*(qmi_ind)).is_warning_limit) as i32)) != 0)) {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Warning reached indication on qmux(%d) Mbytes(%lu)\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_quota_reached_ind_cb\0".as_ptr()) as *const u8), (1615 as i32), ((*(qmi_ind)).apn).mux_id, ((*(qmi_ind)).apn).num_Mbytes);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Warning reached indication on qmux(%d) Mbytes(%lu)\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_quota_reached_ind_cb\0".as_ptr()) as *const u8), (1615 as i32), ((*(qmi_ind)).apn).mux_id, ((*(qmi_ind)).apn).num_Mbytes);
            }
        }
    } else {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Quota reached indication on qmux(%d) Mbytes(%lu)\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_quota_reached_ind_cb\0".as_ptr()) as *const u8), (1619 as i32), ((*(qmi_ind)).apn).mux_id, ((*(qmi_ind)).apn).num_Mbytes);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Quota reached indication on qmux(%d) Mbytes(%lu)\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_quota_reached_ind_cb\0".as_ptr()) as *const u8), (1619 as i32), ((*(qmi_ind)).apn).mux_id, ((*(qmi_ind)).apn).num_Mbytes);
            }
        }
    }
    ipa3_broadcast_quota_reach_ind(((*(qmi_ind)).apn).mux_id, (((1 as i32)) as u32), data_warning);
}

// source line 1624
unsafe extern "C" fn ipa3_q6_clnt_install_firewall_rules_ind_cb(mut handle: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut qmi_ul_firewall_ind: ipa_configure_ul_firewall_rules_ind_msg_v01 = core::mem::zeroed::<ipa_configure_ul_firewall_rules_ind_msg_v01>();
    memset((((((&raw mut (qmi_ul_firewall_ind))) as *mut ipa_configure_ul_firewall_rules_ind_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (8u64));
    memcpy((((((&raw mut (qmi_ul_firewall_ind))) as *mut ipa_configure_ul_firewall_rules_ind_msg_v01)) as *mut core::ffi::c_void), data, (8u64));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d UL firewall rules install indication on Q6\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_install_firewall_rules_ind_cb\0".as_ptr()) as *const u8), (1637 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d UL firewall rules install indication on Q6\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_install_firewall_rules_ind_cb\0".as_ptr()) as *const u8), (1637 as i32));
            }
        }
    }
    if ((((qmi_ul_firewall_ind).result).is_success) == ((0 as i32))) {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d  : Success\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_install_firewall_rules_ind_cb\0".as_ptr()) as *const u8), (1640 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d  : Success\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_install_firewall_rules_ind_cb\0".as_ptr()) as *const u8), (1640 as i32));
                }
            }
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Mux ID : %d\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_install_firewall_rules_ind_cb\0".as_ptr()) as *const u8), (1642 as i32), ((qmi_ul_firewall_ind).result).mux_id);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Mux ID : %d\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_install_firewall_rules_ind_cb\0".as_ptr()) as *const u8), (1642 as i32), ((qmi_ul_firewall_ind).result).mux_id);
                }
            }
        }
    } else {
        if ((((qmi_ul_firewall_ind).result).is_success) == ((1 as i32))) {
            {
                { {
}
_printk(((b"\x013ipa-wan %s:%d : Failure\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_install_firewall_rules_ind_cb\0".as_ptr()) as *const u8), (1645 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d : Failure\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_install_firewall_rules_ind_cb\0".as_ptr()) as *const u8), (1645 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d : Failure\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_install_firewall_rules_ind_cb\0".as_ptr()) as *const u8), (1645 as i32));
                    }
                }
            }
        } else {
            {
                { {
}
_printk(((b"\x013ipa-wan %s:%d : Unexpected Result\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_install_firewall_rules_ind_cb\0".as_ptr()) as *const u8), (1647 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d : Unexpected Result\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_install_firewall_rules_ind_cb\0".as_ptr()) as *const u8), (1647 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d : Unexpected Result\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_install_firewall_rules_ind_cb\0".as_ptr()) as *const u8), (1647 as i32));
                    }
                }
            }
        }
    }
}

// source line 1651
unsafe extern "C" fn ipa3_q6_clnt_bw_change_ind_cb(mut handle: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut qmi_ind: *mut ipa_bw_change_ind_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_bw_change_ind_msg_v01);
    let mut bw_mbps: u32 = (0 as u32);
    if ((handle) != (ipa_q6_clnt)) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Wrong client\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_bw_change_ind_cb\0".as_ptr()) as *const u8), (1660 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Wrong client\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_bw_change_ind_cb\0".as_ptr()) as *const u8), (1660 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Wrong client\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_bw_change_ind_cb\0".as_ptr()) as *const u8), (1660 as i32));
                }
            }
        }
        return;
    }
    qmi_ind = ((data) as *mut ipa_bw_change_ind_msg_v01);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Q6 BW change UL valid(%d):(%d)Kbps\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_bw_change_ind_cb\0".as_ptr()) as *const u8), (1668 as i32), (((*(qmi_ind)).peak_bw_ul_valid) as i32), (*(qmi_ind)).peak_bw_ul);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Q6 BW change UL valid(%d):(%d)Kbps\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_bw_change_ind_cb\0".as_ptr()) as *const u8), (1668 as i32), (((*(qmi_ind)).peak_bw_ul_valid) as i32), (*(qmi_ind)).peak_bw_ul);
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Q6 BW change DL valid(%d):(%d)Kbps\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_bw_change_ind_cb\0".as_ptr()) as *const u8), (1672 as i32), (((*(qmi_ind)).peak_bw_dl_valid) as i32), (*(qmi_ind)).peak_bw_dl);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Q6 BW change DL valid(%d):(%d)Kbps\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_bw_change_ind_cb\0".as_ptr()) as *const u8), (1672 as i32), (((*(qmi_ind)).peak_bw_dl_valid) as i32), (*(qmi_ind)).peak_bw_dl);
            }
        }
    }
    if ((*(qmi_ind)).peak_bw_ul_valid) != 0 {
        { let __old = bw_mbps; let __nv = __old.wrapping_add({ let __a: u32 = (*(qmi_ind)).peak_bw_ul; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }); bw_mbps = __nv; __nv };
    }
    if ((*(qmi_ind)).peak_bw_dl_valid) != 0 {
        { let __old = bw_mbps; let __nv = __old.wrapping_add({ let __a: u32 = (*(qmi_ind)).peak_bw_dl; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }); bw_mbps = __nv; __nv };
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d vote modem BW (%u)\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_bw_change_ind_cb\0".as_ptr()) as *const u8), (1680 as i32), bw_mbps);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d vote modem BW (%u)\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_bw_change_ind_cb\0".as_ptr()) as *const u8), (1680 as i32), bw_mbps);
            }
        }
    }
    if (ipa3_vote_for_bus_bw((((&raw mut (bw_mbps))) as *mut u32))) != 0 {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Failed to vote BW (%u)\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_bw_change_ind_cb\0".as_ptr()) as *const u8), (1682 as i32), bw_mbps) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Failed to vote BW (%u)\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_bw_change_ind_cb\0".as_ptr()) as *const u8), (1682 as i32), bw_mbps);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Failed to vote BW (%u)\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_bw_change_ind_cb\0".as_ptr()) as *const u8), (1682 as i32), bw_mbps);
                }
            }
        }
    }
}

// source line 1687
unsafe extern "C" fn ipa3_handle_ipa_wlan_opt_dp_rsrv_filter_req(mut qmi_handle: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut decoded_msg: *const core::ffi::c_void) {
    let mut resp: ipa_wlan_opt_dp_rsrv_filter_resp_msg_v01 = core::mem::zeroed::<ipa_wlan_opt_dp_rsrv_filter_resp_msg_v01>();
    let mut ind: ipa_wlan_opt_dp_rsrv_filter_complt_ind_msg_v01 = core::mem::zeroed::<ipa_wlan_opt_dp_rsrv_filter_complt_ind_msg_v01>();
    let mut req: *mut ipa_wlan_opt_dp_rsrv_filter_req_msg_v01 = ((decoded_msg) as *mut ipa_wlan_opt_dp_rsrv_filter_req_msg_v01);
    let mut rc: i32 = (0 as i32);
    let mut rc1: i32 = (0 as i32);
    memset((((((&raw mut (resp))) as *mut ipa_wlan_opt_dp_rsrv_filter_resp_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    memset((((((&raw mut (ind))) as *mut ipa_wlan_opt_dp_rsrv_filter_complt_ind_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d rsrv_filter_req: num_fltrs %d, timeout_val %d, rtng_table %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_rsrv_filter_req\0".as_ptr()) as *const u8), (1702 as i32), (((*(req)).num_filters) as i32), (*(req)).timeout_val_ms, (*(req)).q6_rtng_table_index);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d rsrv_filter_req: num_fltrs %d, timeout_val %d, rtng_table %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_rsrv_filter_req\0".as_ptr()) as *const u8), (1702 as i32), (((*(req)).num_filters) as i32), (*(req)).timeout_val_ms, (*(req)).q6_rtng_table_index);
            }
        }
    }
    {
        let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
        let mut ret: i32 = 0 as i32;
        snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d rsrv_filter_req: num_fltrs %d, timeout_val %d, rtng_table %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_rsrv_filter_req\0".as_ptr()) as *const u8), (1704 as i32), (((*(req)).num_filters) as i32), (*(req)).timeout_val_ms, (*(req)).q6_rtng_table_index);
        ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
    }
    rc = ipa_wdi_opt_dpath_rsrv_filter_req(req, (((&raw mut (resp))) as *mut ipa_wlan_opt_dp_rsrv_filter_resp_msg_v01));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d qmi_snd_rsp: result %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_rsrv_filter_req\0".as_ptr()) as *const u8), (1709 as i32), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d qmi_snd_rsp: result %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_rsrv_filter_req\0".as_ptr()) as *const u8), (1709 as i32), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32));
            }
        }
    }
    {
        let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
        let mut ret: i32 = 0 as i32;
        snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d qmi_snd_rsp: result %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_rsrv_filter_req\0".as_ptr()) as *const u8), (1711 as i32), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32));
        ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
    }
    rc1 = ((qmi_send_response(qmi_handle, sq, txn, (73 as i32), (((7 as i32)) as u64), (((((&raw mut (ipa_wlan_opt_dp_rsrv_filter_resp_msg_data_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (resp))) as *mut ipa_wlan_opt_dp_rsrv_filter_resp_msg_v01)) as *const core::ffi::c_void))) as i32);
    if ((rc1) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Reserve filter rules response failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_rsrv_filter_req\0".as_ptr()) as *const u8), (1720 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Reserve filter rules response failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_rsrv_filter_req\0".as_ptr()) as *const u8), (1720 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Reserve filter rules response failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_rsrv_filter_req\0".as_ptr()) as *const u8), (1720 as i32));
                }
            }
        }
        {
            let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
            let mut ret: i32 = 0 as i32;
            snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d Reserve filter rules response failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_rsrv_filter_req\0".as_ptr()) as *const u8), (1721 as i32));
            ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
        }
    } else {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Replied to install filter request\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_rsrv_filter_req\0".as_ptr()) as *const u8), (1724 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Replied to install filter request\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_rsrv_filter_req\0".as_ptr()) as *const u8), (1724 as i32));
            }
        }
    }
    if ((rc) < ((0 as i32))) {
        (ind).rsrv_filter_status = (resp).resp;
        ipa3_qmi_send_wdi_opt_dpath_rsrv_flt_ind((((&raw mut (ind))) as *mut ipa_wlan_opt_dp_rsrv_filter_complt_ind_msg_v01));
    }
}

// source line 1733
unsafe extern "C" fn ipa3_handle_ipa_wlan_opt_dp_remove_all_filter_req(mut qmi_handle: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut decoded_msg: *const core::ffi::c_void) {
    let mut resp: ipa_wlan_opt_dp_remove_all_filter_resp_msg_v01 = core::mem::zeroed::<ipa_wlan_opt_dp_remove_all_filter_resp_msg_v01>();
    let mut ind: ipa_wlan_opt_dp_remove_all_filter_complt_ind_msg_v01 = core::mem::zeroed::<ipa_wlan_opt_dp_remove_all_filter_complt_ind_msg_v01>();
    let mut rc: i32 = (0 as i32);
    let mut rc1: i32 = (0 as i32);
    memset((((((&raw mut (resp))) as *mut ipa_wlan_opt_dp_remove_all_filter_resp_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    memset((((((&raw mut (ind))) as *mut ipa_wlan_opt_dp_remove_all_filter_complt_ind_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d remove_all_filter_req:\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_remove_all_filter_req\0".as_ptr()) as *const u8), (1745 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d remove_all_filter_req:\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_remove_all_filter_req\0".as_ptr()) as *const u8), (1745 as i32));
            }
        }
    }
    rc = ipa_wdi_opt_dpath_remove_all_filter_req(((decoded_msg) as *mut ipa_wlan_opt_dp_remove_all_filter_req_msg_v01), (((&raw mut (resp))) as *mut ipa_wlan_opt_dp_remove_all_filter_resp_msg_v01));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d qmi_snd_rsp: result %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_remove_all_filter_req\0".as_ptr()) as *const u8), (1751 as i32), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d qmi_snd_rsp: result %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_remove_all_filter_req\0".as_ptr()) as *const u8), (1751 as i32), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32));
            }
        }
    }
    if ((((((resp).resp).error) as i32)) != ((0 as i32))) {
        let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
        let mut ret: i32 = 0 as i32;
        snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d qmi_snd_rsp: result %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_remove_all_filter_req\0".as_ptr()) as *const u8), (1754 as i32), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32));
        ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
    }
    rc1 = ((qmi_send_response(qmi_handle, sq, txn, (76 as i32), (((7 as i32)) as u64), (((((&raw mut (ipa_wlan_opt_dp_remove_all_filter_resp_msg_data_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (resp))) as *mut ipa_wlan_opt_dp_remove_all_filter_resp_msg_v01)) as *const core::ffi::c_void))) as i32);
    if ((rc1) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Remove all filter rules failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_remove_all_filter_req\0".as_ptr()) as *const u8), (1763 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Remove all filter rules failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_remove_all_filter_req\0".as_ptr()) as *const u8), (1763 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Remove all filter rules failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_remove_all_filter_req\0".as_ptr()) as *const u8), (1763 as i32));
                }
            }
        }
        {
            let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
            let mut ret: i32 = 0 as i32;
            snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d Remove all filter rules failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_remove_all_filter_req\0".as_ptr()) as *const u8), (1764 as i32));
            ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
        }
    } else {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Replied to remove all filter request\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_remove_all_filter_req\0".as_ptr()) as *const u8), (1767 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Replied to remove all filter request\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_remove_all_filter_req\0".as_ptr()) as *const u8), (1767 as i32));
            }
        }
    }
    if ((rc) < ((0 as i32))) {
        (ind).filter_removal_all_status = (resp).resp;
        ipa3_qmi_send_wdi_opt_dpath_rmv_all_flt_ind((((&raw mut (ind))) as *mut ipa_wlan_opt_dp_remove_all_filter_complt_ind_msg_v01));
    }
}

// source line 1777
unsafe extern "C" fn ipa3_handle_ipa_wlan_opt_dp_add_filter_req(mut qmi_handle: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut decoded_msg: *const core::ffi::c_void) {
    let mut resp: ipa_wlan_opt_dp_add_filter_resp_msg_v01 = core::mem::zeroed::<ipa_wlan_opt_dp_add_filter_resp_msg_v01>();
    let mut ind: ipa_wlan_opt_dp_add_filter_complt_ind_msg_v01 = core::mem::zeroed::<ipa_wlan_opt_dp_add_filter_complt_ind_msg_v01>();
    let mut req: *mut ipa_wlan_opt_dp_add_filter_req_msg_v01 = ((decoded_msg) as *mut ipa_wlan_opt_dp_add_filter_req_msg_v01);
    let mut rc: i32 = (0 as i32);
    memset((((((&raw mut (resp))) as *mut ipa_wlan_opt_dp_add_filter_resp_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    memset((((((&raw mut (ind))) as *mut ipa_wlan_opt_dp_add_filter_complt_ind_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    memcpy((((((&raw mut (*(ipa3_qmi_ctx)).client_sq)) as *mut sockaddr_qrtr)) as *mut core::ffi::c_void), ((sq) as *const core::ffi::c_void), (12u64));
    rc = ((qmi_send_response(qmi_handle, sq, txn, (74 as i32), (((7 as i32)) as u64), (((((&raw mut (ipa_wlan_opt_dp_add_filter_resp_msg_data_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (resp))) as *mut ipa_wlan_opt_dp_add_filter_resp_msg_v01)) as *const core::ffi::c_void))) as i32);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d add_filter_req: filter_idx %x, iptype %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_add_filter_req\0".as_ptr()) as *const u8), (1801 as i32), (*(req)).filter_idx, (*(req)).ip_type);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d add_filter_req: filter_idx %x, iptype %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_add_filter_req\0".as_ptr()) as *const u8), (1801 as i32), (*(req)).filter_idx, (*(req)).ip_type);
            }
        }
    }
    {
        let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
        let mut ret: i32 = 0 as i32;
        snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d add_filter_req: filter_idx %x, iptype %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_add_filter_req\0".as_ptr()) as *const u8), (1803 as i32), (*(req)).filter_idx, (*(req)).ip_type);
        ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
    }
    rc = ipa_wdi_opt_dpath_add_filter_req(req, (((&raw mut (ind))) as *mut ipa_wlan_opt_dp_add_filter_complt_ind_msg_v01));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d qmi_snd_rsp: flt_idx %x, flt_hdl%d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_add_filter_req\0".as_ptr()) as *const u8), (1809 as i32), (ind).filter_idx, (ind).filter_handle);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d qmi_snd_rsp: flt_idx %x, flt_hdl%d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_add_filter_req\0".as_ptr()) as *const u8), (1809 as i32), (ind).filter_idx, (ind).filter_handle);
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d qmi_snd_rsp: result %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_add_filter_req\0".as_ptr()) as *const u8), (1812 as i32), ((((ind).filter_add_status).result) as i32), ((((ind).filter_add_status).error) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d qmi_snd_rsp: result %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_add_filter_req\0".as_ptr()) as *const u8), (1812 as i32), ((((ind).filter_add_status).result) as i32), ((((ind).filter_add_status).error) as i32));
            }
        }
    }
    {
        let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
        let mut ret: i32 = 0 as i32;
        snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d qmi_snd_rsp: flt_idx %x, flt_hdl%d, result %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_add_filter_req\0".as_ptr()) as *const u8), (1816 as i32), (ind).filter_idx, (ind).filter_handle, ((((ind).filter_add_status).result) as i32), ((((ind).filter_add_status).error) as i32));
        ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
    }
    rc = ((qmi_send_indication(qmi_handle, (((&raw mut (*(ipa3_qmi_ctx)).client_sq)) as *mut sockaddr_qrtr), (74 as i32), (((21 as i32)) as u64), (((((&raw mut (ipa_wlan_opt_dp_add_filter_complt_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (ind))) as *mut ipa_wlan_opt_dp_add_filter_complt_ind_msg_v01)) as *const core::ffi::c_void))) as i32);
    if ((rc) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Add  filter rules failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_add_filter_req\0".as_ptr()) as *const u8), (1826 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Add  filter rules failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_add_filter_req\0".as_ptr()) as *const u8), (1826 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Add  filter rules failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_add_filter_req\0".as_ptr()) as *const u8), (1826 as i32));
                }
            }
        }
        {
            let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
            let mut ret: i32 = 0 as i32;
            snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d Add  filter rules failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_add_filter_req\0".as_ptr()) as *const u8), (1827 as i32));
            ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
        }
    } else {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Replied to add filter request\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_add_filter_req\0".as_ptr()) as *const u8), (1830 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Replied to add filter request\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_add_filter_req\0".as_ptr()) as *const u8), (1830 as i32));
            }
        }
    }
}

// source line 1833
unsafe extern "C" fn ipa3_handle_ipa_wlan_opt_dp_remove_filter_req(mut qmi_handle: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut decoded_msg: *const core::ffi::c_void) {
    let mut resp: ipa_wlan_opt_dp_remove_filter_resp_msg_v01 = core::mem::zeroed::<ipa_wlan_opt_dp_remove_filter_resp_msg_v01>();
    let mut ind: ipa_wlan_opt_dp_remove_filter_complt_ind_msg_v01 = core::mem::zeroed::<ipa_wlan_opt_dp_remove_filter_complt_ind_msg_v01>();
    let mut req: *mut ipa_wlan_opt_dp_remove_filter_req_msg_v01 = ((decoded_msg) as *mut ipa_wlan_opt_dp_remove_filter_req_msg_v01);
    let mut rc: i32 = (0 as i32);
    memset((((((&raw mut (resp))) as *mut ipa_wlan_opt_dp_remove_filter_resp_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    memset((((((&raw mut (ind))) as *mut ipa_wlan_opt_dp_remove_filter_complt_ind_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (8u64));
    memcpy((((((&raw mut (*(ipa3_qmi_ctx)).client_sq)) as *mut sockaddr_qrtr)) as *mut core::ffi::c_void), ((sq) as *const core::ffi::c_void), (12u64));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d remove_filter_req: filter_idx %x, filter_hdl %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_remove_filter_req\0".as_ptr()) as *const u8), (1851 as i32), (*(req)).filter_idx, (*(req)).filter_handle);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d remove_filter_req: filter_idx %x, filter_hdl %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_remove_filter_req\0".as_ptr()) as *const u8), (1851 as i32), (*(req)).filter_idx, (*(req)).filter_handle);
            }
        }
    }
    {
        let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
        let mut ret: i32 = 0 as i32;
        snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d remove_filter_req: filter_idx %x, filter_hdl %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_remove_filter_req\0".as_ptr()) as *const u8), (1853 as i32), (*(req)).filter_idx, (*(req)).filter_handle);
        ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
    }
    rc = ((qmi_send_response(qmi_handle, sq, txn, (75 as i32), (((7 as i32)) as u64), (((((&raw mut (ipa_wlan_opt_dp_remove_filter_resp_msg_data_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (resp))) as *mut ipa_wlan_opt_dp_remove_filter_resp_msg_v01)) as *const core::ffi::c_void))) as i32);
    rc = ipa_wdi_opt_dpath_remove_filter_req(req, (((&raw mut (ind))) as *mut ipa_wlan_opt_dp_remove_filter_complt_ind_msg_v01));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d qmi_snd_rsp: result %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_remove_filter_req\0".as_ptr()) as *const u8), (1865 as i32), ((((ind).filter_removal_status).result) as i32), ((((ind).filter_removal_status).error) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d qmi_snd_rsp: result %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_remove_filter_req\0".as_ptr()) as *const u8), (1865 as i32), ((((ind).filter_removal_status).result) as i32), ((((ind).filter_removal_status).error) as i32));
            }
        }
    }
    rc = ((qmi_send_indication(qmi_handle, (((&raw mut (*(ipa3_qmi_ctx)).client_sq)) as *mut sockaddr_qrtr), (75 as i32), (((14 as i32)) as u64), (((((&raw mut (ipa_wlan_opt_dp_remove_filter_complt_ind_msg_data_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (ind))) as *mut ipa_wlan_opt_dp_remove_filter_complt_ind_msg_v01)) as *const core::ffi::c_void))) as i32);
    if ((rc) < ((0 as i32))) {
        { {
}
_printk(((b"\x013ipa-wan %s:%d Remove filter rules failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_remove_filter_req\0".as_ptr()) as *const u8), (1876 as i32)) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Remove filter rules failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_remove_filter_req\0".as_ptr()) as *const u8), (1876 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Remove filter rules failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_remove_filter_req\0".as_ptr()) as *const u8), (1876 as i32));
            }
        }
    } else {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Replied to remove filter request\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_remove_filter_req\0".as_ptr()) as *const u8), (1878 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Replied to remove filter request\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_remove_filter_req\0".as_ptr()) as *const u8), (1878 as i32));
            }
        }
    }
}

// source line 1881
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_handle_ipa_wlan_opt_dp_set_wlan_ctrl_ready_req(mut req: *mut ipa_wlan_opt_dp_set_wlan_ctrl_ready_req_msg_v01, mut q6_rtng_table_index: *mut u32) -> i32 {
    let mut req_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut resp_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut rc: i32 = 0 as i32;
    let mut resp: ipa_wlan_opt_dp_set_wlan_ctrl_ready_resp_msg_v01 = core::mem::zeroed::<ipa_wlan_opt_dp_set_wlan_ctrl_ready_resp_msg_v01>();
    memset((((((&raw mut (resp))) as *mut ipa_wlan_opt_dp_set_wlan_ctrl_ready_resp_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    (req_desc).max_msg_len = (25 as i32);
    (req_desc).msg_id = (((78 as i32)) as u16);
    (req_desc).ei_array = (((&raw mut (ipa_wlan_opt_dp_set_wlan_ctrl_ready_req_msg_data_v01_ei))) as *mut qmi_elem_info);
    (resp_desc).max_msg_len = (14 as i32);
    (resp_desc).msg_id = (((78 as i32)) as u16);
    (resp_desc).ei_array = (((&raw mut (ipa_wlan_opt_dp_set_wlan_ctrl_ready_resp_msg_data_v01_ei))) as *mut qmi_elem_info);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Sending QMI_IPA_WLAN_OPT_DATAPATH_SET_WLAN_CTRL_READY_REQ_V01\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_set_wlan_ctrl_ready_req\0".as_ptr()) as *const u8), (1900 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Sending QMI_IPA_WLAN_OPT_DATAPATH_SET_WLAN_CTRL_READY_REQ_V01\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_set_wlan_ctrl_ready_req\0".as_ptr()) as *const u8), (1900 as i32));
            }
        }
    }
    if core::hint::unlikely((!(!(ipa_q6_clnt).is_null()))) {
        return ((110 as i32)).wrapping_neg();
    }
    rc = ipa3_qmi_send_req_wait(ipa_q6_clnt, (((&raw mut (req_desc))) as *mut ipa_msg_desc), ((req) as *mut core::ffi::c_void), (((&raw mut (resp_desc))) as *mut ipa_msg_desc), (((((&raw mut (resp))) as *mut ipa_wlan_opt_dp_set_wlan_ctrl_ready_resp_msg_v01)) as *mut core::ffi::c_void), (((5000 as i32)) as u64));
    if ((rc) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_set_wlan_ctrl_ready_req\0".as_ptr()) as *const u8), (1912 as i32), (49 as i32), rc) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_set_wlan_ctrl_ready_req\0".as_ptr()) as *const u8), (1912 as i32), (49 as i32), rc);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_set_wlan_ctrl_ready_req\0".as_ptr()) as *const u8), (1912 as i32), (49 as i32), rc);
                }
            }
        }
        {
            let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
            let mut ret: i32 = 0 as i32;
            snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_set_wlan_ctrl_ready_req\0".as_ptr()) as *const u8), (1915 as i32), (49 as i32), rc);
            ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
        }
        return rc;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d QMI_IPA_WLAN_OPT_DATAPATH_SET_WLAN_CTRL_READY_RESP_V01 received\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_set_wlan_ctrl_ready_req\0".as_ptr()) as *const u8), (1919 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI_IPA_WLAN_OPT_DATAPATH_SET_WLAN_CTRL_READY_RESP_V01 received\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_set_wlan_ctrl_ready_req\0".as_ptr()) as *const u8), (1919 as i32));
            }
        }
    }
    if ((q6_rtng_table_index) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) {
        (*(q6_rtng_table_index)) = (resp).q6_rtng_table_index;
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d rt_tbl_idx = %x\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_set_wlan_ctrl_ready_req\0".as_ptr()) as *const u8), (1923 as i32), (resp).q6_rtng_table_index);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d rt_tbl_idx = %x\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_set_wlan_ctrl_ready_req\0".as_ptr()) as *const u8), (1923 as i32), (resp).q6_rtng_table_index);
                }
            }
        }
        {
            let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
            let mut ret: i32 = 0 as i32;
            snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d rt_tbl_idx = %x\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_set_wlan_ctrl_ready_req\0".as_ptr()) as *const u8), (1924 as i32), (resp).q6_rtng_table_index);
            ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
        }
    }
    return ipa3_check_qmi_response(rc, (78 as i32), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32), ((b"ipa_wlan_opt_dp_set_wlan_per_info_req_msg_v01\0".as_ptr()) as *mut u8));
}

// source line 1933
unsafe extern "C" fn ipa3_handle_ipa_wlan_opt_dp_wlan_ctrl_pkt_rcvd_req(mut qmi_handle: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut decoded_msg: *const core::ffi::c_void) {
    let mut resp: ipa_wlan_opt_dp_wlan_ctrl_pkt_rcvd_resp_msg_v01 = core::mem::zeroed::<ipa_wlan_opt_dp_wlan_ctrl_pkt_rcvd_resp_msg_v01>();
    let mut req: *mut ipa_wlan_opt_dp_wlan_ctrl_pkt_rcvd_req_msg_v01 = ((decoded_msg) as *mut ipa_wlan_opt_dp_wlan_ctrl_pkt_rcvd_req_msg_v01);
    let mut rc: i32 = (0 as i32);
    memset((((((&raw mut (resp))) as *mut ipa_wlan_opt_dp_wlan_ctrl_pkt_rcvd_resp_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    memcpy((((((&raw mut (*(ipa3_qmi_ctx)).client_sq)) as *mut sockaddr_qrtr)) as *mut core::ffi::c_void), ((sq) as *const core::ffi::c_void), (12u64));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d wlan_opt_dp_wlan_ctrl_pkt_rcvd_req: packet_count %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_wlan_ctrl_pkt_rcvd_req\0".as_ptr()) as *const u8), (1949 as i32), (*(req)).packet_count);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d wlan_opt_dp_wlan_ctrl_pkt_rcvd_req: packet_count %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_wlan_ctrl_pkt_rcvd_req\0".as_ptr()) as *const u8), (1949 as i32), (*(req)).packet_count);
            }
        }
    }
    {
        let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
        let mut ret: i32 = 0 as i32;
        snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d wlan_opt_dp_wlan_ctrl_pkt_rcvd_req: packet_count %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_wlan_ctrl_pkt_rcvd_req\0".as_ptr()) as *const u8), (1951 as i32), (*(req)).packet_count);
        ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
    }
    rc = ipa_wdi_opt_dpath_wlan_ctrl_pkt_rcvd_req(req);
    rc = ((qmi_send_response(qmi_handle, sq, txn, (79 as i32), (((7 as i32)) as u64), (((((&raw mut (ipa_wlan_opt_dp_wlan_ctrl_pkt_rcvd_resp_msg_data_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (resp))) as *mut ipa_wlan_opt_dp_wlan_ctrl_pkt_rcvd_resp_msg_v01)) as *const core::ffi::c_void))) as i32);
}

// source line 1963
unsafe extern "C" fn ipa3_handle_ipa_wlan_opt_dp_add_ctrl_filter_req(mut qmi_handle: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut decoded_msg: *const core::ffi::c_void) {
    let mut resp: ipa_wlan_opt_dp_add_filter_resp_msg_v01 = core::mem::zeroed::<ipa_wlan_opt_dp_add_filter_resp_msg_v01>();
    let mut ind: ipa_wlan_opt_dp_add_filter_complt_ind_msg_v01 = core::mem::zeroed::<ipa_wlan_opt_dp_add_filter_complt_ind_msg_v01>();
    let mut req: *mut ipa_wlan_opt_dp_add_filter_req_msg_v01 = ((decoded_msg) as *mut ipa_wlan_opt_dp_add_filter_req_msg_v01);
    let mut rc: i32 = (0 as i32);
    memset((((((&raw mut (resp))) as *mut ipa_wlan_opt_dp_add_filter_resp_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    memset((((((&raw mut (ind))) as *mut ipa_wlan_opt_dp_add_filter_complt_ind_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    memcpy((((((&raw mut (*(ipa3_qmi_ctx)).client_sq)) as *mut sockaddr_qrtr)) as *mut core::ffi::c_void), ((sq) as *const core::ffi::c_void), (12u64));
    rc = ((qmi_send_response(qmi_handle, sq, txn, (80 as i32), (((7 as i32)) as u64), (((((&raw mut (ipa_wlan_opt_dp_add_filter_resp_msg_data_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (resp))) as *mut ipa_wlan_opt_dp_add_filter_resp_msg_v01)) as *const core::ffi::c_void))) as i32);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d add_ctrl_filter_req: filter_idx %x, iptype %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_add_ctrl_filter_req\0".as_ptr()) as *const u8), (1987 as i32), (*(req)).filter_idx, (*(req)).ip_type);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d add_ctrl_filter_req: filter_idx %x, iptype %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_add_ctrl_filter_req\0".as_ptr()) as *const u8), (1987 as i32), (*(req)).filter_idx, (*(req)).ip_type);
            }
        }
    }
    {
        let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
        let mut ret: i32 = 0 as i32;
        snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d add_ctrl_filter_req: filter_idx %x, iptype %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_add_ctrl_filter_req\0".as_ptr()) as *const u8), (1989 as i32), (*(req)).filter_idx, (*(req)).ip_type);
        ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
    }
    rc = ipa_wdi_opt_dpath_add_ctrl_filter_req(req, (((&raw mut (ind))) as *mut ipa_wlan_opt_dp_add_filter_complt_ind_msg_v01));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d qmi_snd_rsp: ctrl_flt_idx %x, ctrl_flt_hdl%d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_add_ctrl_filter_req\0".as_ptr()) as *const u8), (1995 as i32), (ind).filter_idx, (ind).filter_handle);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d qmi_snd_rsp: ctrl_flt_idx %x, ctrl_flt_hdl%d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_add_ctrl_filter_req\0".as_ptr()) as *const u8), (1995 as i32), (ind).filter_idx, (ind).filter_handle);
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d qmi_snd_rsp: result %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_add_ctrl_filter_req\0".as_ptr()) as *const u8), (1998 as i32), ((((ind).filter_add_status).result) as i32), ((((ind).filter_add_status).error) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d qmi_snd_rsp: result %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_add_ctrl_filter_req\0".as_ptr()) as *const u8), (1998 as i32), ((((ind).filter_add_status).result) as i32), ((((ind).filter_add_status).error) as i32));
            }
        }
    }
    {
        let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
        let mut ret: i32 = 0 as i32;
        snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d qmi_snd_rsp: ctrl_flt_idx %x, ctrl_flt_hdl %d, result %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_add_ctrl_filter_req\0".as_ptr()) as *const u8), (2002 as i32), (ind).filter_idx, (ind).filter_handle, ((((ind).filter_add_status).result) as i32), ((((ind).filter_add_status).error) as i32));
        ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
    }
    rc = ((qmi_send_indication(qmi_handle, (((&raw mut (*(ipa3_qmi_ctx)).client_sq)) as *mut sockaddr_qrtr), (80 as i32), (((21 as i32)) as u64), (((((&raw mut (ipa_wlan_opt_dp_add_filter_complt_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (ind))) as *mut ipa_wlan_opt_dp_add_filter_complt_ind_msg_v01)) as *const core::ffi::c_void))) as i32);
    if ((rc) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Add  filter rules failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_add_ctrl_filter_req\0".as_ptr()) as *const u8), (2012 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Add  filter rules failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_add_ctrl_filter_req\0".as_ptr()) as *const u8), (2012 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Add  filter rules failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_add_ctrl_filter_req\0".as_ptr()) as *const u8), (2012 as i32));
                }
            }
        }
        {
            let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
            let mut ret: i32 = 0 as i32;
            snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d Add  filter rules failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_add_ctrl_filter_req\0".as_ptr()) as *const u8), (2013 as i32));
            ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
        }
    } else {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Replied to add filter request\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_add_ctrl_filter_req\0".as_ptr()) as *const u8), (2016 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Replied to add filter request\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_add_ctrl_filter_req\0".as_ptr()) as *const u8), (2016 as i32));
            }
        }
    }
}

// source line 2019
unsafe extern "C" fn ipa3_handle_ipa_wlan_opt_dp_remove_ctrl_filter_req(mut qmi_handle: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut decoded_msg: *const core::ffi::c_void) {
    let mut resp: ipa_wlan_opt_dp_remove_filter_resp_msg_v01 = core::mem::zeroed::<ipa_wlan_opt_dp_remove_filter_resp_msg_v01>();
    let mut ind: ipa_wlan_opt_dp_remove_filter_complt_ind_msg_v01 = core::mem::zeroed::<ipa_wlan_opt_dp_remove_filter_complt_ind_msg_v01>();
    let mut req: *mut ipa_wlan_opt_dp_remove_filter_req_msg_v01 = ((decoded_msg) as *mut ipa_wlan_opt_dp_remove_filter_req_msg_v01);
    let mut rc: i32 = (0 as i32);
    memset((((((&raw mut (resp))) as *mut ipa_wlan_opt_dp_remove_filter_resp_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    memset((((((&raw mut (ind))) as *mut ipa_wlan_opt_dp_remove_filter_complt_ind_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (8u64));
    memcpy((((((&raw mut (*(ipa3_qmi_ctx)).client_sq)) as *mut sockaddr_qrtr)) as *mut core::ffi::c_void), ((sq) as *const core::ffi::c_void), (12u64));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d remove_filter_req: filter_idx %x, filter_hdl %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_remove_ctrl_filter_req\0".as_ptr()) as *const u8), (2037 as i32), (*(req)).filter_idx, (*(req)).filter_handle);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d remove_filter_req: filter_idx %x, filter_hdl %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_remove_ctrl_filter_req\0".as_ptr()) as *const u8), (2037 as i32), (*(req)).filter_idx, (*(req)).filter_handle);
            }
        }
    }
    {
        let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
        let mut ret: i32 = 0 as i32;
        snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d remove_filter_req: filter_idx %x, filter_hdl %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_remove_ctrl_filter_req\0".as_ptr()) as *const u8), (2039 as i32), (*(req)).filter_idx, (*(req)).filter_handle);
        ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
    }
    rc = ((qmi_send_response(qmi_handle, sq, txn, (81 as i32), (((7 as i32)) as u64), (((((&raw mut (ipa_wlan_opt_dp_remove_filter_resp_msg_data_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (resp))) as *mut ipa_wlan_opt_dp_remove_filter_resp_msg_v01)) as *const core::ffi::c_void))) as i32);
    rc = ipa_wdi_opt_dpath_remove_ctrl_filter_req(req, (((&raw mut (ind))) as *mut ipa_wlan_opt_dp_remove_filter_complt_ind_msg_v01));
    if ((rc) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Remove filter rules failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_remove_ctrl_filter_req\0".as_ptr()) as *const u8), (2051 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Remove filter rules failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_remove_ctrl_filter_req\0".as_ptr()) as *const u8), (2051 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Remove filter rules failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_remove_ctrl_filter_req\0".as_ptr()) as *const u8), (2051 as i32));
                }
            }
        }
        {
            let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
            let mut ret: i32 = 0 as i32;
            snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d Remove filter rules failed\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_remove_ctrl_filter_req\0".as_ptr()) as *const u8), (2052 as i32));
            ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
        }
        qmi_send_indication(ipa3_svc_handle, (((&raw mut (*(ipa3_qmi_ctx)).client_sq)) as *mut sockaddr_qrtr), (81 as i32), (((14 as i32)) as u64), (((((&raw mut (ipa_wlan_opt_dp_remove_ctrl_filter_complt_ind_msg_data_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (ind))) as *mut ipa_wlan_opt_dp_remove_filter_complt_ind_msg_v01)) as *const core::ffi::c_void));
    } else {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Replied to remove filter request\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_remove_ctrl_filter_req\0".as_ptr()) as *const u8), (2060 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Replied to remove filter request\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_ipa_wlan_opt_dp_remove_ctrl_filter_req\0".as_ptr()) as *const u8), (2060 as i32));
            }
        }
    }
}

// source line 2063
unsafe extern "C" fn ipa3_q6_clnt_svc_arrive(mut work: *mut work_struct) {
    let mut rc: i32 = 0 as i32;
    let mut ind: ipa_master_driver_init_complt_ind_msg_v01 = core::mem::zeroed::<ipa_master_driver_init_complt_ind_msg_v01>();
    if core::hint::unlikely((!(!(ipa_q6_clnt).is_null()))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Invalid q6 clnt.Ignore sending ind.\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2069 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Invalid q6 clnt.Ignore sending ind.\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2069 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Invalid q6 clnt.Ignore sending ind.\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2069 as i32));
                }
            }
        }
        return;
    }
    rc = kernel_connect((*(ipa_q6_clnt)).sock, (((((&raw mut (*(ipa3_qmi_ctx)).server_sq)) as *mut sockaddr_qrtr)) as *mut sockaddr_unsized), (((12u64)) as i32), (0 as i32));
    if ((rc) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Couldnt connect Server\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2079 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Couldnt connect Server\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2079 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Couldnt connect Server\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2079 as i32));
                }
            }
        }
        return;
    }
    if (!(send_qmi_init_q6)) {
        return;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Q6 QMI service available now\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2086 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Q6 QMI service available now\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2086 as i32));
            }
        }
    }
    if ipa3_is_apq() {
        ipa3_qmi_modem_init_fin = ((1 as i32)) != 0;
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d QMI-client complete, ipa3_qmi_modem_init_fin : %d\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2090 as i32), ((ipa3_qmi_modem_init_fin) as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI-client complete, ipa3_qmi_modem_init_fin : %d\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2090 as i32), ((ipa3_qmi_modem_init_fin) as i32));
                }
            }
        }
        return;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d send ipa3_qmi_init_modem_send_sync_msg to modem\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2095 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d send ipa3_qmi_init_modem_send_sync_msg to modem\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2095 as i32));
            }
        }
    }
    rc = ipa3_qmi_init_modem_send_sync_msg();
    {
        { {
}
_printk(((b"\x013ipa-wan %s:%d send ipa3_qmi_init_modem_send_sync_msg to modem rc:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2097 as i32), rc) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d send ipa3_qmi_init_modem_send_sync_msg to modem rc:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2097 as i32), rc);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d send ipa3_qmi_init_modem_send_sync_msg to modem rc:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2097 as i32), rc);
            }
        }
    }
    if ((((((((((rc) == (((102 as i32)).wrapping_neg()))) || (((rc) == (((19 as i32)).wrapping_neg()))))) || (((rc) == (((104 as i32)).wrapping_neg()))))) || (((rc) == (((5 as i32)).wrapping_neg()))))) || (((((rc) != ((0 as i32)))) && ((atomic_read((((((&raw mut (*(ipa3_ctx)).is_ssr)) as *mut atomic_t)) as *const atomic_t))) != 0)))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d ipa3_qmi_init_modem_send_sync_msg failed due to SSR!\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2101 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ipa3_qmi_init_modem_send_sync_msg failed due to SSR!\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2101 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ipa3_qmi_init_modem_send_sync_msg failed due to SSR!\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2101 as i32));
                }
            }
        }
        mutex_lock((((&raw mut (ipa3_qmi_lock))) as *mut mutex));
        if ((ipa_q6_clnt) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qmi_handle))) {
            qmi_handle_release(ipa_q6_clnt);
            vfree(((ipa_q6_clnt) as *const core::ffi::c_void));
            ipa_q6_clnt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmi_handle);
        }
        mutex_unlock((((&raw mut (ipa3_qmi_lock))) as *mut mutex));
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Exit from service arrive fun\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2110 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Exit from service arrive fun\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2110 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Exit from service arrive fun\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2110 as i32));
                }
            }
        }
        return;
    }
    if ((rc) != ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d ipa3_qmi_init_modem_send_sync_msg failed\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2115 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ipa3_qmi_init_modem_send_sync_msg failed\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2115 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ipa3_qmi_init_modem_send_sync_msg failed\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2115 as i32));
                }
            }
        }
        {
            __kabi_asm_ipam_ipa_qmi_service_210();
            {
                {
                }
                core::hint::unreachable_unchecked();
            }
        }
    }
    ipa3_qmi_modem_init_fin = ((1 as i32)) != 0;
    if ((((((*(ipa3_ctx)).apply_rg10_wa) as i32)) != 0) && (((((ipa3_modem_init_cmplt) as i32)) == ((1 as i32))))) {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d load uc related registers (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2129 as i32), ((ipa3_modem_init_cmplt) as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d load uc related registers (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2129 as i32), ((ipa3_modem_init_cmplt) as i32));
                }
            }
        }
        ipa3_uc_load_notify();
    }
    ipa3_q6_handshake_complete(first_time_handshake);
    first_time_handshake = ((1 as i32)) != 0;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d complete, ipa3_qmi_modem_init_fin : %d\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2137 as i32), ((ipa3_qmi_modem_init_fin) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d complete, ipa3_qmi_modem_init_fin : %d\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2137 as i32), ((ipa3_qmi_modem_init_fin) as i32));
            }
        }
    }
    if ipa3_qmi_indication_fin {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d send indication to modem (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2141 as i32), ((ipa3_qmi_indication_fin) as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d send indication to modem (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2141 as i32), ((ipa3_qmi_indication_fin) as i32));
                }
            }
        }
        memset((((((&raw mut (ind))) as *mut ipa_master_driver_init_complt_ind_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (4u64));
        ((ind).master_driver_init_status).result = (0 as u16);
        if core::hint::unlikely((!(!(ipa3_svc_handle).is_null()))) {
            {
                { {
}
_printk(((b"\x013ipa-wan %s:%d Invalid svc handle.Ignore sending ind.\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2148 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Invalid svc handle.Ignore sending ind.\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2148 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Invalid svc handle.Ignore sending ind.\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2148 as i32));
                    }
                }
            }
            return;
        }
        rc = ((qmi_send_indication(ipa3_svc_handle, (((&raw mut (*(ipa3_qmi_ctx)).client_sq)) as *mut sockaddr_qrtr), (34 as i32), (((7 as i32)) as u64), (((((&raw mut (ipa3_master_driver_init_complt_ind_msg_data_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (ind))) as *mut ipa_master_driver_init_complt_ind_msg_v01)) as *const core::ffi::c_void))) as i32);
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ipa_qmi_service_client good\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2159 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ipa_qmi_service_client good\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2159 as i32));
                }
            }
        }
    } else {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d not send indication (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2162 as i32), ((ipa3_qmi_indication_fin) as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d not send indication (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2162 as i32), ((ipa3_qmi_indication_fin) as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d not send indication (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_arrive\0".as_ptr()) as *const u8), (2162 as i32), ((ipa3_qmi_indication_fin) as i32));
                }
            }
        }
    }
    send_qmi_init_q6 = ((0 as i32)) != 0;
}

// source line 2169
unsafe extern "C" fn ipa3_q6_clnt_svc_exit(mut work: *mut work_struct) {
    if ((ipa3_qmi_ctx) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_qmi_context))) {
        ((*(ipa3_qmi_ctx)).server_sq).sq_family = (0 as u16);
        ((*(ipa3_qmi_ctx)).server_sq).sq_node = (0 as u32);
        ((*(ipa3_qmi_ctx)).server_sq).sq_port = (0 as u32);
    }
}

// source line 2178
unsafe extern "C" fn ipa3_q6_clnt_svc_event_notify_svc_new(mut qmi: *mut qmi_handle, mut service: *mut qmi_service) -> i32 {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d QMI svc:%d vers:%d ins:%d node:%d port:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_event_notify_svc_new\0".as_ptr()) as *const u8), (2183 as i32), (*(service)).service, (*(service)).version, (*(service)).instance, (*(service)).node, (*(service)).port);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI svc:%d vers:%d ins:%d node:%d port:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_event_notify_svc_new\0".as_ptr()) as *const u8), (2183 as i32), (*(service)).service, (*(service)).version, (*(service)).instance, (*(service)).node, (*(service)).port);
            }
        }
    }
    if ((ipa3_qmi_ctx) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_qmi_context))) {
        ((*(ipa3_qmi_ctx)).server_sq).sq_family = (((42 as i32)) as u16);
        ((*(ipa3_qmi_ctx)).server_sq).sq_node = (*(service)).node;
        ((*(ipa3_qmi_ctx)).server_sq).sq_port = (*(service)).port;
    }
    if (!(workqueues_stopped)) {
        queue_delayed_work(ipa_clnt_req_workqueue, (((&raw mut (ipa3_work_svc_arrive))) as *mut delayed_work), (0 as u64));
    }
    return (0 as i32);
}

// source line 2197
unsafe extern "C" fn ipa3_q6_clnt_svc_event_notify_net_reset(mut qmi: *mut qmi_handle) {
    if (!(workqueues_stopped)) {
        queue_delayed_work(ipa_clnt_req_workqueue, (((&raw mut (ipa3_work_svc_exit))) as *mut delayed_work), (0 as u64));
    }
}

// source line 2204
unsafe extern "C" fn ipa3_q6_clnt_svc_event_notify_svc_exit(mut qmi: *mut qmi_handle, mut svc: *mut qmi_service) {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d QMI svc:%d vers:%d ins:%d node:%d port:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_event_notify_svc_exit\0".as_ptr()) as *const u8), (2208 as i32), (*(svc)).service, (*(svc)).version, (*(svc)).instance, (*(svc)).node, (*(svc)).port);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI svc:%d vers:%d ins:%d node:%d port:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_clnt_svc_event_notify_svc_exit\0".as_ptr()) as *const u8), (2208 as i32), (*(svc)).service, (*(svc)).version, (*(svc)).instance, (*(svc)).node, (*(svc)).port);
            }
        }
    }
    if (!(workqueues_stopped)) {
        queue_delayed_work(ipa_clnt_req_workqueue, (((&raw mut (ipa3_work_svc_exit))) as *mut delayed_work), (0 as u64));
    }
}

// source line 2373
unsafe extern "C" fn ipa3_qmi_service_init_worker(mut work: *mut work_struct) {
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_destroy_ipa_A7_svc_wq: {
        '__lbl_destroy_qmi_handle: {
            '__lbl_deregister_qmi_srv: {
                '__lbl_destroy_clnt_req_wq: {
                    '__lbl_destroy_qmi_client_handle: {
                        '__lbl_deregister_qmi_client: {
                            '__lbl_qmi_client_start: {
                                ipa3_qmi_ctx = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof((30184u64));
    {
    }
} else {
    _res = vzalloc_noprof((30184u64));
}
_res } }) as *mut ipa3_qmi_context);
                                if (!(!(ipa3_qmi_ctx).is_null())) {
                                    {
                                        { {
}
_printk(((b"\x013ipa-wan %s:%d Failed to allocate ipa3_qmi_ctx\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_service_init_worker\0".as_ptr()) as *const u8), (2380 as i32)) };
                                        {
                                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Failed to allocate ipa3_qmi_ctx\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_service_init_worker\0".as_ptr()) as *const u8), (2380 as i32));
                                            }
                                        }
                                        {
                                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Failed to allocate ipa3_qmi_ctx\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_service_init_worker\0".as_ptr()) as *const u8), (2380 as i32));
                                            }
                                        }
                                    }
                                    return;
                                }
                                if ipa3_is_apq() {
                                    {
                                        (0 as i32);
                                        {
                                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Only start IPA A7 QMI client\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_service_init_worker\0".as_ptr()) as *const u8), (2386 as i32));
                                            }
                                        }
                                        {
                                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Only start IPA A7 QMI client\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_service_init_worker\0".as_ptr()) as *const u8), (2386 as i32));
                                            }
                                        }
                                    }
                                    break '__lbl_qmi_client_start;
                                }
                                {
                                    (0 as i32);
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPA A7 QMI init OK :>>>>\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_service_init_worker\0".as_ptr()) as *const u8), (2391 as i32));
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPA A7 QMI init OK :>>>>\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_service_init_worker\0".as_ptr()) as *const u8), (2391 as i32));
                                        }
                                    }
                                }
                                (*(ipa3_qmi_ctx)).modem_cfg_emb_pipe_flt = ipa3_get_modem_cfg_emb_pipe_flt();
                                (*(ipa3_qmi_ctx)).num_ipa_offload_connection = (0 as i32);
                                ipa3_svc_handle = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = vzalloc_noprof((264u64));
    {
    }
} else {
    _res__1 = vzalloc_noprof((264u64));
}
_res__1 } }) as *mut qmi_handle);
                                if (!(!(ipa3_svc_handle).is_null())) {
                                    break '__lbl_destroy_ipa_A7_svc_wq;
                                }
                                rc = qmi_handle_init(ipa3_svc_handle, (((22685 as i32)) as u64), (((((&raw mut (server_ops))) as *mut qmi_ops)) as *const qmi_ops), (((((&raw mut (server_handlers))) as *mut qmi_msg_handler)) as *const qmi_msg_handler));
                                if ((rc) < ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x013ipa-wan %s:%d Initializing ipa_a5 svc failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_service_init_worker\0".as_ptr()) as *const u8), (2408 as i32), rc) };
                                        {
                                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Initializing ipa_a5 svc failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_service_init_worker\0".as_ptr()) as *const u8), (2408 as i32), rc);
                                            }
                                        }
                                        {
                                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Initializing ipa_a5 svc failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_service_init_worker\0".as_ptr()) as *const u8), (2408 as i32), rc);
                                            }
                                        }
                                    }
                                    break '__lbl_destroy_qmi_handle;
                                }
                                rc = qmi_add_server(ipa3_svc_handle, (((49 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
                                if ((rc) < ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x013ipa-wan %s:%d Registering ipa_a5 svc failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_service_init_worker\0".as_ptr()) as *const u8), (2419 as i32), rc) };
                                        {
                                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Registering ipa_a5 svc failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_service_init_worker\0".as_ptr()) as *const u8), (2419 as i32), rc);
                                            }
                                        }
                                        {
                                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Registering ipa_a5 svc failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_service_init_worker\0".as_ptr()) as *const u8), (2419 as i32), rc);
                                            }
                                        }
                                    }
                                    break '__lbl_deregister_qmi_srv;
                                }
                            } // label: qmi_client_start
                            ipa_clnt_req_workqueue = { { let mut _res__3: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"clnt_req\0".as_ptr()) as *mut u8));
    {
    }
} else {
    _res__3 = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"clnt_req\0".as_ptr()) as *mut u8));
}
_res__3 } };
                            if (!(!(ipa_clnt_req_workqueue).is_null())) {
                                {
                                    { {
}
_printk(((b"\x013ipa-wan %s:%d Creating clnt_req workqueue failed\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_service_init_worker\0".as_ptr()) as *const u8), (2427 as i32)) };
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Creating clnt_req workqueue failed\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_service_init_worker\0".as_ptr()) as *const u8), (2427 as i32));
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Creating clnt_req workqueue failed\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_service_init_worker\0".as_ptr()) as *const u8), (2427 as i32));
                                        }
                                    }
                                }
                                break '__lbl_deregister_qmi_srv;
                            }
                            ipa_q6_clnt = (({ { let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = vzalloc_noprof((264u64));
    {
    }
} else {
    _res__5 = vzalloc_noprof((264u64));
}
_res__5 } }) as *mut qmi_handle);
                            if (!(!(ipa_q6_clnt).is_null())) {
                                break '__lbl_destroy_clnt_req_wq;
                            }
                            rc = qmi_handle_init(ipa_q6_clnt, (((22685 as i32)) as u64), (((((&raw mut (client_ops))) as *mut qmi_ops)) as *const qmi_ops), (((((&raw mut (client_handlers))) as *mut qmi_msg_handler)) as *const qmi_msg_handler));
                            if ((rc) < ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x013ipa-wan %s:%d Creating clnt handle failed\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_service_init_worker\0".as_ptr()) as *const u8), (2443 as i32)) };
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Creating clnt handle failed\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_service_init_worker\0".as_ptr()) as *const u8), (2443 as i32));
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Creating clnt handle failed\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_service_init_worker\0".as_ptr()) as *const u8), (2443 as i32));
                                        }
                                    }
                                }
                                break '__lbl_destroy_qmi_client_handle;
                            }
                            rc = qmi_add_lookup(ipa_q6_clnt, (((49 as i32)) as u32), (((1 as i32)) as u32), (((2 as i32)) as u32));
                            if ((rc) < ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x013ipa-wan %s:%d Adding Q6 Svc failed\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_service_init_worker\0".as_ptr()) as *const u8), (2453 as i32)) };
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Adding Q6 Svc failed\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_service_init_worker\0".as_ptr()) as *const u8), (2453 as i32));
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Adding Q6 Svc failed\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_service_init_worker\0".as_ptr()) as *const u8), (2453 as i32));
                                        }
                                    }
                                }
                                break '__lbl_deregister_qmi_client;
                            }
                            {
                                (0 as i32);
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d wait service available\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_service_init_worker\0".as_ptr()) as *const u8), (2458 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d wait service available\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_service_init_worker\0".as_ptr()) as *const u8), (2458 as i32));
                                    }
                                }
                            }
                            return;
                        } // label: deregister_qmi_client
                        qmi_handle_release(ipa_q6_clnt);
                    } // label: destroy_qmi_client_handle
                    vfree(((ipa_q6_clnt) as *const core::ffi::c_void));
                    ipa_q6_clnt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmi_handle);
                } // label: destroy_clnt_req_wq
                destroy_workqueue(ipa_clnt_req_workqueue);
                ipa_clnt_req_workqueue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
            } // label: deregister_qmi_srv
            if (!(ipa3_is_apq())) {
                qmi_handle_release(ipa3_svc_handle);
            }
        } // label: destroy_qmi_handle
        vfree(((ipa3_qmi_ctx) as *const core::ffi::c_void));
    } // label: destroy_ipa_A7_svc_wq
    if (!(ipa3_is_apq())) {
        vfree(((ipa3_svc_handle) as *const core::ffi::c_void));
        ipa3_svc_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmi_handle);
    }
    ipa3_qmi_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_qmi_context);
}

// source line 2482
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_qmi_service_init(mut wan_platform_type: u32) -> i32 {
    ipa_wan_platform = wan_platform_type;
    ipa3_qmi_modem_init_fin = ((0 as i32)) != 0;
    ipa3_qmi_indication_fin = ((0 as i32)) != 0;
    ipa3_modem_init_cmplt = ((0 as i32)) != 0;
    send_qmi_init_q6 = ((1 as i32)) != 0;
    workqueues_stopped = ((0 as i32)) != 0;
    if (!(!(ipa3_svc_handle).is_null())) {
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            {
                __init_work((((&raw mut (ipa3_qmi_service_init_work))) as *mut work_struct), (0 as i32));
                (*((((&raw mut (ipa3_qmi_service_init_work))) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (ipa3_qmi_service_init_work))) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (ipa3_qmi_service_init_work))) as *mut work_struct))).func = Some(ipa3_qmi_service_init_worker);
            }
        }
        schedule_work((((&raw mut (ipa3_qmi_service_init_work))) as *mut work_struct));
    }
    return (0 as i32);
}

// source line 2499
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_qmi_service_exit() {
    workqueues_stopped = ((1 as i32)) != 0;
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Entry\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_service_exit\0".as_ptr()) as *const u8), (2504 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Entry\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_service_exit\0".as_ptr()) as *const u8), (2504 as i32));
                }
            }
        }
    }
    if ((ipa3_svc_handle) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qmi_handle))) {
        qmi_handle_release(ipa3_svc_handle);
        vfree(((ipa3_svc_handle) as *const core::ffi::c_void));
        ipa3_svc_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmi_handle);
    }
    mutex_lock((((&raw mut (ipa3_qmi_lock))) as *mut mutex));
    if ((ipa_q6_clnt) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qmi_handle))) {
        qmi_handle_release(ipa_q6_clnt);
        vfree(((ipa_q6_clnt) as *const core::ffi::c_void));
        ipa_q6_clnt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmi_handle);
        mutex_unlock((((&raw mut (ipa3_qmi_lock))) as *mut mutex));
        if !(ipa_clnt_req_workqueue).is_null() {
            destroy_workqueue(ipa_clnt_req_workqueue);
            ipa_clnt_req_workqueue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
        }
        mutex_lock((((&raw mut (ipa3_qmi_lock))) as *mut mutex));
    }
    if ((ipa3_qmi_ctx) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_qmi_context))) {
        vfree(((ipa3_qmi_ctx) as *const core::ffi::c_void));
        ipa3_qmi_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_qmi_context);
    }
    mutex_unlock((((&raw mut (ipa3_qmi_lock))) as *mut mutex));
    ipa3_qmi_modem_init_fin = ((0 as i32)) != 0;
    ipa3_qmi_indication_fin = ((0 as i32)) != 0;
    ipa3_modem_init_cmplt = ((0 as i32)) != 0;
    send_qmi_init_q6 = ((1 as i32)) != 0;
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Exit\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_service_exit\0".as_ptr()) as *const u8), (2537 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Exit\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_service_exit\0".as_ptr()) as *const u8), (2537 as i32));
                }
            }
        }
    }
}

// source line 2540
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_qmi_stop_workqueues() {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Stopping all QMI workqueues\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_stop_workqueues\0".as_ptr()) as *const u8), (2542 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Stopping all QMI workqueues\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_stop_workqueues\0".as_ptr()) as *const u8), (2542 as i32));
            }
        }
    }
    workqueues_stopped = ((1 as i32)) != 0;
    cancel_delayed_work((((&raw mut (ipa3_work_svc_arrive))) as *mut delayed_work));
    cancel_delayed_work((((&raw mut (ipa3_work_svc_exit))) as *mut delayed_work));
}

// source line 2553
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_vote_for_bus_bw(mut bw_mbps: *mut u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Bus BW is %d\n\0".as_ptr()) as *const u8), ((b"ipa3_vote_for_bus_bw\0".as_ptr()) as *const u8), (2557 as i32), (*(bw_mbps)));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Bus BW is %d\n\0".as_ptr()) as *const u8), ((b"ipa3_vote_for_bus_bw\0".as_ptr()) as *const u8), (2557 as i32), (*(bw_mbps)));
            }
        }
    }
    if ((bw_mbps) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Bus BW is invalid\n\0".as_ptr()) as *const u8), ((b"ipa3_vote_for_bus_bw\0".as_ptr()) as *const u8), (2560 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Bus BW is invalid\n\0".as_ptr()) as *const u8), ((b"ipa3_vote_for_bus_bw\0".as_ptr()) as *const u8), (2560 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Bus BW is invalid\n\0".as_ptr()) as *const u8), ((b"ipa3_vote_for_bus_bw\0".as_ptr()) as *const u8), (2560 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ret = ipa3_wwan_set_modem_perf_profile((((*(bw_mbps))) as i32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013ipa-wan %s:%d Failed to set perf profile to BW %u\n\0".as_ptr()) as *const u8), ((b"ipa3_vote_for_bus_bw\0".as_ptr()) as *const u8), (2567 as i32), (*(bw_mbps))) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Failed to set perf profile to BW %u\n\0".as_ptr()) as *const u8), ((b"ipa3_vote_for_bus_bw\0".as_ptr()) as *const u8), (2567 as i32), (*(bw_mbps)));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Failed to set perf profile to BW %u\n\0".as_ptr()) as *const u8), ((b"ipa3_vote_for_bus_bw\0".as_ptr()) as *const u8), (2567 as i32), (*(bw_mbps)));
            }
        }
    } else {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Succeeded to set perf profile to BW %u\n\0".as_ptr()) as *const u8), ((b"ipa3_vote_for_bus_bw\0".as_ptr()) as *const u8), (2570 as i32), (*(bw_mbps)));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Succeeded to set perf profile to BW %u\n\0".as_ptr()) as *const u8), ((b"ipa3_vote_for_bus_bw\0".as_ptr()) as *const u8), (2570 as i32), (*(bw_mbps)));
            }
        }
    }
    return ret;
}

// source line 2575
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_qmi_get_data_stats(mut req: *mut ipa_get_data_stats_req_msg_v01, mut resp: *mut ipa_get_data_stats_resp_msg_v01) -> i32 {
    let mut req_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut resp_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut rc: i32 = 0 as i32;
    (req_desc).max_msg_len = (11 as i32);
    (req_desc).msg_id = (((48 as i32)) as u16);
    (req_desc).ei_array = (((&raw mut (ipa3_get_data_stats_req_msg_data_v01_ei))) as *mut qmi_elem_info);
    (resp_desc).max_msg_len = (2234 as i32);
    (resp_desc).msg_id = (((48 as i32)) as u16);
    (resp_desc).ei_array = (((&raw mut (ipa3_get_data_stats_resp_msg_data_v01_ei))) as *mut qmi_elem_info);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Sending QMI_IPA_GET_DATA_STATS_REQ_V01\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_get_data_stats\0".as_ptr()) as *const u8), (2589 as i32));
            }
        }
    }
    if core::hint::unlikely((!(!(ipa_q6_clnt).is_null()))) {
        return ((110 as i32)).wrapping_neg();
    }
    rc = ipa3_qmi_send_req_wait(ipa_q6_clnt, (((&raw mut (req_desc))) as *mut ipa_msg_desc), ((req) as *mut core::ffi::c_void), (((&raw mut (resp_desc))) as *mut ipa_msg_desc), ((resp) as *mut core::ffi::c_void), (((5000 as i32)) as u64));
    if ((rc) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_get_data_stats\0".as_ptr()) as *const u8), (2601 as i32), (48 as i32), rc) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_get_data_stats\0".as_ptr()) as *const u8), (2601 as i32), (48 as i32), rc);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_get_data_stats\0".as_ptr()) as *const u8), (2601 as i32), (48 as i32), rc);
                }
            }
        }
        return rc;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI_IPA_GET_DATA_STATS_RESP_V01 received\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_get_data_stats\0".as_ptr()) as *const u8), (2605 as i32));
            }
        }
    }
    return ipa3_check_qmi_response(rc, (48 as i32), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32), ((b"ipa_get_data_stats_resp_msg_v01\0".as_ptr()) as *mut u8));
}

// source line 2612
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_qmi_get_network_stats(mut req: *mut ipa_get_apn_data_stats_req_msg_v01, mut resp: *mut ipa_get_apn_data_stats_resp_msg_v01) -> i32 {
    let mut req_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut resp_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut rc: i32 = 0 as i32;
    (req_desc).max_msg_len = (36 as i32);
    (req_desc).msg_id = (((49 as i32)) as u16);
    (req_desc).ei_array = (((&raw mut (ipa3_get_apn_data_stats_req_msg_data_v01_ei))) as *mut qmi_elem_info);
    (resp_desc).max_msg_len = (299 as i32);
    (resp_desc).msg_id = (((49 as i32)) as u16);
    (resp_desc).ei_array = (((&raw mut (ipa3_get_apn_data_stats_resp_msg_data_v01_ei))) as *mut qmi_elem_info);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Sending QMI_IPA_GET_APN_DATA_STATS_REQ_V01\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_get_network_stats\0".as_ptr()) as *const u8), (2626 as i32));
            }
        }
    }
    if core::hint::unlikely((!(!(ipa_q6_clnt).is_null()))) {
        return ((110 as i32)).wrapping_neg();
    }
    rc = ipa3_qmi_send_req_wait(ipa_q6_clnt, (((&raw mut (req_desc))) as *mut ipa_msg_desc), ((req) as *mut core::ffi::c_void), (((&raw mut (resp_desc))) as *mut ipa_msg_desc), ((resp) as *mut core::ffi::c_void), (((5000 as i32)) as u64));
    if ((rc) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_get_network_stats\0".as_ptr()) as *const u8), (2638 as i32), (49 as i32), rc) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_get_network_stats\0".as_ptr()) as *const u8), (2638 as i32), (49 as i32), rc);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_get_network_stats\0".as_ptr()) as *const u8), (2638 as i32), (49 as i32), rc);
                }
            }
        }
        return rc;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI_IPA_GET_APN_DATA_STATS_RESP_V01 received\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_get_network_stats\0".as_ptr()) as *const u8), (2642 as i32));
            }
        }
    }
    return ipa3_check_qmi_response(rc, (49 as i32), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32), ((b"ipa_get_apn_data_stats_req_msg_v01\0".as_ptr()) as *mut u8));
}

// source line 2649
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_qmi_set_data_quota(mut req: *mut ipa_set_data_usage_quota_req_msg_v01) -> i32 {
    let mut resp: ipa_set_data_usage_quota_resp_msg_v01 = core::mem::zeroed::<ipa_set_data_usage_quota_resp_msg_v01>();
    let mut req_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut resp_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut rc: i32 = 0 as i32;
    memset((((((&raw mut (resp))) as *mut ipa_set_data_usage_quota_resp_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    (req_desc).max_msg_len = (200 as i32);
    (req_desc).msg_id = (((50 as i32)) as u16);
    (req_desc).ei_array = (((&raw mut (ipa3_set_data_usage_quota_req_msg_data_v01_ei))) as *mut qmi_elem_info);
    (resp_desc).max_msg_len = (7 as i32);
    (resp_desc).msg_id = (((50 as i32)) as u16);
    (resp_desc).ei_array = (((&raw mut (ipa3_set_data_usage_quota_resp_msg_data_v01_ei))) as *mut qmi_elem_info);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Sending QMI_IPA_SET_DATA_USAGE_QUOTA_REQ_V01\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_set_data_quota\0".as_ptr()) as *const u8), (2666 as i32));
            }
        }
    }
    if core::hint::unlikely((!(!(ipa_q6_clnt).is_null()))) {
        return ((110 as i32)).wrapping_neg();
    }
    rc = ipa3_qmi_send_req_wait(ipa_q6_clnt, (((&raw mut (req_desc))) as *mut ipa_msg_desc), ((req) as *mut core::ffi::c_void), (((&raw mut (resp_desc))) as *mut ipa_msg_desc), (((((&raw mut (resp))) as *mut ipa_set_data_usage_quota_resp_msg_v01)) as *mut core::ffi::c_void), (((5000 as i32)) as u64));
    if ((rc) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_set_data_quota\0".as_ptr()) as *const u8), (2677 as i32), (50 as i32), rc) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_set_data_quota\0".as_ptr()) as *const u8), (2677 as i32), (50 as i32), rc);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_set_data_quota\0".as_ptr()) as *const u8), (2677 as i32), (50 as i32), rc);
                }
            }
        }
        return rc;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI_IPA_SET_DATA_USAGE_QUOTA_RESP_V01 received\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_set_data_quota\0".as_ptr()) as *const u8), (2681 as i32));
            }
        }
    }
    return ipa3_check_qmi_response(rc, (50 as i32), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32), ((b"ipa_set_data_usage_quota_req_msg_v01\0".as_ptr()) as *mut u8));
}

// source line 2688
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_qmi_set_aggr_info(mut aggr_enum_type: i32) -> i32 {
    let mut resp: ipa_mhi_prime_aggr_info_resp_msg_v01 = core::mem::zeroed::<ipa_mhi_prime_aggr_info_resp_msg_v01>();
    let mut req_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut resp_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut rc: i32 = 0 as i32;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d sending aggr_info_request\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_set_aggr_info\0".as_ptr()) as *const u8), (2694 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d sending aggr_info_request\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_set_aggr_info\0".as_ptr()) as *const u8), (2694 as i32));
            }
        }
    }
    ((*((((&raw mut (aggr_req).aggr_info)) as *mut ipa_mhi_prime_aggr_info_type_v01)).wrapping_offset(((1 as i32)) as isize))).aggr_type = aggr_enum_type;
    ((*((((&raw mut (aggr_req).aggr_info)) as *mut ipa_mhi_prime_aggr_info_type_v01)).wrapping_offset(((1 as i32)) as isize))).bytes_count = (((*(ipa3_ctx)).mpm_teth_aggr_size) as u32);
    ((*((((&raw mut (aggr_req).aggr_info)) as *mut ipa_mhi_prime_aggr_info_type_v01)).wrapping_offset(((2 as i32)) as isize))).aggr_type = aggr_enum_type;
    ((*((((&raw mut (aggr_req).aggr_info)) as *mut ipa_mhi_prime_aggr_info_type_v01)).wrapping_offset(((3 as i32)) as isize))).aggr_type = aggr_enum_type;
    ((*((((&raw mut (aggr_req).aggr_info)) as *mut ipa_mhi_prime_aggr_info_type_v01)).wrapping_offset(((4 as i32)) as isize))).aggr_type = aggr_enum_type;
    memset((((((&raw mut (resp))) as *mut ipa_mhi_prime_aggr_info_resp_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    (req_desc).max_msg_len = (631 as i32);
    (req_desc).msg_id = (((64 as i32)) as u16);
    (req_desc).ei_array = (((&raw mut (ipa_mhi_prime_aggr_info_req_msg_v01_ei))) as *mut qmi_elem_info);
    (resp_desc).max_msg_len = (7 as i32);
    (resp_desc).msg_id = (((64 as i32)) as u16);
    (resp_desc).ei_array = (((&raw mut (ipa_mhi_prime_aggr_info_resp_msg_v01_ei))) as *mut qmi_elem_info);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Sending QMI_IPA_MHI_PRIME_AGGR_INFO_REQ_V01(%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_set_aggr_info\0".as_ptr()) as *const u8), (2715 as i32), aggr_enum_type);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Sending QMI_IPA_MHI_PRIME_AGGR_INFO_REQ_V01(%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_set_aggr_info\0".as_ptr()) as *const u8), (2715 as i32), aggr_enum_type);
            }
        }
    }
    if core::hint::unlikely((!(!(ipa_q6_clnt).is_null()))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d  ipa_q6_clnt not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_set_aggr_info\0".as_ptr()) as *const u8), (2717 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d  ipa_q6_clnt not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_set_aggr_info\0".as_ptr()) as *const u8), (2717 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d  ipa_q6_clnt not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_set_aggr_info\0".as_ptr()) as *const u8), (2717 as i32));
                }
            }
        }
        return ((110 as i32)).wrapping_neg();
    }
    rc = ipa3_qmi_send_req_wait(ipa_q6_clnt, (((&raw mut (req_desc))) as *mut ipa_msg_desc), (((((&raw mut (aggr_req))) as *mut ipa_mhi_prime_aggr_info_req_msg_v01)) as *mut core::ffi::c_void), (((&raw mut (resp_desc))) as *mut ipa_msg_desc), (((((&raw mut (resp))) as *mut ipa_mhi_prime_aggr_info_resp_msg_v01)) as *mut core::ffi::c_void), (((5000 as i32)) as u64));
    if ((rc) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_set_aggr_info\0".as_ptr()) as *const u8), (2728 as i32), (50 as i32), rc) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_set_aggr_info\0".as_ptr()) as *const u8), (2728 as i32), (50 as i32), rc);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_set_aggr_info\0".as_ptr()) as *const u8), (2728 as i32), (50 as i32), rc);
                }
            }
        }
        return rc;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI_IPA_MHI_PRIME_AGGR_INFO_RESP_V01 received\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_set_aggr_info\0".as_ptr()) as *const u8), (2732 as i32));
            }
        }
    }
    return ipa3_check_qmi_response(rc, (50 as i32), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32), ((b"ipa_mhi_prime_aggr_info_req_msg_v01\0".as_ptr()) as *mut u8));
}

// source line 2739
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_qmi_req_ind(mut bw_reg: bool) -> i32 {
    let mut req: ipa_indication_reg_req_msg_v01 = core::mem::zeroed::<ipa_indication_reg_req_msg_v01>();
    let mut resp: ipa_indication_reg_resp_msg_v01 = core::mem::zeroed::<ipa_indication_reg_resp_msg_v01>();
    let mut req_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut resp_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut rc: i32 = 0 as i32;
    memset((((((&raw mut (req))) as *mut ipa_indication_reg_req_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (10u64));
    memset((((((&raw mut (resp))) as *mut ipa_indication_reg_resp_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    (req).bw_change_ind_valid = (((1 as i32)) as u8);
    (req).bw_change_ind = ((bw_reg) as u8);
    (req_desc).max_msg_len = (16 as i32);
    (req_desc).msg_id = (((32 as i32)) as u16);
    (req_desc).ei_array = (((&raw mut (ipa3_indication_reg_req_msg_data_v01_ei))) as *mut qmi_elem_info);
    (resp_desc).max_msg_len = (7 as i32);
    (resp_desc).msg_id = (((32 as i32)) as u16);
    (resp_desc).ei_array = (((&raw mut (ipa3_indication_reg_resp_msg_data_v01_ei))) as *mut qmi_elem_info);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Sending QMI_IPA_INDICATION_REGISTER_REQ_V01\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_req_ind\0".as_ptr()) as *const u8), (2762 as i32));
            }
        }
    }
    if core::hint::unlikely((!(!(ipa_q6_clnt).is_null()))) {
        return ((110 as i32)).wrapping_neg();
    }
    rc = ipa3_qmi_send_req_wait(ipa_q6_clnt, (((&raw mut (req_desc))) as *mut ipa_msg_desc), (((((&raw mut (req))) as *mut ipa_indication_reg_req_msg_v01)) as *mut core::ffi::c_void), (((&raw mut (resp_desc))) as *mut ipa_msg_desc), (((((&raw mut (resp))) as *mut ipa_indication_reg_resp_msg_v01)) as *mut core::ffi::c_void), (((5000 as i32)) as u64));
    if ((rc) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_req_ind\0".as_ptr()) as *const u8), (2773 as i32), (32 as i32), rc) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_req_ind\0".as_ptr()) as *const u8), (2773 as i32), (32 as i32), rc);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_req_ind\0".as_ptr()) as *const u8), (2773 as i32), (32 as i32), rc);
                }
            }
        }
        return rc;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI_IPA_INDICATION_REGISTER_RESP_V01 received\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_req_ind\0".as_ptr()) as *const u8), (2777 as i32));
            }
        }
    }
    return ipa3_check_qmi_response(rc, (32 as i32), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32), ((b"ipa_indication_reg_req_msg_v01\0".as_ptr()) as *mut u8));
}

// source line 2784
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_qmi_stop_data_quota(mut req: *mut ipa_stop_data_usage_quota_req_msg_v01) -> i32 {
    let mut resp: ipa_stop_data_usage_quota_resp_msg_v01 = core::mem::zeroed::<ipa_stop_data_usage_quota_resp_msg_v01>();
    let mut req_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut resp_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut rc: i32 = 0 as i32;
    memset((((((&raw mut (resp))) as *mut ipa_stop_data_usage_quota_resp_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    (req_desc).max_msg_len = (8 as i32);
    (req_desc).msg_id = (((52 as i32)) as u16);
    (req_desc).ei_array = (((&raw mut (ipa3_stop_data_usage_quota_req_msg_data_v01_ei))) as *mut qmi_elem_info);
    (resp_desc).max_msg_len = (7 as i32);
    (resp_desc).msg_id = (((52 as i32)) as u16);
    (resp_desc).ei_array = (((&raw mut (ipa3_stop_data_usage_quota_resp_msg_data_v01_ei))) as *mut qmi_elem_info);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Sending QMI_IPA_STOP_DATA_USAGE_QUOTA_REQ_V01\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_stop_data_quota\0".as_ptr()) as *const u8), (2802 as i32));
            }
        }
    }
    if core::hint::unlikely((!(!(ipa_q6_clnt).is_null()))) {
        return ((110 as i32)).wrapping_neg();
    }
    rc = ipa3_qmi_send_req_wait(ipa_q6_clnt, (((&raw mut (req_desc))) as *mut ipa_msg_desc), ((req) as *mut core::ffi::c_void), (((&raw mut (resp_desc))) as *mut ipa_msg_desc), (((((&raw mut (resp))) as *mut ipa_stop_data_usage_quota_resp_msg_v01)) as *mut core::ffi::c_void), (((5000 as i32)) as u64));
    if ((rc) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_stop_data_quota\0".as_ptr()) as *const u8), (2813 as i32), (52 as i32), rc) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_stop_data_quota\0".as_ptr()) as *const u8), (2813 as i32), (52 as i32), rc);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_stop_data_quota\0".as_ptr()) as *const u8), (2813 as i32), (52 as i32), rc);
                }
            }
        }
        return rc;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI_IPA_STOP_DATA_USAGE_QUOTA_RESP_V01 received\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_stop_data_quota\0".as_ptr()) as *const u8), (2817 as i32));
            }
        }
    }
    return ipa3_check_qmi_response(rc, (52 as i32), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32), ((b"ipa_stop_data_usage_quota_req_msg_v01\0".as_ptr()) as *mut u8));
}

// source line 2824
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_qmi_enable_per_client_stats(mut req: *mut ipa_enable_per_client_stats_req_msg_v01, mut resp: *mut ipa_enable_per_client_stats_resp_msg_v01) -> i32 {
    let mut req_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut resp_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut rc: i32 = (0 as i32);
    (req_desc).max_msg_len = (4 as i32);
    (req_desc).msg_id = (((56 as i32)) as u16);
    (req_desc).ei_array = (((&raw mut (ipa3_enable_per_client_stats_req_msg_data_v01_ei))) as *mut qmi_elem_info);
    (resp_desc).max_msg_len = (7 as i32);
    (resp_desc).msg_id = (((56 as i32)) as u16);
    (resp_desc).ei_array = (((&raw mut (ipa3_enable_per_client_stats_resp_msg_data_v01_ei))) as *mut qmi_elem_info);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Sending QMI_IPA_ENABLE_PER_CLIENT_STATS_REQ_V01\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_enable_per_client_stats\0".as_ptr()) as *const u8), (2845 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Sending QMI_IPA_ENABLE_PER_CLIENT_STATS_REQ_V01\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_enable_per_client_stats\0".as_ptr()) as *const u8), (2845 as i32));
            }
        }
    }
    if core::hint::unlikely((!(!(ipa_q6_clnt).is_null()))) {
        return ((110 as i32)).wrapping_neg();
    }
    rc = ipa3_qmi_send_req_wait(ipa_q6_clnt, (((&raw mut (req_desc))) as *mut ipa_msg_desc), ((req) as *mut core::ffi::c_void), (((&raw mut (resp_desc))) as *mut ipa_msg_desc), ((resp) as *mut core::ffi::c_void), (((5000 as i32)) as u64));
    if ((rc) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_enable_per_client_stats\0".as_ptr()) as *const u8), (2857 as i32), (56 as i32), rc) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_enable_per_client_stats\0".as_ptr()) as *const u8), (2857 as i32), (56 as i32), rc);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_enable_per_client_stats\0".as_ptr()) as *const u8), (2857 as i32), (56 as i32), rc);
                }
            }
        }
        return rc;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d QMI_IPA_ENABLE_PER_CLIENT_STATS_RESP_V01 received\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_enable_per_client_stats\0".as_ptr()) as *const u8), (2861 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI_IPA_ENABLE_PER_CLIENT_STATS_RESP_V01 received\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_enable_per_client_stats\0".as_ptr()) as *const u8), (2861 as i32));
            }
        }
    }
    return ipa3_check_qmi_response(rc, (56 as i32), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32), ((b"ipa3_qmi_enable_per_client_stats\0".as_ptr()) as *mut u8));
}

// source line 2868
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_qmi_get_per_client_packet_stats(mut req: *mut ipa_get_stats_per_client_req_msg_v01, mut resp: *mut ipa_get_stats_per_client_resp_msg_v01) -> i32 {
    let mut req_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut resp_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut rc: i32 = 0 as i32;
    (req_desc).max_msg_len = (18 as i32);
    (req_desc).msg_id = (((57 as i32)) as u16);
    (req_desc).ei_array = (((&raw mut (ipa3_get_stats_per_client_req_msg_data_v01_ei))) as *mut qmi_elem_info);
    (resp_desc).max_msg_len = (3595 as i32);
    (resp_desc).msg_id = (((57 as i32)) as u16);
    (resp_desc).ei_array = (((&raw mut (ipa3_get_stats_per_client_resp_msg_data_v01_ei))) as *mut qmi_elem_info);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Sending QMI_IPA_GET_STATS_PER_CLIENT_REQ_V01\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_get_per_client_packet_stats\0".as_ptr()) as *const u8), (2884 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Sending QMI_IPA_GET_STATS_PER_CLIENT_REQ_V01\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_get_per_client_packet_stats\0".as_ptr()) as *const u8), (2884 as i32));
            }
        }
    }
    if core::hint::unlikely((!(!(ipa_q6_clnt).is_null()))) {
        return ((110 as i32)).wrapping_neg();
    }
    rc = ipa3_qmi_send_req_wait(ipa_q6_clnt, (((&raw mut (req_desc))) as *mut ipa_msg_desc), ((req) as *mut core::ffi::c_void), (((&raw mut (resp_desc))) as *mut ipa_msg_desc), ((resp) as *mut core::ffi::c_void), (((5000 as i32)) as u64));
    if ((rc) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_get_per_client_packet_stats\0".as_ptr()) as *const u8), (2896 as i32), (57 as i32), rc) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_get_per_client_packet_stats\0".as_ptr()) as *const u8), (2896 as i32), (57 as i32), rc);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_get_per_client_packet_stats\0".as_ptr()) as *const u8), (2896 as i32), (57 as i32), rc);
                }
            }
        }
        return rc;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d QMI_IPA_GET_STATS_PER_CLIENT_RESP_V01 received\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_get_per_client_packet_stats\0".as_ptr()) as *const u8), (2900 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI_IPA_GET_STATS_PER_CLIENT_RESP_V01 received\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_get_per_client_packet_stats\0".as_ptr()) as *const u8), (2900 as i32));
            }
        }
    }
    return ipa3_check_qmi_response(rc, (57 as i32), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32), ((b"struct ipa_get_stats_per_client_req_msg_v01\0".as_ptr()) as *mut u8));
}

// source line 2908
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_qmi_send_mhi_ready_indication(mut req: *mut ipa_mhi_ready_indication_msg_v01) -> i32 {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Sending QMI_IPA_MHI_READY_IND_V01\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_mhi_ready_indication\0".as_ptr()) as *const u8), (2911 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Sending QMI_IPA_MHI_READY_IND_V01\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_mhi_ready_indication\0".as_ptr()) as *const u8), (2911 as i32));
            }
        }
    }
    if core::hint::unlikely((!(!(ipa3_svc_handle).is_null()))) {
        return ((110 as i32)).wrapping_neg();
    }
    return ((qmi_send_indication(ipa3_svc_handle, (((&raw mut (*(ipa3_qmi_ctx)).client_sq)) as *mut sockaddr_qrtr), (60 as i32), (((123 as i32)) as u64), (((((&raw mut (ipa_mhi_ready_indication_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
}

// source line 2924
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_qmi_send_wdi_opt_dpath_rsrv_flt_ind(mut ind: *mut ipa_wlan_opt_dp_rsrv_filter_complt_ind_msg_v01) -> i32 {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Sending QMI_IPA_WLAN_OPT_DATAPATH_RSRV_FILTER_COMPLT_IND_V01 \n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_wdi_opt_dpath_rsrv_flt_ind\0".as_ptr()) as *const u8), (2927 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Sending QMI_IPA_WLAN_OPT_DATAPATH_RSRV_FILTER_COMPLT_IND_V01 \n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_wdi_opt_dpath_rsrv_flt_ind\0".as_ptr()) as *const u8), (2927 as i32));
            }
        }
    }
    if core::hint::unlikely((!(!(ipa3_svc_handle).is_null()))) {
        return ((110 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d wdi_opt_dpath_rsrv_flt_ind: result %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_wdi_opt_dpath_rsrv_flt_ind\0".as_ptr()) as *const u8), (2934 as i32), ((((*(ind)).rsrv_filter_status).result) as i32), ((((*(ind)).rsrv_filter_status).error) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d wdi_opt_dpath_rsrv_flt_ind: result %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_wdi_opt_dpath_rsrv_flt_ind\0".as_ptr()) as *const u8), (2934 as i32), ((((*(ind)).rsrv_filter_status).result) as i32), ((((*(ind)).rsrv_filter_status).error) as i32));
            }
        }
    }
    {
        let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
        let mut ret: i32 = 0 as i32;
        snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d wdi_opt_dpath_rsrv_flt_ind: result %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_wdi_opt_dpath_rsrv_flt_ind\0".as_ptr()) as *const u8), (2938 as i32), ((((*(ind)).rsrv_filter_status).result) as i32), ((((*(ind)).rsrv_filter_status).error) as i32));
        ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
    }
    return ((qmi_send_indication(ipa3_svc_handle, (((&raw mut (*(ipa3_qmi_ctx)).client_sq)) as *mut sockaddr_qrtr), (73 as i32), (((7 as i32)) as u64), (((((&raw mut (ipa_wlan_opt_dp_rsrv_filter_complt_ind_msg_data_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((ind) as *const core::ffi::c_void))) as i32);
}

// source line 2949
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_qmi_send_wdi_opt_dpath_rmv_all_flt_ind(mut ind: *mut ipa_wlan_opt_dp_remove_all_filter_complt_ind_msg_v01) -> i32 {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Sending QMI_IPA_WLAN_OPT_DATAPATH_REMOVE_ALL_FILTER_COMPLT_IND_V01\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_wdi_opt_dpath_rmv_all_flt_ind\0".as_ptr()) as *const u8), (2952 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Sending QMI_IPA_WLAN_OPT_DATAPATH_REMOVE_ALL_FILTER_COMPLT_IND_V01\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_wdi_opt_dpath_rmv_all_flt_ind\0".as_ptr()) as *const u8), (2952 as i32));
            }
        }
    }
    if core::hint::unlikely((!(!(ipa3_svc_handle).is_null()))) {
        return ((110 as i32)).wrapping_neg();
    }
    if (atomic_read((((((&raw mut (*(ipa3_ctx)).is_ssr)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d SSR in progress , no need to send ind\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_wdi_opt_dpath_rmv_all_flt_ind\0".as_ptr()) as *const u8), (2958 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d SSR in progress , no need to send ind\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_wdi_opt_dpath_rmv_all_flt_ind\0".as_ptr()) as *const u8), (2958 as i32));
                }
            }
        }
        return (0 as i32);
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d wdi_opt_dpath_rmv_all_flt_ind: result %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_wdi_opt_dpath_rmv_all_flt_ind\0".as_ptr()) as *const u8), (2964 as i32), ((((*(ind)).filter_removal_all_status).result) as i32), ((((*(ind)).filter_removal_all_status).error) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d wdi_opt_dpath_rmv_all_flt_ind: result %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_wdi_opt_dpath_rmv_all_flt_ind\0".as_ptr()) as *const u8), (2964 as i32), ((((*(ind)).filter_removal_all_status).result) as i32), ((((*(ind)).filter_removal_all_status).error) as i32));
            }
        }
    }
    {
        let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
        let mut ret: i32 = 0 as i32;
        snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d wdi_opt_dpath_rmv_all_flt_ind: result %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_wdi_opt_dpath_rmv_all_flt_ind\0".as_ptr()) as *const u8), (2967 as i32), ((((*(ind)).filter_removal_all_status).result) as i32), ((((*(ind)).filter_removal_all_status).error) as i32));
        ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
    }
    return ((qmi_send_indication(ipa3_svc_handle, (((&raw mut (*(ipa3_qmi_ctx)).client_sq)) as *mut sockaddr_qrtr), (76 as i32), (((7 as i32)) as u64), (((((&raw mut (ipa_wlan_opt_dp_remove_all_filter_complt_ind_msg_data_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((ind) as *const core::ffi::c_void))) as i32);
}

// source line 2978
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_qmi_send_wdi_opt_dpath_rmv_ctrl_flt_ind(mut ind: *mut ipa_wlan_opt_dp_remove_ctrl_filter_complt_ind_msg_v01) -> i32 {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Sending QMI_IPA_WLAN_OPT_DATAPATH_REMOVE_CTRL_FILTER_COMPLT_IND_V01\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_wdi_opt_dpath_rmv_ctrl_flt_ind\0".as_ptr()) as *const u8), (2981 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Sending QMI_IPA_WLAN_OPT_DATAPATH_REMOVE_CTRL_FILTER_COMPLT_IND_V01\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_wdi_opt_dpath_rmv_ctrl_flt_ind\0".as_ptr()) as *const u8), (2981 as i32));
            }
        }
    }
    if core::hint::unlikely((!(!(ipa3_svc_handle).is_null()))) {
        return ((110 as i32)).wrapping_neg();
    }
    if (atomic_read((((((&raw mut (*(ipa3_ctx)).is_ssr)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d SSR in progress , no need to send ind\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_wdi_opt_dpath_rmv_ctrl_flt_ind\0".as_ptr()) as *const u8), (2987 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d SSR in progress , no need to send ind\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_wdi_opt_dpath_rmv_ctrl_flt_ind\0".as_ptr()) as *const u8), (2987 as i32));
                }
            }
        }
        return (0 as i32);
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d wdi_opt_dpath_rmv_all_flt_ind: result %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_wdi_opt_dpath_rmv_ctrl_flt_ind\0".as_ptr()) as *const u8), (2993 as i32), ((((*(ind)).ctrl_filter_removal_status).result) as i32), ((((*(ind)).ctrl_filter_removal_status).error) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d wdi_opt_dpath_rmv_all_flt_ind: result %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_wdi_opt_dpath_rmv_ctrl_flt_ind\0".as_ptr()) as *const u8), (2993 as i32), ((((*(ind)).ctrl_filter_removal_status).result) as i32), ((((*(ind)).ctrl_filter_removal_status).error) as i32));
            }
        }
    }
    {
        let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
        let mut ret: i32 = 0 as i32;
        snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d wdi_opt_dpath_rmv_all_flt_ind: result %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_wdi_opt_dpath_rmv_ctrl_flt_ind\0".as_ptr()) as *const u8), (2996 as i32), ((((*(ind)).ctrl_filter_removal_status).result) as i32), ((((*(ind)).ctrl_filter_removal_status).error) as i32));
        ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
    }
    return ((qmi_send_indication(ipa3_svc_handle, (((&raw mut (*(ipa3_qmi_ctx)).client_sq)) as *mut sockaddr_qrtr), (81 as i32), (((14 as i32)) as u64), (((((&raw mut (ipa_wlan_opt_dp_remove_ctrl_filter_complt_ind_msg_data_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((ind) as *const core::ffi::c_void))) as i32);
}

// source line 3007
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_qmi_send_wdi_opt_dpath_ep_info(mut req: *mut ipa_wlan_opt_dp_set_wlan_per_info_req_msg_v01) -> i32 {
    let mut req_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut resp_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut rc: i32 = 0 as i32;
    let mut resp: ipa_wlan_opt_dp_set_wlan_per_info_resp_msg_v01 = core::mem::zeroed::<ipa_wlan_opt_dp_set_wlan_per_info_resp_msg_v01>();
    memset((((((&raw mut (resp))) as *mut ipa_wlan_opt_dp_set_wlan_per_info_resp_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    (req_desc).max_msg_len = (102 as i32);
    (req_desc).msg_id = (((77 as i32)) as u16);
    (req_desc).ei_array = (((&raw mut (ipa_wlan_opt_dp_set_wlan_per_info_req_msg_data_v01_ei))) as *mut qmi_elem_info);
    (resp_desc).max_msg_len = (7 as i32);
    (resp_desc).msg_id = (((77 as i32)) as u16);
    (resp_desc).ei_array = (((&raw mut (ipa_wlan_opt_dp_set_wlan_per_info_resp_msg_data_v01_ei))) as *mut qmi_elem_info);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Sending QMI_IPA_WLAN_OPT_DATAPATH_SET_WLAN_PER_INFO_REQ_V01\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_wdi_opt_dpath_ep_info\0".as_ptr()) as *const u8), (3024 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Sending QMI_IPA_WLAN_OPT_DATAPATH_SET_WLAN_PER_INFO_REQ_V01\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_wdi_opt_dpath_ep_info\0".as_ptr()) as *const u8), (3024 as i32));
            }
        }
    }
    if core::hint::unlikely((!(!(ipa_q6_clnt).is_null()))) {
        return ((110 as i32)).wrapping_neg();
    }
    rc = ipa3_qmi_send_req_wait(ipa_q6_clnt, (((&raw mut (req_desc))) as *mut ipa_msg_desc), ((req) as *mut core::ffi::c_void), (((&raw mut (resp_desc))) as *mut ipa_msg_desc), (((((&raw mut (resp))) as *mut ipa_wlan_opt_dp_set_wlan_per_info_resp_msg_v01)) as *mut core::ffi::c_void), (((5000 as i32)) as u64));
    if ((rc) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_wdi_opt_dpath_ep_info\0".as_ptr()) as *const u8), (3036 as i32), (49 as i32), rc) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_wdi_opt_dpath_ep_info\0".as_ptr()) as *const u8), (3036 as i32), (49 as i32), rc);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_wdi_opt_dpath_ep_info\0".as_ptr()) as *const u8), (3036 as i32), (49 as i32), rc);
                }
            }
        }
        {
            let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
            let mut ret: i32 = 0 as i32;
            snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d QMI send Req %d failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_wdi_opt_dpath_ep_info\0".as_ptr()) as *const u8), (3039 as i32), (49 as i32), rc);
            ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
        }
        return rc;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d QMI_IPA_WLAN_OPT_DATAPATH_SET_WLAN_PER_INFO_RESP_V01 received\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_wdi_opt_dpath_ep_info\0".as_ptr()) as *const u8), (3043 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI_IPA_WLAN_OPT_DATAPATH_SET_WLAN_PER_INFO_RESP_V01 received\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_wdi_opt_dpath_ep_info\0".as_ptr()) as *const u8), (3043 as i32));
            }
        }
    }
    return ipa3_check_qmi_response(rc, (77 as i32), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32), ((b"ipa_wlan_opt_dp_set_wlan_per_info_req_msg_v01\0".as_ptr()) as *mut u8));
}

// source line 3051
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_qmi_send_mhi_cleanup_request(mut req: *mut ipa_mhi_cleanup_req_msg_v01) -> i32 {
    let mut req_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut resp_desc: ipa_msg_desc = core::mem::zeroed::<ipa_msg_desc>();
    let mut resp: ipa_mhi_cleanup_resp_msg_v01 = core::mem::zeroed::<ipa_mhi_cleanup_resp_msg_v01>();
    let mut rc: i32 = 0 as i32;
    memset((((((&raw mut (resp))) as *mut ipa_mhi_cleanup_resp_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Sending QMI_IPA_MHI_CLEANUP_REQ_V01\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_mhi_cleanup_request\0".as_ptr()) as *const u8), (3060 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Sending QMI_IPA_MHI_CLEANUP_REQ_V01\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_mhi_cleanup_request\0".as_ptr()) as *const u8), (3060 as i32));
            }
        }
    }
    if core::hint::unlikely((!(!(ipa_q6_clnt).is_null()))) {
        return ((110 as i32)).wrapping_neg();
    }
    (req_desc).max_msg_len = (18 as i32);
    (req_desc).msg_id = (((62 as i32)) as u16);
    (req_desc).ei_array = (((&raw mut (ipa_mhi_cleanup_req_msg_v01_ei))) as *mut qmi_elem_info);
    (resp_desc).max_msg_len = (7 as i32);
    (resp_desc).msg_id = (((62 as i32)) as u16);
    (resp_desc).ei_array = (((&raw mut (ipa_mhi_cleanup_resp_msg_v01_ei))) as *mut qmi_elem_info);
    if core::hint::unlikely((!(!(ipa_q6_clnt).is_null()))) {
        return ((110 as i32)).wrapping_neg();
    }
    rc = ipa3_qmi_send_req_wait(ipa_q6_clnt, (((&raw mut (req_desc))) as *mut ipa_msg_desc), ((req) as *mut core::ffi::c_void), (((&raw mut (resp_desc))) as *mut ipa_msg_desc), (((((&raw mut (resp))) as *mut ipa_mhi_cleanup_resp_msg_v01)) as *mut core::ffi::c_void), (((1000 as i32)) as u64));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d QMI_IPA_MHI_CLEANUP_RESP_V01 received\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_mhi_cleanup_request\0".as_ptr()) as *const u8), (3079 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d QMI_IPA_MHI_CLEANUP_RESP_V01 received\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_mhi_cleanup_request\0".as_ptr()) as *const u8), (3079 as i32));
            }
        }
    }
    return ipa3_check_qmi_response(rc, (62 as i32), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32), ((b"ipa_mhi_cleanup_req_msg\0".as_ptr()) as *mut u8));
}

// source line 3086
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_qmi_send_endp_desc_indication(mut req: *mut ipa_endp_desc_indication_msg_v01) -> i32 {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Sending QMI_IPA_ENDP_DESC_INDICATION_V01\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_endp_desc_indication\0".as_ptr()) as *const u8), (3089 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Sending QMI_IPA_ENDP_DESC_INDICATION_V01\n\0".as_ptr()) as *const u8), ((b"ipa3_qmi_send_endp_desc_indication\0".as_ptr()) as *const u8), (3089 as i32));
            }
        }
    }
    if core::hint::unlikely((!(!(ipa3_svc_handle).is_null()))) {
        return ((110 as i32)).wrapping_neg();
    }
    return ((qmi_send_indication(ipa3_svc_handle, (((&raw mut (*(ipa3_qmi_ctx)).client_sq)) as *mut sockaddr_qrtr), (63 as i32), (((507 as i32)) as u64), (((((&raw mut (ipa_endp_desc_indication_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
}

// source line 3102
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_qmi_init() {
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (ipa3_qmi_lock))) as *mut mutex), ((b"&ipa3_qmi_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    nat_move_qmi_disabled = ((1 as i32)) != 0;
}

// source line 3108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_qmi_cleanup() {
    mutex_destroy((((&raw mut (ipa3_qmi_lock))) as *mut mutex));
}

