// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_ipa
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/rmnet_ipa.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_ipam_t39_init_completion"]
    fn init_completion(x: *mut completion);
    #[link_name = "__kabi_wrap_ipam_t39_trace_rmnet_ipa_netif_rcv_skb3"]
    fn trace_rmnet_ipa_netif_rcv_skb3(skb: *const sk_buff, rx_pkt_cnt: u64);
    #[link_name = "__kabi_wrap_ipam_t39_trace_rmnet_ipa_netifrx3"]
    fn trace_rmnet_ipa_netifrx3(rx_pkt_cnt: u64);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut ipa3_tx_wakequeue_work: work_struct = unsafe { { let mut __init: work_struct = core::mem::zeroed();
__init.data.counter = (((4503599625273344 as u64)) as i64);
__init.entry.next = (((&raw mut (ipa3_tx_wakequeue_work).entry)) as *mut list_head);
__init.entry.prev = (((&raw mut (ipa3_tx_wakequeue_work).entry)) as *mut list_head);
__init.func = Some(ipa3_wake_tx_queue);
__init } };
    pub static mut ipa_tether_stats_poll_wakequeue_work: delayed_work = unsafe { { let mut __init: delayed_work = core::mem::zeroed();
__init.work.data.counter = (((4503599625273344 as u64)) as i64);
__init.work.entry.next = (((&raw mut ((ipa_tether_stats_poll_wakequeue_work).work).entry)) as *mut list_head);
__init.work.entry.prev = (((&raw mut ((ipa_tether_stats_poll_wakequeue_work).work).entry)) as *mut list_head);
__init.work.func = Some(tethering_stats_poll_queue);
__init.timer.entry.next = (((((16045481047390946048 as u64)) as *mut core::ffi::c_void)) as *mut hlist_node);
__init.timer.function = Some(delayed_work_timer_fn);
__init.timer.flags = (((2097152 as i32)) as u32);
__init } };
    pub static mut rmnet_ipa3_ctx: *mut rmnet_ipa3_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_ipa3_context);
    pub static mut ipa3_rmnet_res: ipa3_rmnet_plat_drv_res = unsafe { core::mem::zeroed() };
    #[unsafe(no_mangle)]
    pub static mut ipa_net_initialized: bool = ((0 as i32)) != 0;
    pub static mut egress_pipe_status: [rmnet_ipa_pipe_setup_status; 3] = [unsafe { core::mem::zeroed() }; 3];
    pub static mut ingress_pipe_status: [rmnet_ipa_pipe_setup_status; 4] = [unsafe { core::mem::zeroed() }; 4];
    pub static ipa3_wwan_ops_ip: net_device_ops = unsafe { { let mut __init: net_device_ops = core::mem::zeroed();
__init.ndo_open = Some(ipa3_wwan_open);
__init.ndo_stop = Some(ipa3_wwan_stop);
__init.ndo_start_xmit = Some(ipa3_wwan_xmit);
__init.ndo_tx_timeout = Some(ipa3_wwan_tx_timeout);
__init.ndo_siocdevprivate = Some(ipa3_wwan_ioctl);
__init.ndo_change_mtu = Some(ipa3_wwan_change_mtu);
__init.ndo_set_mac_address = (Option::<unsafe extern "C" fn(*mut net_device, *mut core::ffi::c_void) -> i32>::None);
__init.ndo_validate_addr = (Option::<unsafe extern "C" fn(*mut net_device) -> i32>::None);
__init } };
    pub static mut ipa3_lcl_mdm_ssr_notifier: notifier_block = unsafe { { let mut __init: notifier_block = core::mem::zeroed();
__init.notifier_call = Some(ipa3_lcl_mdm_ssr_notifier_cb);
__init } };
    pub static mut ipa3_rmt_mdm_ssr_notifier: notifier_block = unsafe { { let mut __init: notifier_block = core::mem::zeroed();
__init.notifier_call = Some(ipa3_rmt_mdm_ssr_notifier_cb);
__init } };
    #[unsafe(no_mangle)]
    pub static mut ipa3_rmnet_ctx: ipa3_rmnet_context = unsafe { core::mem::zeroed() };
    pub static mut m_pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    pub static mut ipa3_scheduled_probe: work_struct = unsafe { { let mut __init: work_struct = core::mem::zeroed();
__init.data.counter = (((4503599625273344 as u64)) as i64);
__init.entry.next = (((&raw mut (ipa3_scheduled_probe).entry)) as *mut list_head);
__init.entry.prev = (((&raw mut (ipa3_scheduled_probe).entry)) as *mut list_head);
__init.func = Some(ipa3_delayed_probe);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static rmnet_ipa_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 114u8;
__init[0].compatible[6] = 109u8;
__init[0].compatible[7] = 110u8;
__init[0].compatible[8] = 101u8;
__init[0].compatible[9] = 116u8;
__init[0].compatible[10] = 45u8;
__init[0].compatible[11] = 105u8;
__init[0].compatible[12] = 112u8;
__init[0].compatible[13] = 97u8;
__init[0].compatible[14] = 51u8;
__init } };
    pub static rmnet_ipa_pm_ops: dev_pm_ops = unsafe { { let mut __init: dev_pm_ops = core::mem::zeroed();
__init.suspend_late = Some(rmnet_ipa_ap_suspend);
__init.resume_early = Some(rmnet_ipa_ap_resume);
__init } };
    pub static mut rmnet_ipa_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.driver.name = ((b"rmnet_ipa3\0".as_ptr()) as *const u8);
__init.driver.pm = (((&raw const (rmnet_ipa_pm_ops))) as *const dev_pm_ops);
__init.driver.of_match_table = (((&raw const (rmnet_ipa_dt_match))) as *const of_device_id);
__init.probe = Some(ipa3_wwan_probe);
__init.remove = Some(ipa3_wwan_remove);
__init } };
    pub static mut dbg_buff: [u8; 4096] = [0 as u8; 4096];
    pub static debugfs_files: [rmnet_ipa_debugfs_file; 1] = unsafe { { let mut __init: [rmnet_ipa_debugfs_file; 1] = core::mem::zeroed();
__init[0].name = ((b"mtu\0".as_ptr()) as *const u8);
__init[0].mode = (((144 as i32)) as u16);
__init[0].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[0].fops.write = Some(rmnet_ipa_set_mtu);
__init } };
}
use __globals::ipa3_tx_wakequeue_work;
use __globals::ipa_tether_stats_poll_wakequeue_work;
use __globals::rmnet_ipa3_ctx;
use __globals::ipa3_rmnet_res;
pub use __globals::ipa_net_initialized;
use __globals::egress_pipe_status;
use __globals::ingress_pipe_status;
use __globals::ipa3_wwan_ops_ip;
use __globals::ipa3_lcl_mdm_ssr_notifier;
use __globals::ipa3_rmt_mdm_ssr_notifier;
pub use __globals::ipa3_rmnet_ctx;
use __globals::m_pdev;
use __globals::ipa3_scheduled_probe;
use __globals::rmnet_ipa_dt_match;
use __globals::rmnet_ipa_pm_ops;
use __globals::rmnet_ipa_driver;
use __globals::dbg_buff;
use __globals::debugfs_files;

core::arch::global_asm!(".globl __mod_device_table__kmod_ipam__of__rmnet_ipa_dt_match\n.set __mod_device_table__kmod_ipam__of__rmnet_ipa_dt_match, rmnet_ipa_dt_match\n.type __mod_device_table__kmod_ipam__of__rmnet_ipa_dt_match, %object\n.size __mod_device_table__kmod_ipam__of__rmnet_ipa_dt_match, 400");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_wwan_platform_driver_register: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_wwan_platform_driver_register ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_wwan_cleanup: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_wwan_cleanup ; .previous");

// source line 239
unsafe extern "C" fn ipa3_setup_a7_qmap_hdr() -> i32 {
    let mut hdr: *mut ipa_ioc_add_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_add_hdr);
    let mut hdr_entry: *mut ipa_hdr_add = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_hdr_add);
    let mut pyld_sz: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_bail: {
        pyld_sz = (((312 as u64)) as u32);
        hdr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((pyld_sz) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((pyld_sz) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_ioc_add_hdr);
        if (!(!(hdr).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(hdr)).num_hdrs = (((1 as i32)) as u8);
        (*(hdr)).commit = (((1 as i32)) as u8);
        hdr_entry = (((((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((0 as i32)) as isize))) as *mut ipa_hdr_add);
        (*(hdr_entry)).status = (11738 as i32);
        sized_strscpy((((&raw mut (*(hdr_entry)).name)) as *mut u8), ((b"ipa_qmap_hdr\0".as_ptr()) as *const u8), (((32 as i32)) as u64));
        if ((((ipa3_ctx_get_type((0 as u32))) >= ((17 as i32)))) && (((((*(rmnet_ipa3_ctx)).dl_csum_offload_enabled) as i32)) != 0)) {
            (*(hdr_entry)).hdr_len = (((8 as i32)) as u8);
            (*((((&raw mut (*(hdr_entry)).hdr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((64 as i32)) as u8);
            (*((((&raw mut (*(hdr_entry)).hdr)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
            (*((((&raw mut (*(hdr_entry)).hdr)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (0 as u8);
            (*((((&raw mut (*(hdr_entry)).hdr)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (0 as u8);
            (*((((&raw mut (*(hdr_entry)).hdr)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((4 as i32)) as u8);
            (*((((&raw mut (*(hdr_entry)).hdr)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((128 as i32)) as u8);
            (*((((&raw mut (*(hdr_entry)).hdr)) as *mut u8)).wrapping_offset(((6 as i32)) as isize)) = (0 as u8);
            (*((((&raw mut (*(hdr_entry)).hdr)) as *mut u8)).wrapping_offset(((7 as i32)) as isize)) = (0 as u8);
        } else {
            (*(hdr_entry)).hdr_len = (((4 as i32)) as u8);
        }
        if (ipa_add_hdr(hdr)) != 0 {
            {
                { {
}
_printk(((b"\x013ipa-wan %s:%d fail to add IPA_A7_QMAP hdr\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_a7_qmap_hdr\0".as_ptr()) as *const u8), (280 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d fail to add IPA_A7_QMAP hdr\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_a7_qmap_hdr\0".as_ptr()) as *const u8), (280 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d fail to add IPA_A7_QMAP hdr\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_a7_qmap_hdr\0".as_ptr()) as *const u8), (280 as i32));
                    }
                }
            }
            ret = ((1 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if ((*(hdr_entry)).status) != 0 {
            {
                { {
}
_printk(((b"\x013ipa-wan %s:%d fail to add IPA_A7_QMAP hdr\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_a7_qmap_hdr\0".as_ptr()) as *const u8), (286 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d fail to add IPA_A7_QMAP hdr\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_a7_qmap_hdr\0".as_ptr()) as *const u8), (286 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d fail to add IPA_A7_QMAP hdr\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_a7_qmap_hdr\0".as_ptr()) as *const u8), (286 as i32));
                    }
                }
            }
            ret = ((1 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        (*(rmnet_ipa3_ctx)).qmap_hdr_hdl = (*(hdr_entry)).hdr_hdl;
        ret = (0 as i32);
    } // label: bail
    kfree(((hdr) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 298
unsafe extern "C" fn ipa3_del_a7_qmap_hdr() {
    let mut del_hdr: *mut ipa_ioc_del_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_del_hdr);
    let mut hdl_entry: *mut ipa_hdr_del = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_hdr_del);
    let mut pyld_sz: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    pyld_sz = (((12 as u64)) as u32);
    del_hdr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((pyld_sz) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((pyld_sz) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_ioc_del_hdr);
    if (!(!(del_hdr).is_null())) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_del_a7_qmap_hdr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d fail to alloc exception hdr_del\n\0".as_ptr()) as *const u8), ((b"ipa3_del_a7_qmap_hdr\0".as_ptr()) as *const u8), (309 as i32)) };
}
 };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d fail to alloc exception hdr_del\n\0".as_ptr()) as *const u8), ((b"ipa3_del_a7_qmap_hdr\0".as_ptr()) as *const u8), (309 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d fail to alloc exception hdr_del\n\0".as_ptr()) as *const u8), ((b"ipa3_del_a7_qmap_hdr\0".as_ptr()) as *const u8), (309 as i32));
                }
            }
        }
        return;
    }
    (*(del_hdr)).commit = (((1 as i32)) as u8);
    (*(del_hdr)).num_hdls = (((1 as i32)) as u8);
    hdl_entry = (((((((&raw mut (*(del_hdr)).hdl)) as *mut ipa_hdr_del)).wrapping_offset(((0 as i32)) as isize))) as *mut ipa_hdr_del);
    (*(hdl_entry)).hdl = (*(rmnet_ipa3_ctx)).qmap_hdr_hdl;
    ret = ipa_del_hdr(del_hdr);
    if (((ret) != 0) || (((*(hdl_entry)).status) != 0)) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_del_a7_qmap_hdr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d ipa_del_hdr failed\n\0".as_ptr()) as *const u8), ((b"ipa3_del_a7_qmap_hdr\0".as_ptr()) as *const u8), (320 as i32)) };
}
 };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ipa_del_hdr failed\n\0".as_ptr()) as *const u8), ((b"ipa3_del_a7_qmap_hdr\0".as_ptr()) as *const u8), (320 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ipa_del_hdr failed\n\0".as_ptr()) as *const u8), ((b"ipa3_del_a7_qmap_hdr\0".as_ptr()) as *const u8), (320 as i32));
            }
        }
    } else {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d hdrs deletion done\n\0".as_ptr()) as *const u8), ((b"ipa3_del_a7_qmap_hdr\0".as_ptr()) as *const u8), (322 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d hdrs deletion done\n\0".as_ptr()) as *const u8), ((b"ipa3_del_a7_qmap_hdr\0".as_ptr()) as *const u8), (322 as i32));
            }
        }
    }
    (*(rmnet_ipa3_ctx)).qmap_hdr_hdl = (0 as u32);
    kfree(((del_hdr) as *const core::ffi::c_void));
}

// source line 328
unsafe extern "C" fn ipa3_del_qmap_hdr(mut hdr_hdl: u32) {
    let mut del_hdr: *mut ipa_ioc_del_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_del_hdr);
    let mut hdl_entry: *mut ipa_hdr_del = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_hdr_del);
    let mut pyld_sz: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    if ((hdr_hdl) == ((0 as u32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Invalid hdr_hdl provided\n\0".as_ptr()) as *const u8), ((b"ipa3_del_qmap_hdr\0".as_ptr()) as *const u8), (336 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Invalid hdr_hdl provided\n\0".as_ptr()) as *const u8), ((b"ipa3_del_qmap_hdr\0".as_ptr()) as *const u8), (336 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Invalid hdr_hdl provided\n\0".as_ptr()) as *const u8), ((b"ipa3_del_qmap_hdr\0".as_ptr()) as *const u8), (336 as i32));
                }
            }
        }
        return;
    }
    pyld_sz = (((12 as u64)) as u32);
    del_hdr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((pyld_sz) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((pyld_sz) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_ioc_del_hdr);
    if (!(!(del_hdr).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d fail to alloc exception hdr_del\n\0".as_ptr()) as *const u8), ((b"ipa3_del_qmap_hdr\0".as_ptr()) as *const u8), (344 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d fail to alloc exception hdr_del\n\0".as_ptr()) as *const u8), ((b"ipa3_del_qmap_hdr\0".as_ptr()) as *const u8), (344 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d fail to alloc exception hdr_del\n\0".as_ptr()) as *const u8), ((b"ipa3_del_qmap_hdr\0".as_ptr()) as *const u8), (344 as i32));
                }
            }
        }
        return;
    }
    (*(del_hdr)).commit = (((1 as i32)) as u8);
    (*(del_hdr)).num_hdls = (((1 as i32)) as u8);
    hdl_entry = (((((((&raw mut (*(del_hdr)).hdl)) as *mut ipa_hdr_del)).wrapping_offset(((0 as i32)) as isize))) as *mut ipa_hdr_del);
    (*(hdl_entry)).hdl = hdr_hdl;
    ret = ipa_del_hdr(del_hdr);
    if (((ret) != 0) || (((*(hdl_entry)).status) != 0)) {
        { {
}
_printk(((b"\x013ipa-wan %s:%d ipa_del_hdr failed\n\0".as_ptr()) as *const u8), ((b"ipa3_del_qmap_hdr\0".as_ptr()) as *const u8), (355 as i32)) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ipa_del_hdr failed\n\0".as_ptr()) as *const u8), ((b"ipa3_del_qmap_hdr\0".as_ptr()) as *const u8), (355 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ipa_del_hdr failed\n\0".as_ptr()) as *const u8), ((b"ipa3_del_qmap_hdr\0".as_ptr()) as *const u8), (355 as i32));
            }
        }
    } else {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d header deletion done\n\0".as_ptr()) as *const u8), ((b"ipa3_del_qmap_hdr\0".as_ptr()) as *const u8), (357 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d header deletion done\n\0".as_ptr()) as *const u8), ((b"ipa3_del_qmap_hdr\0".as_ptr()) as *const u8), (357 as i32));
            }
        }
    }
    (*(rmnet_ipa3_ctx)).qmap_hdr_hdl = (0 as u32);
    kfree(((del_hdr) as *const core::ffi::c_void));
}

// source line 363
unsafe extern "C" fn ipa3_del_mux_qmap_hdrs() {
    let mut index: i32 = 0 as i32;
    {
        index = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((index) < ((*(rmnet_ipa3_ctx)).rmnet_index))) { break '__kf_loop_1; }
            ipa3_del_qmap_hdr(((*((((&raw mut (*(rmnet_ipa3_ctx)).mux_channel)) as *mut ipa3_rmnet_mux_val)).wrapping_offset((index) as isize))).hdr_hdl);
            ((*((((&raw mut (*(rmnet_ipa3_ctx)).mux_channel)) as *mut ipa3_rmnet_mux_val)).wrapping_offset((index) as isize))).hdr_hdl = (0 as u32);
        }
    }
}

// source line 373
unsafe extern "C" fn ipa3_add_qmap_hdr(mut mux_id: u32, mut hdr_hdl: *mut u32) -> i32 {
    let mut hdr: *mut ipa_ioc_add_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_add_hdr);
    let mut hdr_entry: *mut ipa_hdr_add = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_hdr_add);
    let mut hdr_name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut pyld_sz: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_bail: {
        pyld_sz = (((312 as u64)) as u32);
        hdr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((pyld_sz) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((pyld_sz) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_ioc_add_hdr);
        if (!(!(hdr).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(hdr)).num_hdrs = (((1 as i32)) as u8);
        (*(hdr)).commit = (((1 as i32)) as u8);
        hdr_entry = (((((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((0 as i32)) as isize))) as *mut ipa_hdr_add);
        (*(hdr_entry)).status = (11738 as i32);
        snprintf((((&raw mut (hdr_name))) as *mut u8), (((32 as i32)) as u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"dmux_hdr_v4_\0".as_ptr()) as *mut u8), mux_id);
        sized_strscpy((((&raw mut (*(hdr_entry)).name)) as *mut u8), (((((&raw mut (hdr_name))) as *mut u8)) as *const u8), (((32 as i32)) as u64));
        if (*(rmnet_ipa3_ctx)).dl_csum_offload_enabled {
            if ((((((*(rmnet_ipa3_ctx)).ipa_config_is_apq) as i32)) != 0) || (((ipa3_ctx_get_type((0 as u32))) >= ((17 as i32))))) {
                (*(hdr_entry)).hdr_len = (((8 as i32)) as u8);
                (*((((&raw mut (*(hdr_entry)).hdr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((64 as i32)) as u8);
                (*((((&raw mut (*(hdr_entry)).hdr)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((mux_id) as u8);
                (*((((&raw mut (*(hdr_entry)).hdr)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (*(hdr_entry)).hdr)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (*(hdr_entry)).hdr)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((4 as i32)) as u8);
                (*((((&raw mut (*(hdr_entry)).hdr)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((128 as i32)) as u8);
                (*((((&raw mut (*(hdr_entry)).hdr)) as *mut u8)).wrapping_offset(((6 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (*(hdr_entry)).hdr)) as *mut u8)).wrapping_offset(((7 as i32)) as isize)) = (0 as u8);
            } else {
                (*(hdr_entry)).hdr_len = (((4 as i32)) as u8);
                (*((((&raw mut (*(hdr_entry)).hdr)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((mux_id) as u8);
            }
        } else {
            (*(hdr_entry)).hdr_len = (((4 as i32)) as u8);
            (*((((&raw mut (*(hdr_entry)).hdr)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((mux_id) as u8);
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d header (%s) with mux-id: (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_add_qmap_hdr\0".as_ptr()) as *const u8), (429 as i32), (((&raw mut (hdr_name))) as *mut u8), (((*((((&raw mut (*(hdr_entry)).hdr)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d header (%s) with mux-id: (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_add_qmap_hdr\0".as_ptr()) as *const u8), (429 as i32), (((&raw mut (hdr_name))) as *mut u8), (((*((((&raw mut (*(hdr_entry)).hdr)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32));
                }
            }
        }
        if (ipa_add_hdr(hdr)) != 0 {
            {
                { {
}
_printk(((b"\x013ipa-wan %s:%d fail to add IPA_QMAP hdr\n\0".as_ptr()) as *const u8), ((b"ipa3_add_qmap_hdr\0".as_ptr()) as *const u8), (431 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d fail to add IPA_QMAP hdr\n\0".as_ptr()) as *const u8), ((b"ipa3_add_qmap_hdr\0".as_ptr()) as *const u8), (431 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d fail to add IPA_QMAP hdr\n\0".as_ptr()) as *const u8), ((b"ipa3_add_qmap_hdr\0".as_ptr()) as *const u8), (431 as i32));
                    }
                }
            }
            ret = ((1 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if ((*(hdr_entry)).status) != 0 {
            {
                { {
}
_printk(((b"\x013ipa-wan %s:%d fail to add IPA_QMAP hdr\n\0".as_ptr()) as *const u8), ((b"ipa3_add_qmap_hdr\0".as_ptr()) as *const u8), (437 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d fail to add IPA_QMAP hdr\n\0".as_ptr()) as *const u8), ((b"ipa3_add_qmap_hdr\0".as_ptr()) as *const u8), (437 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d fail to add IPA_QMAP hdr\n\0".as_ptr()) as *const u8), ((b"ipa3_add_qmap_hdr\0".as_ptr()) as *const u8), (437 as i32));
                    }
                }
            }
            ret = ((1 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        ret = (0 as i32);
        (*(hdr_hdl)) = (*(hdr_entry)).hdr_hdl;
    } // label: bail
    kfree(((hdr) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 457
unsafe extern "C" fn ipa3_setup_dflt_wan_rt_tables() -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut rt_rule: *mut ipa_ioc_add_rt_rule_ext_v2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_add_rt_rule_ext_v2);
    let mut rt_rule_entry: *mut ipa_rt_rule_add_ext_v2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rt_rule_add_ext_v2);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_free_rule: {
        '__lbl_free_rule_entry: {
            ret = (0 as i32);
            rt_rule = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_ioc_add_rt_rule_ext_v2);
            if (!(!(rt_rule).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            (*(rt_rule)).num_rules = (((if (((*(ipa3_ctx)).ipa_hw_type) >= ((((21 as i32)) as u32))) { (2 as i32) } else { (1 as i32) })) as u8);
            (*(rt_rule)).rules = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((((((*(rt_rule)).num_rules) as u64)).wrapping_mul((192u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((((((*(rt_rule)).num_rules) as u64)).wrapping_mul((192u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as u64);
            if (!(!((((*(rt_rule)).rules) as *mut ipa_rt_rule_add_ext_v2)).is_null())) {
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_free_rule;
            }
            (*(rt_rule)).commit = (((1 as i32)) as u8);
            (*(rt_rule)).rule_add_ext_size = (((192u64)) as u32);
            (*(rt_rule)).ip = (0 as u32);
            sized_strscpy((((&raw mut (*(rt_rule)).rt_tbl_name)) as *mut u8), ((b"ipa_dflt_wan_rt\0".as_ptr()) as *const u8), (((32 as i32)) as u64));
            rt_rule_entry = (((*(rt_rule)).rules) as *mut ipa_rt_rule_add_ext_v2);
            ((*(rt_rule_entry).wrapping_offset(((0 as i32)) as isize))).at_rear = (((1 as i32)) as u8);
            (((*(rt_rule_entry).wrapping_offset(((0 as i32)) as isize))).rule).dst = (((35 as i32)) as u32);
            (((*(rt_rule_entry).wrapping_offset(((0 as i32)) as isize))).rule).hdr_hdl = (*(rmnet_ipa3_ctx)).qmap_hdr_hdl;
            (((*(rt_rule_entry).wrapping_offset(((0 as i32)) as isize))).rule).hashable = (((1 as i32)) as u8);
            if (((*(ipa3_ctx)).ipa_hw_type) >= ((((21 as i32)) as u32))) {
                ((*(rt_rule_entry).wrapping_offset(((1 as i32)) as isize))).at_rear = (0 as u8);
                (((*(rt_rule_entry).wrapping_offset(((1 as i32)) as isize))).rule).dst = (((35 as i32)) as u32);
                (((*(rt_rule_entry).wrapping_offset(((1 as i32)) as isize))).rule).hdr_hdl = (*(rmnet_ipa3_ctx)).qmap_hdr_hdl;
                (((*(rt_rule_entry).wrapping_offset(((1 as i32)) as isize))).rule).close_aggr_irq_mod = (((1 as i32)) as u8);
                ((((*(rt_rule_entry).wrapping_offset(((1 as i32)) as isize))).rule).attrib).attrib_mask = (((2 as u64)) as u32);
                ((((((*(rt_rule_entry).wrapping_offset(((1 as i32)) as isize))).rule).attrib).u).v4).protocol = (((1 as i32)) as u8);
            }
            if (ipa3_add_rt_rule_ext_v2(rt_rule, ((0 as i32)) != 0)) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d fail to add dflt_wan v4 rule\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_dflt_wan_rt_tables\0".as_ptr()) as *const u8), (505 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d fail to add dflt_wan v4 rule\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_dflt_wan_rt_tables\0".as_ptr()) as *const u8), (505 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d fail to add dflt_wan v4 rule\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_dflt_wan_rt_tables\0".as_ptr()) as *const u8), (505 as i32));
                        }
                    }
                }
                ret = ((1 as i32)).wrapping_neg();
                break '__lbl_free_rule_entry;
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d dflt v4 rt rule hdl[WAN_RT_COMMON]=%x\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_dflt_wan_rt_tables\0".as_ptr()) as *const u8), (510 as i32), ((*(rt_rule_entry).wrapping_offset(((0 as i32)) as isize))).rt_rule_hdl);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d dflt v4 rt rule hdl[WAN_RT_COMMON]=%x\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_dflt_wan_rt_tables\0".as_ptr()) as *const u8), (510 as i32), ((*(rt_rule_entry).wrapping_offset(((0 as i32)) as isize))).rt_rule_hdl);
                    }
                }
            }
            if (((*(ipa3_ctx)).ipa_hw_type) >= ((((21 as i32)) as u32))) {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d dflt v4 rt rule hdl[WAN_RT_ICMP]=%x\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_dflt_wan_rt_tables\0".as_ptr()) as *const u8), (513 as i32), ((*(rt_rule_entry).wrapping_offset(((1 as i32)) as isize))).rt_rule_hdl);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d dflt v4 rt rule hdl[WAN_RT_ICMP]=%x\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_dflt_wan_rt_tables\0".as_ptr()) as *const u8), (513 as i32), ((*(rt_rule_entry).wrapping_offset(((1 as i32)) as isize))).rt_rule_hdl);
                    }
                }
            }
            (*((((((((&raw mut (*(rmnet_ipa3_ctx)).dflt_wan_rt_hdl)) as *mut [u32; 2])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((*(rt_rule_entry).wrapping_offset(((0 as i32)) as isize))).rt_rule_hdl;
            if (((*(ipa3_ctx)).ipa_hw_type) >= ((((21 as i32)) as u32))) {
                (*((((((((&raw mut (*(rmnet_ipa3_ctx)).dflt_wan_rt_hdl)) as *mut [u32; 2])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((*(rt_rule_entry).wrapping_offset(((1 as i32)) as isize))).rt_rule_hdl;
            }
            (*(rt_rule)).ip = (((1 as i32)) as u32);
            if (((*(ipa3_ctx)).ipa_hw_type) >= ((((21 as i32)) as u32))) {
                ((((*(rt_rule_entry).wrapping_offset(((1 as i32)) as isize))).rule).attrib).attrib_mask = (((8192 as u64)) as u32);
                ((((((*(rt_rule_entry).wrapping_offset(((1 as i32)) as isize))).rule).attrib).u).v6).next_hdr = (((58 as i32)) as u8);
            }
            if (ipa3_add_rt_rule_ext_v2(rt_rule, ((0 as i32)) != 0)) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d fail to add dflt_wan v6 rule\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_dflt_wan_rt_tables\0".as_ptr()) as *const u8), (530 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d fail to add dflt_wan v6 rule\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_dflt_wan_rt_tables\0".as_ptr()) as *const u8), (530 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d fail to add dflt_wan v6 rule\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_dflt_wan_rt_tables\0".as_ptr()) as *const u8), (530 as i32));
                        }
                    }
                }
                ret = ((1 as i32)).wrapping_neg();
                break '__lbl_free_rule_entry;
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d dflt v6 rt rule hdl[WAN_RT_COMMON]=%x\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_dflt_wan_rt_tables\0".as_ptr()) as *const u8), (535 as i32), ((*(rt_rule_entry).wrapping_offset(((0 as i32)) as isize))).rt_rule_hdl);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d dflt v6 rt rule hdl[WAN_RT_COMMON]=%x\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_dflt_wan_rt_tables\0".as_ptr()) as *const u8), (535 as i32), ((*(rt_rule_entry).wrapping_offset(((0 as i32)) as isize))).rt_rule_hdl);
                    }
                }
            }
            if (((*(ipa3_ctx)).ipa_hw_type) >= ((((21 as i32)) as u32))) {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d dflt v6 rt rule hdl[WAN_RT_ICMP]=%x\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_dflt_wan_rt_tables\0".as_ptr()) as *const u8), (538 as i32), ((*(rt_rule_entry).wrapping_offset(((1 as i32)) as isize))).rt_rule_hdl);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d dflt v6 rt rule hdl[WAN_RT_ICMP]=%x\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_dflt_wan_rt_tables\0".as_ptr()) as *const u8), (538 as i32), ((*(rt_rule_entry).wrapping_offset(((1 as i32)) as isize))).rt_rule_hdl);
                    }
                }
            }
            (*((((((((&raw mut (*(rmnet_ipa3_ctx)).dflt_wan_rt_hdl)) as *mut [u32; 2])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((*(rt_rule_entry).wrapping_offset(((0 as i32)) as isize))).rt_rule_hdl;
            if (((*(ipa3_ctx)).ipa_hw_type) >= ((((21 as i32)) as u32))) {
                (*((((((((&raw mut (*(rmnet_ipa3_ctx)).dflt_wan_rt_hdl)) as *mut [u32; 2])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((*(rt_rule_entry).wrapping_offset(((1 as i32)) as isize))).rt_rule_hdl;
            }
        } // label: free_rule_entry
        kfree((((((*(rt_rule)).rules) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    } // label: free_rule
    kfree(((rt_rule) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 560
unsafe extern "C" fn ipa3_setup_low_lat_rt_rules() -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut rt_rule: *mut ipa_ioc_add_rt_rule_ext_v2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_add_rt_rule_ext_v2);
    let mut rt_rule_entry: *mut ipa_rt_rule_add_ext_v2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rt_rule_add_ext_v2);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_free_rule: {
        '__lbl_free_rule_entry: {
            ret = (0 as i32);
            rt_rule = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_ioc_add_rt_rule_ext_v2);
            if (!(!(rt_rule).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            (*(rt_rule)).num_rules = (((2 as i32)) as u8);
            (*(rt_rule)).rules = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((((((*(rt_rule)).num_rules) as u64)).wrapping_mul((192u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((((((*(rt_rule)).num_rules) as u64)).wrapping_mul((192u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as u64);
            if (!(!((((*(rt_rule)).rules) as *mut ipa_rt_rule_add_ext_v2)).is_null())) {
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_free_rule;
            }
            (*(rt_rule)).commit = (((1 as i32)) as u8);
            (*(rt_rule)).rule_add_ext_size = (((192u64)) as u32);
            (*(rt_rule)).ip = (0 as u32);
            sized_strscpy((((&raw mut (*(rt_rule)).rt_tbl_name)) as *mut u8), ((b"ipa_dflt_wan_rt\0".as_ptr()) as *const u8), (((32 as i32)) as u64));
            rt_rule_entry = (((*(rt_rule)).rules) as *mut ipa_rt_rule_add_ext_v2);
            ((*(rt_rule_entry).wrapping_offset(((0 as i32)) as isize))).at_rear = (0 as u8);
            (((*(rt_rule_entry).wrapping_offset(((0 as i32)) as isize))).rule).dst = (((121 as i32)) as u32);
            (((*(rt_rule_entry).wrapping_offset(((0 as i32)) as isize))).rule).hdr_hdl = (*(rmnet_ipa3_ctx)).qmap_hdr_hdl;
            ((((*(rt_rule_entry).wrapping_offset(((0 as i32)) as isize))).rule).attrib).attrib_mask = (((16384 as u64)) as u32);
            ((((*(rt_rule_entry).wrapping_offset(((0 as i32)) as isize))).rule).attrib).meta_data = ((ipa_get_ep_mapping((((121 as i32)) as u32))) as u32);
            ((((*(rt_rule_entry).wrapping_offset(((0 as i32)) as isize))).rule).attrib).meta_data_mask = (((255 as i32)) as u32);
            ((*(rt_rule_entry).wrapping_offset(((1 as i32)) as isize))).at_rear = (0 as u8);
            (((*(rt_rule_entry).wrapping_offset(((1 as i32)) as isize))).rule).dst = (((121 as i32)) as u32);
            (((*(rt_rule_entry).wrapping_offset(((1 as i32)) as isize))).rule).hdr_hdl = (*(rmnet_ipa3_ctx)).qmap_hdr_hdl;
            ((((*(rt_rule_entry).wrapping_offset(((1 as i32)) as isize))).rule).attrib).attrib_mask = (((16384 as u64)) as u32);
            ((((*(rt_rule_entry).wrapping_offset(((1 as i32)) as isize))).rule).attrib).meta_data = ((ipa_get_ep_mapping((((121 as i32)) as u32))) as u32);
            ((((*(rt_rule_entry).wrapping_offset(((1 as i32)) as isize))).rule).attrib).meta_data_mask = (((255 as i32)) as u32);
            { let __lp = ((&raw mut ((((*(rt_rule_entry).wrapping_offset(((1 as i32)) as isize))).rule).attrib).attrib_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as u64)) as u32))); *__lp = __nv; __nv };
            ((((((*(rt_rule_entry).wrapping_offset(((1 as i32)) as isize))).rule).attrib).u).v4).protocol = (((1 as i32)) as u8);
            if (ipa3_add_rt_rule_ext_v2(rt_rule, ((0 as i32)) != 0)) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d fail to add low lat v4 rule\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_low_lat_rt_rules\0".as_ptr()) as *const u8), (618 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d fail to add low lat v4 rule\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_low_lat_rt_rules\0".as_ptr()) as *const u8), (618 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d fail to add low lat v4 rule\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_low_lat_rt_rules\0".as_ptr()) as *const u8), (618 as i32));
                        }
                    }
                }
                ret = ((1 as i32)).wrapping_neg();
                break '__lbl_free_rule_entry;
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d low lat v4 rt rule hdl[WAN_RT_COMMON]=%x\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_low_lat_rt_rules\0".as_ptr()) as *const u8), (623 as i32), ((*(rt_rule_entry).wrapping_offset(((0 as i32)) as isize))).rt_rule_hdl);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d low lat v4 rt rule hdl[WAN_RT_COMMON]=%x\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_low_lat_rt_rules\0".as_ptr()) as *const u8), (623 as i32), ((*(rt_rule_entry).wrapping_offset(((0 as i32)) as isize))).rt_rule_hdl);
                    }
                }
            }
            (*((((((((&raw mut (*(rmnet_ipa3_ctx)).low_lat_rt_hdl)) as *mut [u32; 2])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((*(rt_rule_entry).wrapping_offset(((0 as i32)) as isize))).rt_rule_hdl;
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d low lat v4 rt rule hdl[WAN_RT_ICMP]=%x\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_low_lat_rt_rules\0".as_ptr()) as *const u8), (627 as i32), ((*(rt_rule_entry).wrapping_offset(((1 as i32)) as isize))).rt_rule_hdl);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d low lat v4 rt rule hdl[WAN_RT_ICMP]=%x\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_low_lat_rt_rules\0".as_ptr()) as *const u8), (627 as i32), ((*(rt_rule_entry).wrapping_offset(((1 as i32)) as isize))).rt_rule_hdl);
                    }
                }
            }
            (*((((((((&raw mut (*(rmnet_ipa3_ctx)).low_lat_rt_hdl)) as *mut [u32; 2])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((*(rt_rule_entry).wrapping_offset(((1 as i32)) as isize))).rt_rule_hdl;
            (*(rt_rule)).ip = (((1 as i32)) as u32);
            ((((*(rt_rule_entry).wrapping_offset(((1 as i32)) as isize))).rule).attrib).attrib_mask = (((24576 as u64)) as u32);
            ((((((*(rt_rule_entry).wrapping_offset(((1 as i32)) as isize))).rule).attrib).u).v6).next_hdr = (((1 as i32)) as u8);
            if (ipa3_add_rt_rule_ext_v2(rt_rule, ((0 as i32)) != 0)) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d fail to add low lat v6 rule\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_low_lat_rt_rules\0".as_ptr()) as *const u8), (639 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d fail to add low lat v6 rule\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_low_lat_rt_rules\0".as_ptr()) as *const u8), (639 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d fail to add low lat v6 rule\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_low_lat_rt_rules\0".as_ptr()) as *const u8), (639 as i32));
                        }
                    }
                }
                ret = ((1 as i32)).wrapping_neg();
                break '__lbl_free_rule_entry;
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d low lat v6 rt rule hdl[WAN_RT_COMMON]=%x\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_low_lat_rt_rules\0".as_ptr()) as *const u8), (644 as i32), ((*(rt_rule_entry).wrapping_offset(((0 as i32)) as isize))).rt_rule_hdl);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d low lat v6 rt rule hdl[WAN_RT_COMMON]=%x\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_low_lat_rt_rules\0".as_ptr()) as *const u8), (644 as i32), ((*(rt_rule_entry).wrapping_offset(((0 as i32)) as isize))).rt_rule_hdl);
                    }
                }
            }
            (*((((((((&raw mut (*(rmnet_ipa3_ctx)).low_lat_rt_hdl)) as *mut [u32; 2])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((*(rt_rule_entry).wrapping_offset(((0 as i32)) as isize))).rt_rule_hdl;
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d low lat v6 rt rule hdl[WAN_RT_ICMP]=%x\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_low_lat_rt_rules\0".as_ptr()) as *const u8), (648 as i32), ((*(rt_rule_entry).wrapping_offset(((1 as i32)) as isize))).rt_rule_hdl);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d low lat v6 rt rule hdl[WAN_RT_ICMP]=%x\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_low_lat_rt_rules\0".as_ptr()) as *const u8), (648 as i32), ((*(rt_rule_entry).wrapping_offset(((1 as i32)) as isize))).rt_rule_hdl);
                    }
                }
            }
            (*((((((((&raw mut (*(rmnet_ipa3_ctx)).low_lat_rt_hdl)) as *mut [u32; 2])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((*(rt_rule_entry).wrapping_offset(((1 as i32)) as isize))).rt_rule_hdl;
        } // label: free_rule_entry
        kfree((((((*(rt_rule)).rules) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    } // label: free_rule
    kfree(((rt_rule) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 659
unsafe extern "C" fn ipa3_del_dflt_wan_rt_tables() {
    let mut rt_rule: *mut ipa_ioc_del_rt_rule = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_del_rt_rule);
    let mut rt_rule_entry: *mut ipa_rt_rule_del = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rt_rule_del);
    let mut i: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut num_of_rules_per_ip_type: i32 = 0 as i32;
    let mut ip_type: u32 = 0 as u32;
    num_of_rules_per_ip_type = (if (((*(ipa3_ctx)).ipa_hw_type) >= ((((21 as i32)) as u32))) { (2 as i32) } else { (1 as i32) });
    len = (((20 as u64)) as i32);
    rt_rule = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_ioc_del_rt_rule);
    if (!(!(rt_rule).is_null())) {
        return;
    }
    (*(rt_rule)).commit = (((1 as i32)) as u8);
    (*(rt_rule)).num_hdls = (((1 as i32)) as u8);
    rt_rule_entry = (((((((&raw mut (*(rt_rule)).hdl)) as *mut ipa_rt_rule_del)).wrapping_offset(((0 as i32)) as isize))) as *mut ipa_rt_rule_del);
    (*(rt_rule_entry)).status = ((1 as i32)).wrapping_neg();
    {
        ip_type = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ip_type; let __nv = (__old).wrapping_add(1); ip_type = __nv; __old }; }
            if !(((ip_type) <= ((((1 as i32)) as u32)))) { break '__kf_loop_1; }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (num_of_rules_per_ip_type))) { break '__kf_loop_2; }
                    (*(rt_rule)).ip = ip_type;
                    (*(rt_rule_entry)).hdl = (*((((((((&raw mut (*(rmnet_ipa3_ctx)).dflt_wan_rt_hdl)) as *mut [u32; 2])).wrapping_offset((ip_type) as isize))) as *mut u32)).wrapping_offset((i) as isize));
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Deleting Route hdl:(0x%x) with ip type: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_del_dflt_wan_rt_tables\0".as_ptr()) as *const u8), (687 as i32), (*(rt_rule_entry)).hdl, ip_type);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Deleting Route hdl:(0x%x) with ip type: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_del_dflt_wan_rt_tables\0".as_ptr()) as *const u8), (687 as i32), (*(rt_rule_entry)).hdl, ip_type);
                            }
                        }
                    }
                    if (((ipa3_del_rt_rule(rt_rule)) != 0) || (((*(rt_rule_entry)).status) != 0)) {
                        {
                            { {
}
_printk(((b"\x013ipa-wan %s:%d Routing rule deletion failed\n\0".as_ptr()) as *const u8), ((b"ipa3_del_dflt_wan_rt_tables\0".as_ptr()) as *const u8), (690 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Routing rule deletion failed\n\0".as_ptr()) as *const u8), ((b"ipa3_del_dflt_wan_rt_tables\0".as_ptr()) as *const u8), (690 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Routing rule deletion failed\n\0".as_ptr()) as *const u8), ((b"ipa3_del_dflt_wan_rt_tables\0".as_ptr()) as *const u8), (690 as i32));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    kfree(((rt_rule) as *const core::ffi::c_void));
}

// source line 698
unsafe extern "C" fn ipa3_del_low_lat_rt_rule() {
    let mut rt_rule: *mut ipa_ioc_del_rt_rule = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_del_rt_rule);
    let mut rt_rule_entry: *mut ipa_rt_rule_del = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rt_rule_del);
    let mut i: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut num_of_rules_per_ip_type: i32 = 0 as i32;
    let mut ip_type: u32 = 0 as u32;
    num_of_rules_per_ip_type = (2 as i32);
    len = (((20 as u64)) as i32);
    rt_rule = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_ioc_del_rt_rule);
    if (!(!(rt_rule).is_null())) {
        return;
    }
    (*(rt_rule)).commit = (((1 as i32)) as u8);
    (*(rt_rule)).num_hdls = (((1 as i32)) as u8);
    rt_rule_entry = (((((((&raw mut (*(rt_rule)).hdl)) as *mut ipa_rt_rule_del)).wrapping_offset(((0 as i32)) as isize))) as *mut ipa_rt_rule_del);
    (*(rt_rule_entry)).status = ((1 as i32)).wrapping_neg();
    {
        ip_type = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ip_type; let __nv = (__old).wrapping_add(1); ip_type = __nv; __old }; }
            if !(((ip_type) <= ((((1 as i32)) as u32)))) { break '__kf_loop_1; }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (num_of_rules_per_ip_type))) { break '__kf_loop_2; }
                    (*(rt_rule)).ip = ip_type;
                    (*(rt_rule_entry)).hdl = (*((((((((&raw mut (*(rmnet_ipa3_ctx)).low_lat_rt_hdl)) as *mut [u32; 2])).wrapping_offset((ip_type) as isize))) as *mut u32)).wrapping_offset((i) as isize));
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Deleting Route hdl:(0x%x) with ip type: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_del_low_lat_rt_rule\0".as_ptr()) as *const u8), (725 as i32), (*(rt_rule_entry)).hdl, ip_type);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Deleting Route hdl:(0x%x) with ip type: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_del_low_lat_rt_rule\0".as_ptr()) as *const u8), (725 as i32), (*(rt_rule_entry)).hdl, ip_type);
                            }
                        }
                    }
                    if (((ipa3_del_rt_rule(rt_rule)) != 0) || (((*(rt_rule_entry)).status) != 0)) {
                        {
                            { {
}
_printk(((b"\x013ipa-wan %s:%d Routing rule deletion failed\n\0".as_ptr()) as *const u8), ((b"ipa3_del_low_lat_rt_rule\0".as_ptr()) as *const u8), (728 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Routing rule deletion failed\n\0".as_ptr()) as *const u8), ((b"ipa3_del_low_lat_rt_rule\0".as_ptr()) as *const u8), (728 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Routing rule deletion failed\n\0".as_ptr()) as *const u8), ((b"ipa3_del_low_lat_rt_rule\0".as_ptr()) as *const u8), (728 as i32));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    kfree(((rt_rule) as *const core::ffi::c_void));
}

// source line 736
unsafe extern "C" fn ipa3_copy_qmi_flt_rule_ex(mut q6_ul_flt_rule_ptr: *mut ipa_ioc_ext_intf_prop, mut flt_spec_ptr_void: *mut core::ffi::c_void) {
    let mut j: i32 = 0 as i32;
    let mut flt_spec_ptr: *mut ipa_filter_spec_ex_type_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_filter_spec_ex_type_v01);
    let mut q6_ul_filter_nat_ptr: *mut ipa_ipfltr_range_eq_16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ipfltr_range_eq_16);
    let mut filter_spec_nat_ptr: *mut ipa_ipfltr_range_eq_16_type_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ipfltr_range_eq_16_type_v01);
    flt_spec_ptr = ((flt_spec_ptr_void) as *mut ipa_filter_spec_ex_type_v01);
    (*(q6_ul_flt_rule_ptr)).ip = (((*(flt_spec_ptr)).ip_type) as u32);
    (*(q6_ul_flt_rule_ptr)).action = (((*(flt_spec_ptr)).filter_action) as u32);
    if (((((*(flt_spec_ptr)).is_routing_table_index_valid) as i32)) == ((1 as i32))) {
        (*(q6_ul_flt_rule_ptr)).rt_tbl_idx = (*(flt_spec_ptr)).route_table_index;
    }
    if (((((*(flt_spec_ptr)).is_mux_id_valid) as i32)) == ((1 as i32))) {
        (*(q6_ul_flt_rule_ptr)).mux_id = (((*(flt_spec_ptr)).mux_id) as u8);
    }
    (*(q6_ul_flt_rule_ptr)).rule_id = (*(flt_spec_ptr)).rule_id;
    (*(q6_ul_flt_rule_ptr)).is_rule_hashable = (*(flt_spec_ptr)).is_rule_hashable;
    ((*(q6_ul_flt_rule_ptr)).eq_attrib).rule_eq_bitmap = ((*(flt_spec_ptr)).filter_rule).rule_eq_bitmap;
    ((*(q6_ul_flt_rule_ptr)).eq_attrib).tos_eq_present = ((*(flt_spec_ptr)).filter_rule).tos_eq_present;
    ((*(q6_ul_flt_rule_ptr)).eq_attrib).tos_eq = ((*(flt_spec_ptr)).filter_rule).tos_eq;
    ((*(q6_ul_flt_rule_ptr)).eq_attrib).protocol_eq_present = ((*(flt_spec_ptr)).filter_rule).protocol_eq_present;
    ((*(q6_ul_flt_rule_ptr)).eq_attrib).protocol_eq = ((*(flt_spec_ptr)).filter_rule).protocol_eq;
    ((*(q6_ul_flt_rule_ptr)).eq_attrib).num_ihl_offset_range_16 = ((*(flt_spec_ptr)).filter_rule).num_ihl_offset_range_16;
    {
        j = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < (((((*(q6_ul_flt_rule_ptr)).eq_attrib).num_ihl_offset_range_16) as i32)))) { break '__kf_loop_1; }
            q6_ul_filter_nat_ptr = (((((((&raw mut ((*(q6_ul_flt_rule_ptr)).eq_attrib).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((j) as isize))) as *mut ipa_ipfltr_range_eq_16);
            filter_spec_nat_ptr = (((((((&raw mut ((*(flt_spec_ptr)).filter_rule).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16_type_v01)).wrapping_offset((j) as isize))) as *mut ipa_ipfltr_range_eq_16_type_v01);
            (*(q6_ul_filter_nat_ptr)).offset = (((*(filter_spec_nat_ptr)).offset) as i8);
            (*(q6_ul_filter_nat_ptr)).range_low = (*(filter_spec_nat_ptr)).range_low;
            (*(q6_ul_filter_nat_ptr)).range_high = (*(filter_spec_nat_ptr)).range_high;
        }
    }
    ((*(q6_ul_flt_rule_ptr)).eq_attrib).num_offset_meq_32 = ((*(flt_spec_ptr)).filter_rule).num_offset_meq_32;
    {
        j = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < (((((*(q6_ul_flt_rule_ptr)).eq_attrib).num_offset_meq_32) as i32)))) { break '__kf_loop_2; }
            ((*((((&raw mut ((*(q6_ul_flt_rule_ptr)).eq_attrib).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((j) as isize))).offset = ((((*((((&raw mut ((*(flt_spec_ptr)).filter_rule).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32_type_v01)).wrapping_offset((j) as isize))).offset) as i8);
            ((*((((&raw mut ((*(q6_ul_flt_rule_ptr)).eq_attrib).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((j) as isize))).mask = ((*((((&raw mut ((*(flt_spec_ptr)).filter_rule).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32_type_v01)).wrapping_offset((j) as isize))).mask;
            ((*((((&raw mut ((*(q6_ul_flt_rule_ptr)).eq_attrib).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((j) as isize))).value = ((*((((&raw mut ((*(flt_spec_ptr)).filter_rule).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32_type_v01)).wrapping_offset((j) as isize))).value;
        }
    }
    ((*(q6_ul_flt_rule_ptr)).eq_attrib).tc_eq_present = ((*(flt_spec_ptr)).filter_rule).tc_eq_present;
    ((*(q6_ul_flt_rule_ptr)).eq_attrib).tc_eq = ((*(flt_spec_ptr)).filter_rule).tc_eq;
    ((*(q6_ul_flt_rule_ptr)).eq_attrib).fl_eq_present = ((*(flt_spec_ptr)).filter_rule).flow_eq_present;
    ((*(q6_ul_flt_rule_ptr)).eq_attrib).fl_eq = ((*(flt_spec_ptr)).filter_rule).flow_eq;
    ((*(q6_ul_flt_rule_ptr)).eq_attrib).ihl_offset_eq_16_present = ((*(flt_spec_ptr)).filter_rule).ihl_offset_eq_16_present;
    (((*(q6_ul_flt_rule_ptr)).eq_attrib).ihl_offset_eq_16).offset = (((((*(flt_spec_ptr)).filter_rule).ihl_offset_eq_16).offset) as i8);
    (((*(q6_ul_flt_rule_ptr)).eq_attrib).ihl_offset_eq_16).value = (((*(flt_spec_ptr)).filter_rule).ihl_offset_eq_16).value;
    ((*(q6_ul_flt_rule_ptr)).eq_attrib).ihl_offset_eq_32_present = ((*(flt_spec_ptr)).filter_rule).ihl_offset_eq_32_present;
    (((*(q6_ul_flt_rule_ptr)).eq_attrib).ihl_offset_eq_32).offset = (((((*(flt_spec_ptr)).filter_rule).ihl_offset_eq_32).offset) as i8);
    (((*(q6_ul_flt_rule_ptr)).eq_attrib).ihl_offset_eq_32).value = (((*(flt_spec_ptr)).filter_rule).ihl_offset_eq_32).value;
    ((*(q6_ul_flt_rule_ptr)).eq_attrib).num_ihl_offset_meq_32 = ((*(flt_spec_ptr)).filter_rule).num_ihl_offset_meq_32;
    {
        j = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < (((((*(q6_ul_flt_rule_ptr)).eq_attrib).num_ihl_offset_meq_32) as i32)))) { break '__kf_loop_3; }
            ((*((((&raw mut ((*(q6_ul_flt_rule_ptr)).eq_attrib).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((j) as isize))).offset = ((((*((((&raw mut ((*(flt_spec_ptr)).filter_rule).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32_type_v01)).wrapping_offset((j) as isize))).offset) as i8);
            ((*((((&raw mut ((*(q6_ul_flt_rule_ptr)).eq_attrib).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((j) as isize))).mask = ((*((((&raw mut ((*(flt_spec_ptr)).filter_rule).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32_type_v01)).wrapping_offset((j) as isize))).mask;
            ((*((((&raw mut ((*(q6_ul_flt_rule_ptr)).eq_attrib).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((j) as isize))).value = ((*((((&raw mut ((*(flt_spec_ptr)).filter_rule).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32_type_v01)).wrapping_offset((j) as isize))).value;
        }
    }
    ((*(q6_ul_flt_rule_ptr)).eq_attrib).num_offset_meq_128 = ((*(flt_spec_ptr)).filter_rule).num_offset_meq_128;
    {
        j = (0 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < (((((*(q6_ul_flt_rule_ptr)).eq_attrib).num_offset_meq_128) as i32)))) { break '__kf_loop_4; }
            ((*((((&raw mut ((*(q6_ul_flt_rule_ptr)).eq_attrib).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset((j) as isize))).offset = ((((*((((&raw mut ((*(flt_spec_ptr)).filter_rule).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128_type_v01)).wrapping_offset((j) as isize))).offset) as i8);
            memcpy((((((&raw mut ((*((((&raw mut ((*(q6_ul_flt_rule_ptr)).eq_attrib).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset((j) as isize))).mask)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*((((&raw mut ((*(flt_spec_ptr)).filter_rule).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128_type_v01)).wrapping_offset((j) as isize))).mask)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u64));
            memcpy((((((&raw mut ((*((((&raw mut ((*(q6_ul_flt_rule_ptr)).eq_attrib).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset((j) as isize))).value)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*((((&raw mut ((*(flt_spec_ptr)).filter_rule).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128_type_v01)).wrapping_offset((j) as isize))).value)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u64));
        }
    }
    ((*(q6_ul_flt_rule_ptr)).eq_attrib).metadata_meq32_present = ((*(flt_spec_ptr)).filter_rule).metadata_meq32_present;
    (((*(q6_ul_flt_rule_ptr)).eq_attrib).metadata_meq32).offset = (((((*(flt_spec_ptr)).filter_rule).metadata_meq32).offset) as i8);
    (((*(q6_ul_flt_rule_ptr)).eq_attrib).metadata_meq32).mask = (((*(flt_spec_ptr)).filter_rule).metadata_meq32).mask;
    (((*(q6_ul_flt_rule_ptr)).eq_attrib).metadata_meq32).value = (((*(flt_spec_ptr)).filter_rule).metadata_meq32).value;
    ((*(q6_ul_flt_rule_ptr)).eq_attrib).ipv4_frag_eq_present = ((*(flt_spec_ptr)).filter_rule).ipv4_frag_eq_present;
}

// source line 862
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_copy_ul_filter_rule_to_ipa(mut rule_req: *mut ipa_install_fltr_rule_req_msg_v01) -> i32 {
    let mut i: i32 = 0 as i32;
    '__lbl_success: {
        '__lbl_failure: {
            mutex_lock((((&raw mut (*(rmnet_ipa3_ctx)).add_mux_channel_lock)) as *mut mutex));
            if (((((((*(rule_req)).filter_spec_ex_list_valid) as i32)) == ((1 as i32)))) && ((((((*(rule_req)).filter_spec_ex2_list_valid) as i32)) == ((0 as i32))))) {
                (*(rmnet_ipa3_ctx)).num_q6_rules = (((*(rule_req)).filter_spec_ex_list_len) as i32);
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Received (%d) install_flt_req_ex_list\n\0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (874 as i32), (*(rmnet_ipa3_ctx)).num_q6_rules);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Received (%d) install_flt_req_ex_list\n\0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (874 as i32), (*(rmnet_ipa3_ctx)).num_q6_rules);
                        }
                    }
                }
            } else {
                if (((((((*(rule_req)).filter_spec_ex2_list_valid) as i32)) == ((1 as i32)))) && ((((((*(rule_req)).filter_spec_ex_list_valid) as i32)) == ((0 as i32))))) {
                    (*(rmnet_ipa3_ctx)).num_q6_rules = (((*(rule_req)).filter_spec_ex2_list_len) as i32);
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Received (%d) install_flt_req_ex2_list\n\0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (880 as i32), (*(rmnet_ipa3_ctx)).num_q6_rules);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Received (%d) install_flt_req_ex2_list\n\0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (880 as i32), (*(rmnet_ipa3_ctx)).num_q6_rules);
                            }
                        }
                    }
                } else {
                    (*(rmnet_ipa3_ctx)).num_q6_rules = (0 as i32);
                    if (((((*(rule_req)).filter_spec_ex2_list_valid) as i32)) == ((1 as i32))) {
                        { {
}
_printk(((b"\x013ipa-wan %s:%d both ex and ex2 flt rules are set to valid\n\0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (885 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d both ex and ex2 flt rules are set to valid\n\0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (885 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d both ex and ex2 flt rules are set to valid\n\0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (885 as i32));
                            }
                        }
                    } else {
                        { {
}
_printk(((b"\x013ipa-wan %s:%d got no UL rules from modem\n\0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (887 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d got no UL rules from modem\n\0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (887 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d got no UL rules from modem\n\0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (887 as i32));
                            }
                        }
                    }
                    mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).add_mux_channel_lock)) as *mut mutex));
                    return ((22 as i32)).wrapping_neg();
                }
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(rmnet_ipa3_ctx)).num_q6_rules))) { break '__kf_loop_1; }
                    if ((i) == ((35 as i32))) {
                        {
                            { {
}
_printk(((b"\x013ipa-wan %s:%d Reaching (%d) max cache \0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (898 as i32), (35 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Reaching (%d) max cache \0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (898 as i32), (35 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Reaching (%d) max cache \0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (898 as i32), (35 as i32));
                                }
                            }
                        }
                        {
                            { {
}
_printk(((b"\x013ipa-wan %s:%d  however total (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (900 as i32), (*(rmnet_ipa3_ctx)).num_q6_rules) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d  however total (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (900 as i32), (*(rmnet_ipa3_ctx)).num_q6_rules);
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d  however total (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (900 as i32), (*(rmnet_ipa3_ctx)).num_q6_rules);
                                }
                            }
                        }
                        break '__lbl_failure;
                    }
                    if (((((*(rule_req)).filter_spec_ex_list_valid) as i32)) == ((1 as i32))) {
                        ipa3_copy_qmi_flt_rule_ex((((((((&raw mut (*(ipa3_qmi_ctx)).q6_ul_filter_rule)) as *mut ipa_ioc_ext_intf_prop)).wrapping_offset((i) as isize))) as *mut ipa_ioc_ext_intf_prop), (((((((((&raw mut (*(rule_req)).filter_spec_ex_list)) as *mut ipa_filter_spec_ex_type_v01)).wrapping_offset((i) as isize))) as *mut ipa_filter_spec_ex_type_v01)) as *mut core::ffi::c_void));
                    } else {
                        if (((((*(rule_req)).filter_spec_ex2_list_valid) as i32)) == ((1 as i32))) {
                            ipa3_copy_qmi_flt_rule_ex((((((((&raw mut (*(ipa3_qmi_ctx)).q6_ul_filter_rule)) as *mut ipa_ioc_ext_intf_prop)).wrapping_offset((i) as isize))) as *mut ipa_ioc_ext_intf_prop), (((((((((&raw mut (*(rule_req)).filter_spec_ex2_list)) as *mut ipa_filter_spec_ex2_type_v01)).wrapping_offset((i) as isize))) as *mut ipa_filter_spec_ex2_type_v01)) as *mut core::ffi::c_void));
                        }
                    }
                }
            }
            if ((*(rule_req)).xlat_filter_indices_list_valid) != 0 {
                if (((*(rule_req)).xlat_filter_indices_list_len) > ((((*(rmnet_ipa3_ctx)).num_q6_rules) as u32))) {
                    {
                        { {
}
_printk(((b"\x013ipa-wan %s:%d Number of xlat indices is not valid: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (917 as i32), (*(rule_req)).xlat_filter_indices_list_len) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Number of xlat indices is not valid: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (917 as i32), (*(rule_req)).xlat_filter_indices_list_len);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Number of xlat indices is not valid: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (917 as i32), (*(rule_req)).xlat_filter_indices_list_len);
                            }
                        }
                    }
                    break '__lbl_failure;
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Receive %d XLAT indices: \0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (921 as i32), (*(rule_req)).xlat_filter_indices_list_len);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Receive %d XLAT indices: \0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (921 as i32), (*(rule_req)).xlat_filter_indices_list_len);
                        }
                    }
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(rule_req)).xlat_filter_indices_list_len))) { break '__kf_loop_2; }
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d %d \0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (923 as i32), (*((((&raw mut (*(rule_req)).xlat_filter_indices_list)) as *mut u32)).wrapping_offset((i) as isize)));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d %d \0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (923 as i32), (*((((&raw mut (*(rule_req)).xlat_filter_indices_list)) as *mut u32)).wrapping_offset((i) as isize)));
                            }
                        }
                    }
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (924 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (924 as i32));
                        }
                    }
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(rule_req)).xlat_filter_indices_list_len))) { break '__kf_loop_3; }
                        if (((*((((&raw mut (*(rule_req)).xlat_filter_indices_list)) as *mut u32)).wrapping_offset((i) as isize))) >= ((((*(rmnet_ipa3_ctx)).num_q6_rules) as u32))) {
                            {
                                { {
}
_printk(((b"\x013ipa-wan %s:%d Xlat rule idx is wrong: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (930 as i32), (*((((&raw mut (*(rule_req)).xlat_filter_indices_list)) as *mut u32)).wrapping_offset((i) as isize))) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Xlat rule idx is wrong: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (930 as i32), (*((((&raw mut (*(rule_req)).xlat_filter_indices_list)) as *mut u32)).wrapping_offset((i) as isize)));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Xlat rule idx is wrong: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (930 as i32), (*((((&raw mut (*(rule_req)).xlat_filter_indices_list)) as *mut u32)).wrapping_offset((i) as isize)));
                                    }
                                }
                            }
                            break '__lbl_failure;
                        } else {
                            ((*((((&raw mut (*(ipa3_qmi_ctx)).q6_ul_filter_rule)) as *mut ipa_ioc_ext_intf_prop)).wrapping_offset(((*((((&raw mut (*(rule_req)).xlat_filter_indices_list)) as *mut u32)).wrapping_offset((i) as isize))) as isize))).is_xlat_rule = (((1 as i32)) as u8);
                            {
                                (0 as i32);
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Rule %d is xlat rule\n\0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (937 as i32), (*((((&raw mut (*(rule_req)).xlat_filter_indices_list)) as *mut u32)).wrapping_offset((i) as isize)));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Rule %d is xlat rule\n\0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (937 as i32), (*((((&raw mut (*(rule_req)).xlat_filter_indices_list)) as *mut u32)).wrapping_offset((i) as isize)));
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if ((*(rule_req)).ul_firewall_indices_list_valid) != 0 {
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Receive ul_firewall_indices_list_len = (%d)\0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (944 as i32), (*(rule_req)).ul_firewall_indices_list_len);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Receive ul_firewall_indices_list_len = (%d)\0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (944 as i32), (*(rule_req)).ul_firewall_indices_list_len);
                        }
                    }
                }
                if (((*(rule_req)).ul_firewall_indices_list_len) > ((((*(rmnet_ipa3_ctx)).num_q6_rules) as u32))) {
                    {
                        { {
}
_printk(((b"\x013ipa-wan %s:%d UL rule indices are not valid: (%d/%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (950 as i32), (*(rule_req)).xlat_filter_indices_list_len, (*(rmnet_ipa3_ctx)).num_q6_rules) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d UL rule indices are not valid: (%d/%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (950 as i32), (*(rule_req)).xlat_filter_indices_list_len, (*(rmnet_ipa3_ctx)).num_q6_rules);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d UL rule indices are not valid: (%d/%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (950 as i32), (*(rule_req)).xlat_filter_indices_list_len, (*(rmnet_ipa3_ctx)).num_q6_rules);
                            }
                        }
                    }
                    break '__lbl_failure;
                }
                (*(ipa3_qmi_ctx)).ul_firewall_indices_list_valid = (((1 as i32)) as u8);
                (*(ipa3_qmi_ctx)).ul_firewall_indices_list_len = (*(rule_req)).ul_firewall_indices_list_len;
                {
                    i = (0 as i32);
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(rule_req)).ul_firewall_indices_list_len))) { break '__kf_loop_4; }
                        (*((((&raw mut (*(ipa3_qmi_ctx)).ul_firewall_indices_list)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(rule_req)).ul_firewall_indices_list)) as *mut u32)).wrapping_offset((i) as isize));
                    }
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_5: bool = true;
                    '__kf_loop_5: loop {
                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(rule_req)).ul_firewall_indices_list_len))) { break '__kf_loop_5; }
                        if (((*((((&raw mut (*(rule_req)).ul_firewall_indices_list)) as *mut u32)).wrapping_offset((i) as isize))) >= ((((*(rmnet_ipa3_ctx)).num_q6_rules) as u32))) {
                            {
                                { {
}
_printk(((b"\x013ipa-wan %s:%d UL rule idx is wrong: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (967 as i32), (*((((&raw mut (*(rule_req)).ul_firewall_indices_list)) as *mut u32)).wrapping_offset((i) as isize))) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d UL rule idx is wrong: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (967 as i32), (*((((&raw mut (*(rule_req)).ul_firewall_indices_list)) as *mut u32)).wrapping_offset((i) as isize)));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d UL rule idx is wrong: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_copy_ul_filter_rule_to_ipa\0".as_ptr()) as *const u8), (967 as i32), (*((((&raw mut (*(rule_req)).ul_firewall_indices_list)) as *mut u32)).wrapping_offset((i) as isize)));
                                    }
                                }
                            }
                            break '__lbl_failure;
                        } else {
                            ((*((((&raw mut (*(ipa3_qmi_ctx)).q6_ul_filter_rule)) as *mut ipa_ioc_ext_intf_prop)).wrapping_offset(((*((((&raw mut (*(rule_req)).ul_firewall_indices_list)) as *mut u32)).wrapping_offset((i) as isize))) as isize))).replicate_needed = (((1 as i32)) as u8);
                        }
                    }
                }
            }
            break '__lbl_success;
        } // label: failure
        (*(rmnet_ipa3_ctx)).num_q6_rules = (0 as i32);
        memset((((((&raw mut (*(ipa3_qmi_ctx)).q6_ul_filter_rule)) as *mut ipa_ioc_ext_intf_prop)) as *mut core::ffi::c_void), (0 as i32), (7560u64));
        mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).add_mux_channel_lock)) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    } // label: success
    mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).add_mux_channel_lock)) as *mut mutex));
    return (0 as i32);
    0 as i32
}

// source line 992
unsafe extern "C" fn ipa3_wwan_add_ul_flt_rule_to_ipa() -> i32 {
    let mut pyld_sz: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut retval: i32 = (0 as i32);
    let mut param: *mut ipa_ioc_add_flt_rule = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_add_flt_rule);
    let mut flt_rule_entry: ipa_flt_rule_add = core::mem::zeroed::<ipa_flt_rule_add>();
    let mut req: *mut ipa_fltr_installed_notif_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_fltr_installed_notif_req_msg_v01);
    pyld_sz = (((388 as u64)) as u32);
    param = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((pyld_sz) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((pyld_sz) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_ioc_add_flt_rule);
    if (!(!(param).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1908u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1908u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_fltr_installed_notif_req_msg_v01);
    if (!(!(req).is_null())) {
        kfree(((param) as *const core::ffi::c_void));
        return ((12 as i32)).wrapping_neg();
    }
    (*(param)).commit = (((1 as i32)) as u8);
    (*(param)).ep = (((34 as i32)) as u32);
    (*(param)).global = (0 as u8);
    (*(param)).num_rules = (((1 as i32)) as u8);
    memset(((req) as *mut core::ffi::c_void), (0 as i32), (1908u64));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(rmnet_ipa3_ctx)).num_q6_rules))) { break '__kf_loop_1; }
            (*(param)).ip = ((*((((&raw mut (*(ipa3_qmi_ctx)).q6_ul_filter_rule)) as *mut ipa_ioc_ext_intf_prop)).wrapping_offset((i) as isize))).ip;
            memset((((((&raw mut (flt_rule_entry))) as *mut ipa_flt_rule_add)) as *mut core::ffi::c_void), (0 as i32), (372u64));
            (flt_rule_entry).at_rear = (((1 as i32)) as u8);
            ((flt_rule_entry).rule).action = ((*((((&raw mut (*(ipa3_qmi_ctx)).q6_ul_filter_rule)) as *mut ipa_ioc_ext_intf_prop)).wrapping_offset((i) as isize))).action;
            ((flt_rule_entry).rule).rt_tbl_idx = ((*((((&raw mut (*(ipa3_qmi_ctx)).q6_ul_filter_rule)) as *mut ipa_ioc_ext_intf_prop)).wrapping_offset((i) as isize))).rt_tbl_idx;
            ((flt_rule_entry).rule).retain_hdr = (((1 as i32)) as u8);
            ((flt_rule_entry).rule).hashable = ((*((((&raw mut (*(ipa3_qmi_ctx)).q6_ul_filter_rule)) as *mut ipa_ioc_ext_intf_prop)).wrapping_offset((i) as isize))).is_rule_hashable;
            ((flt_rule_entry).rule).rule_id = ((((*((((&raw mut (*(ipa3_qmi_ctx)).q6_ul_filter_rule)) as *mut ipa_ioc_ext_intf_prop)).wrapping_offset((i) as isize))).rule_id) as u16);
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d install-IPA index(%d),rt-tbl:(%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_add_ul_flt_rule_to_ipa\0".as_ptr()) as *const u8), (1036 as i32), i, ((flt_rule_entry).rule).rt_tbl_idx);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d install-IPA index(%d),rt-tbl:(%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_add_ul_flt_rule_to_ipa\0".as_ptr()) as *const u8), (1036 as i32), i, ((flt_rule_entry).rule).rt_tbl_idx);
                    }
                }
            }
            ((flt_rule_entry).rule).eq_attrib_type = (((1 as i32)) as u8);
            memcpy((((((&raw mut ((flt_rule_entry).rule).eq_attrib)) as *mut ipa_ipfltri_rule_eq)) as *mut core::ffi::c_void), (((((&raw mut ((*((((&raw mut (*(ipa3_qmi_ctx)).q6_ul_filter_rule)) as *mut ipa_ioc_ext_intf_prop)).wrapping_offset((i) as isize))).eq_attrib)) as *mut ipa_ipfltri_rule_eq)) as *const core::ffi::c_void), (184u64));
            memcpy((((((((((&raw mut (*(param)).rules)) as *mut ipa_flt_rule_add)).wrapping_offset(((0 as i32)) as isize))) as *mut ipa_flt_rule_add)) as *mut core::ffi::c_void), (((((&raw mut (flt_rule_entry))) as *mut ipa_flt_rule_add)) as *const core::ffi::c_void), (372u64));
            if (ipa3_add_flt_rule(param)) != 0 {
                retval = ((14 as i32)).wrapping_neg();
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d add A7 UL filter rule(%d) failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_add_ul_flt_rule_to_ipa\0".as_ptr()) as *const u8), (1045 as i32), i) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d add A7 UL filter rule(%d) failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_add_ul_flt_rule_to_ipa\0".as_ptr()) as *const u8), (1045 as i32), i);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d add A7 UL filter rule(%d) failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_add_ul_flt_rule_to_ipa\0".as_ptr()) as *const u8), (1045 as i32), i);
                        }
                    }
                }
            } else {
                (*((((&raw mut (*(ipa3_qmi_ctx)).q6_ul_filter_rule_hdl)) as *mut u32)).wrapping_offset((i) as isize)) = ((*((((&raw mut (*(param)).rules)) as *mut ipa_flt_rule_add)).wrapping_offset(((0 as i32)) as isize))).flt_rule_hdl;
            }
        }
    }
    (*(req)).source_pipe_index = ((ipa_get_ep_mapping((((34 as i32)) as u32))) as u32);
    if (((*(req)).source_pipe_index) == (((((1 as i32)).wrapping_neg()) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d ep mapping failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_add_ul_flt_rule_to_ipa\0".as_ptr()) as *const u8), (1057 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ep mapping failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_add_ul_flt_rule_to_ipa\0".as_ptr()) as *const u8), (1057 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ep mapping failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_add_ul_flt_rule_to_ipa\0".as_ptr()) as *const u8), (1057 as i32));
                }
            }
        }
        retval = ((14 as i32)).wrapping_neg();
    }
    (*(req)).install_status = (0 as i32);
    (*(req)).rule_id_valid = (((1 as i32)) as u8);
    (*(req)).rule_id_len = (((*(rmnet_ipa3_ctx)).num_q6_rules) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(rmnet_ipa3_ctx)).num_q6_rules))) { break '__kf_loop_2; }
            (*((((&raw mut (*(req)).rule_id)) as *mut u32)).wrapping_offset((i) as isize)) = ((*((((&raw mut (*(ipa3_qmi_ctx)).q6_ul_filter_rule)) as *mut ipa_ioc_ext_intf_prop)).wrapping_offset((i) as isize))).rule_id;
        }
    }
    if (ipa3_qmi_filter_notify_send(req)) != 0 {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d add filter rule index on A7-RX failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_add_ul_flt_rule_to_ipa\0".as_ptr()) as *const u8), (1069 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d add filter rule index on A7-RX failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_add_ul_flt_rule_to_ipa\0".as_ptr()) as *const u8), (1069 as i32));
                }
            }
        }
        retval = ((14 as i32)).wrapping_neg();
    }
    (*(rmnet_ipa3_ctx)).old_num_q6_rules = (*(rmnet_ipa3_ctx)).num_q6_rules;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d add (%d) filter rule index on A7-RX\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_add_ul_flt_rule_to_ipa\0".as_ptr()) as *const u8), (1074 as i32), (*(rmnet_ipa3_ctx)).old_num_q6_rules);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d add (%d) filter rule index on A7-RX\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_add_ul_flt_rule_to_ipa\0".as_ptr()) as *const u8), (1074 as i32), (*(rmnet_ipa3_ctx)).old_num_q6_rules);
            }
        }
    }
    kfree(((param) as *const core::ffi::c_void));
    kfree(((req) as *const core::ffi::c_void));
    return retval;
}

// source line 1080
unsafe extern "C" fn ipa3_wwan_del_ul_flt_rule_to_ipa() -> i32 {
    let mut pyld_sz: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut retval: i32 = (0 as i32);
    let mut param: *mut ipa_ioc_del_flt_rule = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_del_flt_rule);
    let mut flt_rule_entry: ipa_flt_rule_del = core::mem::zeroed::<ipa_flt_rule_del>();
    pyld_sz = (((20 as u64)) as u32);
    param = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((pyld_sz) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((pyld_sz) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_ioc_del_flt_rule);
    if (!(!(param).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(param)).commit = (((1 as i32)) as u8);
    (*(param)).num_hdls = (((1 as i32)) as u8);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(rmnet_ipa3_ctx)).old_num_q6_rules))) { break '__kf_loop_1; }
            (*(param)).ip = ((*((((&raw mut (*(ipa3_qmi_ctx)).q6_ul_filter_rule)) as *mut ipa_ioc_ext_intf_prop)).wrapping_offset((i) as isize))).ip;
            memset((((((&raw mut (flt_rule_entry))) as *mut ipa_flt_rule_del)) as *mut core::ffi::c_void), (0 as i32), (8u64));
            (flt_rule_entry).hdl = (*((((&raw mut (*(ipa3_qmi_ctx)).q6_ul_filter_rule_hdl)) as *mut u32)).wrapping_offset((i) as isize));
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d delete-IPA rule index(%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_del_ul_flt_rule_to_ipa\0".as_ptr()) as *const u8), (1102 as i32), i);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d delete-IPA rule index(%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_del_ul_flt_rule_to_ipa\0".as_ptr()) as *const u8), (1102 as i32), i);
                    }
                }
            }
            memcpy((((((((((&raw mut (*(param)).hdl)) as *mut ipa_flt_rule_del)).wrapping_offset(((0 as i32)) as isize))) as *mut ipa_flt_rule_del)) as *mut core::ffi::c_void), (((((&raw mut (flt_rule_entry))) as *mut ipa_flt_rule_del)) as *const core::ffi::c_void), (8u64));
            if (ipa3_del_flt_rule(param)) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d del A7 UL filter rule(%d) failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_del_ul_flt_rule_to_ipa\0".as_ptr()) as *const u8), (1106 as i32), i) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d del A7 UL filter rule(%d) failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_del_ul_flt_rule_to_ipa\0".as_ptr()) as *const u8), (1106 as i32), i);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d del A7 UL filter rule(%d) failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_del_ul_flt_rule_to_ipa\0".as_ptr()) as *const u8), (1106 as i32), i);
                        }
                    }
                }
                kfree(((param) as *const core::ffi::c_void));
                return ((14 as i32)).wrapping_neg();
            }
        }
    }
    (*(rmnet_ipa3_ctx)).a7_ul_flt_set = ((0 as i32)) != 0;
    (*(rmnet_ipa3_ctx)).old_num_q6_rules = (0 as i32);
    kfree(((param) as *const core::ffi::c_void));
    return retval;
}

// source line 1120
unsafe extern "C" fn ipa3_find_mux_channel_index(mut mux_id: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((15 as i32)))) { break '__kf_loop_1; }
            if ((mux_id) == (((*((((&raw mut (*(rmnet_ipa3_ctx)).mux_channel)) as *mut ipa3_rmnet_mux_val)).wrapping_offset((i) as isize))).mux_id)) {
                return i;
            }
        }
    }
    return (15 as i32);
}

// source line 1131
unsafe extern "C" fn find_vchannel_name_index(mut vchannel_name: *const u8) -> i32 {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(rmnet_ipa3_ctx)).rmnet_index))) { break '__kf_loop_1; }
            if ((strcmp((((((&raw mut ((*((((&raw mut (*(rmnet_ipa3_ctx)).mux_channel)) as *mut ipa3_rmnet_mux_val)).wrapping_offset((i) as isize))).vchannel_name)) as *mut i8)) as *const u8), vchannel_name)) == ((0 as i32))) {
                return i;
            }
        }
    }
    return (15 as i32);
}

// source line 1143
unsafe extern "C" fn find_upstream_type(mut upstreamIface: *const u8) -> u32 {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((15 as i32)))) { break '__kf_loop_1; }
            if ((strcmp((((((&raw mut ((*((((&raw mut (*(rmnet_ipa3_ctx)).mux_channel)) as *mut ipa3_rmnet_mux_val)).wrapping_offset((i) as isize))).vchannel_name)) as *mut i8)) as *const u8), upstreamIface)) == ((0 as i32))) {
                return (((1 as i32)) as u32);
            }
        }
    }
    if ((((strcmp(((b"wlan0\0".as_ptr()) as *const u8), upstreamIface)) == ((0 as i32)))) || (((strcmp(((b"wlan1\0".as_ptr()) as *const u8), upstreamIface)) == ((0 as i32))))) {
        return (((2 as i32)) as u32);
    } else {
        return (((15 as i32)) as u32);
    }
    0 as u32
}

// source line 1160
unsafe extern "C" fn ipa3_wwan_register_to_ipa(mut index: i32) -> i32 {
    let mut tx_properties: ipa_tx_intf = core::mem::zeroed::<ipa_tx_intf>();
    let mut tx_ioc_properties: [ipa_ioc_tx_intf_prop; 2] = core::mem::zeroed::<[ipa_ioc_tx_intf_prop; 2]>();
    let mut tx_ipv4_property: *mut ipa_ioc_tx_intf_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_tx_intf_prop);
    let mut tx_ipv6_property: *mut ipa_ioc_tx_intf_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_tx_intf_prop);
    let mut rx_properties: ipa_rx_intf = core::mem::zeroed::<ipa_rx_intf>();
    let mut rx_ioc_properties: [ipa_ioc_rx_intf_prop; 2] = core::mem::zeroed::<[ipa_ioc_rx_intf_prop; 2]>();
    let mut rx_ipv4_property: *mut ipa_ioc_rx_intf_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_rx_intf_prop);
    let mut rx_ipv6_property: *mut ipa_ioc_rx_intf_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_rx_intf_prop);
    let mut ext_properties: ipa_ext_intf = core::mem::zeroed::<ipa_ext_intf>();
    let mut ext_ioc_properties: *mut ipa_ioc_ext_intf_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_ext_intf_prop);
    let mut pyld_sz: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__3: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail: {
        '__lbl_end: {
            tx_properties = { let mut __init: ipa_tx_intf = core::mem::zeroed();
__init.num_props = (0 as u32);
__init };
            tx_ioc_properties = { let mut __init: [ipa_ioc_tx_intf_prop; 2] = core::mem::zeroed();
__init[0].ip = (0 as u32);
__init[1].ip = (0 as u32);
__init };
            rx_properties = { let mut __init: ipa_rx_intf = core::mem::zeroed();
__init.num_props = (0 as u32);
__init };
            rx_ioc_properties = { let mut __init: [ipa_ioc_rx_intf_prop; 2] = core::mem::zeroed();
__init[0].ip = (0 as u32);
__init[1].ip = (0 as u32);
__init };
            ext_properties = { let mut __init: ipa_ext_intf = core::mem::zeroed();
__init.excp_pipe_valid = ((0 as i32)) != 0;
__init };
            ret = (0 as i32);
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d index(%d) device[%s]:\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_register_to_ipa\0".as_ptr()) as *const u8), (1176 as i32), index, (((&raw mut ((*((((&raw mut (*(rmnet_ipa3_ctx)).mux_channel)) as *mut ipa3_rmnet_mux_val)).wrapping_offset((index) as isize))).vchannel_name)) as *mut i8));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d index(%d) device[%s]:\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_register_to_ipa\0".as_ptr()) as *const u8), (1176 as i32), index, (((&raw mut ((*((((&raw mut (*(rmnet_ipa3_ctx)).mux_channel)) as *mut ipa3_rmnet_mux_val)).wrapping_offset((index) as isize))).vchannel_name)) as *mut i8));
                    }
                }
            }
            if (!(((*((((&raw mut (*(rmnet_ipa3_ctx)).mux_channel)) as *mut ipa3_rmnet_mux_val)).wrapping_offset((index) as isize))).mux_hdr_set)) {
                ret = ipa3_add_qmap_hdr(((*((((&raw mut (*(rmnet_ipa3_ctx)).mux_channel)) as *mut ipa3_rmnet_mux_val)).wrapping_offset((index) as isize))).mux_id, (((&raw mut ((*((((&raw mut (*(rmnet_ipa3_ctx)).mux_channel)) as *mut ipa3_rmnet_mux_val)).wrapping_offset((index) as isize))).hdr_hdl)) as *mut u32));
                if (ret) != 0 {
                    {
                        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_wwan_register_to_ipa\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d ipa_add_mux_hdr failed (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_register_to_ipa\0".as_ptr()) as *const u8), (1182 as i32), index) };
}
 };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ipa_add_mux_hdr failed (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_register_to_ipa\0".as_ptr()) as *const u8), (1182 as i32), index);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ipa_add_mux_hdr failed (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_register_to_ipa\0".as_ptr()) as *const u8), (1182 as i32), index);
                            }
                        }
                    }
                    return ret;
                }
                ((*((((&raw mut (*(rmnet_ipa3_ctx)).mux_channel)) as *mut ipa3_rmnet_mux_val)).wrapping_offset((index) as isize))).mux_hdr_set = ((1 as i32)) != 0;
            }
            (tx_properties).prop = (((&raw mut (tx_ioc_properties))) as *mut ipa_ioc_tx_intf_prop);
            tx_ipv4_property = (((((tx_properties).prop).wrapping_offset(((0 as i32)) as isize))) as *mut ipa_ioc_tx_intf_prop);
            (*(tx_ipv4_property)).ip = (0 as u32);
            if (*(rmnet_ipa3_ctx)).ipa_config_is_apq {
                (*(tx_ipv4_property)).dst_pipe = (((97 as i32)) as u32);
            } else {
                (*(tx_ipv4_property)).dst_pipe = (((35 as i32)) as u32);
            }
            snprintf((((&raw mut (*(tx_ipv4_property)).hdr_name)) as *mut u8), (((32 as i32)) as u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"dmux_hdr_v4_\0".as_ptr()) as *mut u8), ((*((((&raw mut (*(rmnet_ipa3_ctx)).mux_channel)) as *mut ipa3_rmnet_mux_val)).wrapping_offset((index) as isize))).mux_id);
            tx_ipv6_property = (((((tx_properties).prop).wrapping_offset(((1 as i32)) as isize))) as *mut ipa_ioc_tx_intf_prop);
            (*(tx_ipv6_property)).ip = (((1 as i32)) as u32);
            if (*(rmnet_ipa3_ctx)).ipa_config_is_apq {
                (*(tx_ipv6_property)).dst_pipe = (((97 as i32)) as u32);
            } else {
                (*(tx_ipv6_property)).dst_pipe = (((35 as i32)) as u32);
            }
            snprintf((((&raw mut (*(tx_ipv6_property)).hdr_name)) as *mut u8), (((32 as i32)) as u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"dmux_hdr_v4_\0".as_ptr()) as *mut u8), ((*((((&raw mut (*(rmnet_ipa3_ctx)).mux_channel)) as *mut ipa3_rmnet_mux_val)).wrapping_offset((index) as isize))).mux_id);
            (tx_properties).num_props = (((2 as i32)) as u32);
            (rx_properties).prop = (((&raw mut (rx_ioc_properties))) as *mut ipa_ioc_rx_intf_prop);
            rx_ipv4_property = (((((rx_properties).prop).wrapping_offset(((0 as i32)) as isize))) as *mut ipa_ioc_rx_intf_prop);
            (*(rx_ipv4_property)).ip = (0 as u32);
            { let __lp = ((&raw mut ((*(rx_ipv4_property)).attrib).attrib_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16384 as u64)) as u32))); *__lp = __nv; __nv };
            ((*(rx_ipv4_property)).attrib).meta_data = ((((*((((&raw mut (*(rmnet_ipa3_ctx)).mux_channel)) as *mut ipa3_rmnet_mux_val)).wrapping_offset((index) as isize))).mux_id) << (((24 as i32)) as u32));
            ((*(rx_ipv4_property)).attrib).meta_data_mask = (4278190080 as u32);
            if (*(rmnet_ipa3_ctx)).ipa_config_is_apq {
                (*(rx_ipv4_property)).src_pipe = (((96 as i32)) as u32);
            } else {
                (*(rx_ipv4_property)).src_pipe = (((34 as i32)) as u32);
            }
            rx_ipv6_property = (((((rx_properties).prop).wrapping_offset(((1 as i32)) as isize))) as *mut ipa_ioc_rx_intf_prop);
            (*(rx_ipv6_property)).ip = (((1 as i32)) as u32);
            { let __lp = ((&raw mut ((*(rx_ipv6_property)).attrib).attrib_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16384 as u64)) as u32))); *__lp = __nv; __nv };
            ((*(rx_ipv6_property)).attrib).meta_data = ((((*((((&raw mut (*(rmnet_ipa3_ctx)).mux_channel)) as *mut ipa3_rmnet_mux_val)).wrapping_offset((index) as isize))).mux_id) << (((24 as i32)) as u32));
            ((*(rx_ipv6_property)).attrib).meta_data_mask = (4278190080 as u32);
            if (*(rmnet_ipa3_ctx)).ipa_config_is_apq {
                (*(rx_ipv6_property)).src_pipe = (((96 as i32)) as u32);
            } else {
                (*(rx_ipv6_property)).src_pipe = (((34 as i32)) as u32);
            }
            (rx_properties).num_props = (((2 as i32)) as u32);
            if (*(rmnet_ipa3_ctx)).ipa_config_is_apq {
                pyld_sz = (((216u64)) as u32);
                ext_ioc_properties = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((pyld_sz) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((pyld_sz) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_ioc_ext_intf_prop);
                if (!(!(ext_ioc_properties).is_null())) {
                    return ((12 as i32)).wrapping_neg();
                }
                (ext_properties).prop = ext_ioc_properties;
                (ext_properties).num_props = (((1 as i32)) as u32);
                ((*((ext_properties).prop).wrapping_offset(((0 as i32)) as isize))).mux_id = ((((*((((&raw mut (*(rmnet_ipa3_ctx)).mux_channel)) as *mut ipa3_rmnet_mux_val)).wrapping_offset((index) as isize))).mux_id) as u8);
                ((*((ext_properties).prop).wrapping_offset(((0 as i32)) as isize))).ip = (((2 as i32)) as u32);
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ip: %d mux:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_register_to_ipa\0".as_ptr()) as *const u8), (1246 as i32), ((*((ext_properties).prop).wrapping_offset(((0 as i32)) as isize))).ip, ((((*((ext_properties).prop).wrapping_offset(((0 as i32)) as isize))).mux_id) as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ip: %d mux:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_register_to_ipa\0".as_ptr()) as *const u8), (1246 as i32), ((*((ext_properties).prop).wrapping_offset(((0 as i32)) as isize))).ip, ((((*((ext_properties).prop).wrapping_offset(((0 as i32)) as isize))).mux_id) as i32));
                        }
                    }
                }
                ret = ipa3_register_intf_ext((((((&raw mut ((*((((&raw mut (*(rmnet_ipa3_ctx)).mux_channel)) as *mut ipa3_rmnet_mux_val)).wrapping_offset((index) as isize))).vchannel_name)) as *mut i8)) as *const u8), (((((&raw mut (tx_properties))) as *mut ipa_tx_intf)) as *const ipa_tx_intf), (((((&raw mut (rx_properties))) as *mut ipa_rx_intf)) as *const ipa_rx_intf), (((((&raw mut (ext_properties))) as *mut ipa_ext_intf)) as *const ipa_ext_intf));
                if (ret) != 0 {
                    {
                        { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_wwan_register_to_ipa\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d [%d]ipa3_register_intf failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_register_to_ipa\0".as_ptr()) as *const u8), (1255 as i32), index, ret) };
}
 };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d [%d]ipa3_register_intf failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_register_to_ipa\0".as_ptr()) as *const u8), (1255 as i32), index, ret);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d [%d]ipa3_register_intf failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_register_to_ipa\0".as_ptr()) as *const u8), (1255 as i32), index, ret);
                            }
                        }
                    }
                    break '__lbl_fail;
                }
                break '__lbl_end;
            }
            pyld_sz = (((((((*(rmnet_ipa3_ctx)).num_q6_rules) as u64)).wrapping_mul((216u64)))) as u32);
            ext_ioc_properties = (({ { let mut _res__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__3: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__2 = _kmalloc_noprof(((pyld_sz) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__2 = _kmalloc_noprof(((pyld_sz) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__2 } }) as *mut ipa_ioc_ext_intf_prop);
            if (!(!(ext_ioc_properties).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            (ext_properties).prop = ext_ioc_properties;
            (ext_properties).excp_pipe_valid = ((1 as i32)) != 0;
            (ext_properties).excp_pipe = (((35 as i32)) as u32);
            (ext_properties).num_props = (((*(rmnet_ipa3_ctx)).num_q6_rules) as u32);
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(rmnet_ipa3_ctx)).num_q6_rules))) { break '__kf_loop_1; }
                    memcpy((((((((ext_properties).prop).wrapping_offset((i) as isize))) as *mut ipa_ioc_ext_intf_prop)) as *mut core::ffi::c_void), (((((((((&raw mut (*(ipa3_qmi_ctx)).q6_ul_filter_rule)) as *mut ipa_ioc_ext_intf_prop)).wrapping_offset((i) as isize))) as *mut ipa_ioc_ext_intf_prop)) as *const core::ffi::c_void), (216u64));
                    ((*((ext_properties).prop).wrapping_offset((i) as isize))).mux_id = ((((*((((&raw mut (*(rmnet_ipa3_ctx)).mux_channel)) as *mut ipa3_rmnet_mux_val)).wrapping_offset((index) as isize))).mux_id) as u8);
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d index %d ip: %d rt-tbl:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_register_to_ipa\0".as_ptr()) as *const u8), (1279 as i32), i, ((*((ext_properties).prop).wrapping_offset((i) as isize))).ip, ((*((ext_properties).prop).wrapping_offset((i) as isize))).rt_tbl_idx);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d index %d ip: %d rt-tbl:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_register_to_ipa\0".as_ptr()) as *const u8), (1279 as i32), i, ((*((ext_properties).prop).wrapping_offset((i) as isize))).ip, ((*((ext_properties).prop).wrapping_offset((i) as isize))).rt_tbl_idx);
                            }
                        }
                    }
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d action: %d mux:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_register_to_ipa\0".as_ptr()) as *const u8), (1282 as i32), ((*((ext_properties).prop).wrapping_offset((i) as isize))).action, ((((*((ext_properties).prop).wrapping_offset((i) as isize))).mux_id) as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d action: %d mux:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_register_to_ipa\0".as_ptr()) as *const u8), (1282 as i32), ((*((ext_properties).prop).wrapping_offset((i) as isize))).action, ((((*((ext_properties).prop).wrapping_offset((i) as isize))).mux_id) as i32));
                            }
                        }
                    }
                }
            }
            ret = ipa3_register_intf_ext((((((&raw mut ((*((((&raw mut (*(rmnet_ipa3_ctx)).mux_channel)) as *mut ipa3_rmnet_mux_val)).wrapping_offset((index) as isize))).vchannel_name)) as *mut i8)) as *const u8), (((((&raw mut (tx_properties))) as *mut ipa_tx_intf)) as *const ipa_tx_intf), (((((&raw mut (rx_properties))) as *mut ipa_rx_intf)) as *const ipa_rx_intf), (((((&raw mut (ext_properties))) as *mut ipa_ext_intf)) as *const ipa_ext_intf));
            if (ret) != 0 {
                {
                    { static mut _rs__4: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__4))) as *mut ratelimit_state), ((b"ipa3_wwan_register_to_ipa\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d [%s]:ipa3_register_intf failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_register_to_ipa\0".as_ptr()) as *const u8), (1292 as i32), (((&raw mut ((*((((&raw mut (*(rmnet_ipa3_ctx)).mux_channel)) as *mut ipa3_rmnet_mux_val)).wrapping_offset((index) as isize))).vchannel_name)) as *mut i8), ret) };
}
 };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d [%s]:ipa3_register_intf failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_register_to_ipa\0".as_ptr()) as *const u8), (1292 as i32), (((&raw mut ((*((((&raw mut (*(rmnet_ipa3_ctx)).mux_channel)) as *mut ipa3_rmnet_mux_val)).wrapping_offset((index) as isize))).vchannel_name)) as *mut i8), ret);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d [%s]:ipa3_register_intf failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_register_to_ipa\0".as_ptr()) as *const u8), (1292 as i32), (((&raw mut ((*((((&raw mut (*(rmnet_ipa3_ctx)).mux_channel)) as *mut ipa3_rmnet_mux_val)).wrapping_offset((index) as isize))).vchannel_name)) as *mut i8), ret);
                        }
                    }
                }
                break '__lbl_fail;
            }
        } // label: end
        ((*((((&raw mut (*(rmnet_ipa3_ctx)).mux_channel)) as *mut ipa3_rmnet_mux_val)).wrapping_offset((index) as isize))).ul_flt_reg = ((1 as i32)) != 0;
    } // label: fail
    kfree(((ext_ioc_properties) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 1302
unsafe extern "C" fn ipa3_cleanup_deregister_intf() {
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut v_name: *mut i8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i8);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(rmnet_ipa3_ctx)).rmnet_index))) { break '__kf_loop_1; }
            v_name = (((&raw mut ((*((((&raw mut (*(rmnet_ipa3_ctx)).mux_channel)) as *mut ipa3_rmnet_mux_val)).wrapping_offset((i) as isize))).vchannel_name)) as *mut i8);
            if ((*((((&raw mut (*(rmnet_ipa3_ctx)).mux_channel)) as *mut ipa3_rmnet_mux_val)).wrapping_offset((i) as isize))).ul_flt_reg {
                ret = ipa_deregister_intf(((v_name) as *const u8));
                if ((ret) < ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x013ipa-wan %s:%d de-register device %s(%d) failed\n\0".as_ptr()) as *const u8), ((b"ipa3_cleanup_deregister_intf\0".as_ptr()) as *const u8), (1316 as i32), v_name, i) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d de-register device %s(%d) failed\n\0".as_ptr()) as *const u8), ((b"ipa3_cleanup_deregister_intf\0".as_ptr()) as *const u8), (1316 as i32), v_name, i);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d de-register device %s(%d) failed\n\0".as_ptr()) as *const u8), ((b"ipa3_cleanup_deregister_intf\0".as_ptr()) as *const u8), (1316 as i32), v_name, i);
                            }
                        }
                    }
                    return;
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d de-register device %s(%d) success\n\0".as_ptr()) as *const u8), ((b"ipa3_cleanup_deregister_intf\0".as_ptr()) as *const u8), (1321 as i32), v_name, i);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d de-register device %s(%d) success\n\0".as_ptr()) as *const u8), ((b"ipa3_cleanup_deregister_intf\0".as_ptr()) as *const u8), (1321 as i32), v_name, i);
                        }
                    }
                }
            }
            ((*((((&raw mut (*(rmnet_ipa3_ctx)).mux_channel)) as *mut ipa3_rmnet_mux_val)).wrapping_offset((i) as isize))).ul_flt_reg = ((0 as i32)) != 0;
        }
    }
}

// source line 1331
unsafe extern "C" fn __ipa_wwan_open(mut dev: *mut net_device) -> i32 {
    let mut wwan_ptr: *mut ipa3_wwan_private = ((netdev_priv(((dev) as *const net_device))) as *mut ipa3_wwan_private);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d [%s] __wwan_open()\n\0".as_ptr()) as *const u8), ((b"__ipa_wwan_open\0".as_ptr()) as *const u8), (1335 as i32), (((&raw mut (*(dev)).name)) as *mut u8));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d [%s] __wwan_open()\n\0".as_ptr()) as *const u8), ((b"__ipa_wwan_open\0".as_ptr()) as *const u8), (1335 as i32), (((&raw mut (*(dev)).name)) as *mut u8));
            }
        }
    }
    if (((*(wwan_ptr)).device_status) != ((((1 as i32)) as u32))) {
        reinit_completion((((&raw mut (*(wwan_ptr)).resource_granted_completion)) as *mut completion));
    }
    (*(wwan_ptr)).device_status = (((1 as i32)) as u32);
    if (ipa3_rmnet_res).ipa_napi_enable {
        napi_enable((((&raw mut (*(wwan_ptr)).napi)) as *mut napi_struct));
        (*(ipa3_ctx)).rmnet_napi_enable = ((1 as i32)) != 0;
    }
    return (0 as i32);
}

// source line 1357
unsafe extern "C" fn ipa3_wwan_open(mut dev: *mut net_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d [%s] wwan_open()\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_open\0".as_ptr()) as *const u8), (1361 as i32), (((&raw mut (*(dev)).name)) as *mut u8));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d [%s] wwan_open()\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_open\0".as_ptr()) as *const u8), (1361 as i32), (((&raw mut (*(dev)).name)) as *mut u8));
            }
        }
    }
    rc = __ipa_wwan_open(dev);
    if ((rc) == ((0 as i32))) {
        netif_start_queue(dev);
    }
    return rc;
}

// source line 1368
unsafe extern "C" fn __ipa_wwan_close(mut dev: *mut net_device) -> i32 {
    let mut wwan_ptr: *mut ipa3_wwan_private = ((netdev_priv(((dev) as *const net_device))) as *mut ipa3_wwan_private);
    let mut rc: i32 = (0 as i32);
    if (((*(wwan_ptr)).device_status) == ((((1 as i32)) as u32))) {
        (*(wwan_ptr)).device_status = (0 as u32);
        reinit_completion((((&raw mut (*(wwan_ptr)).resource_granted_completion)) as *mut completion));
        rc = ipa_deregister_intf((((((&raw mut (*(dev)).name)) as *mut u8)) as *const u8));
        if (rc) != 0 {
            {
                { {
}
_printk(((b"\x013ipa-wan %s:%d [%s]: ipa_deregister_intf failed %d\n\0".as_ptr()) as *const u8), ((b"__ipa_wwan_close\0".as_ptr()) as *const u8), (1382 as i32), (((&raw mut (*(dev)).name)) as *mut u8), rc) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d [%s]: ipa_deregister_intf failed %d\n\0".as_ptr()) as *const u8), ((b"__ipa_wwan_close\0".as_ptr()) as *const u8), (1382 as i32), (((&raw mut (*(dev)).name)) as *mut u8), rc);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d [%s]: ipa_deregister_intf failed %d\n\0".as_ptr()) as *const u8), ((b"__ipa_wwan_close\0".as_ptr()) as *const u8), (1382 as i32), (((&raw mut (*(dev)).name)) as *mut u8), rc);
                    }
                }
            }
            return rc;
        }
        return rc;
    } else {
        return ((9 as i32)).wrapping_neg();
    }
    0 as i32
}

// source line 1402
unsafe extern "C" fn ipa3_wwan_stop(mut dev: *mut net_device) -> i32 {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d [%s]\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_stop\0".as_ptr()) as *const u8), (1404 as i32), (((&raw mut (*(dev)).name)) as *mut u8));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d [%s]\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_stop\0".as_ptr()) as *const u8), (1404 as i32), (((&raw mut (*(dev)).name)) as *mut u8));
            }
        }
    }
    __ipa_wwan_close(dev);
    netif_stop_queue(dev);
    return (0 as i32);
}

// source line 1410
unsafe extern "C" fn ipa3_wwan_change_mtu(mut dev: *mut net_device, mut new_mtu: i32) -> i32 {
    if (((((0 as i32)) > (new_mtu))) || ((((9216 as i32)) < (new_mtu)))) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d [%s] MTU change: old=%d new=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_change_mtu\0".as_ptr()) as *const u8), (1415 as i32), (((&raw mut (*(dev)).name)) as *mut u8), (*(dev)).mtu, new_mtu);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d [%s] MTU change: old=%d new=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_change_mtu\0".as_ptr()) as *const u8), (1415 as i32), (((&raw mut (*(dev)).name)) as *mut u8), (*(dev)).mtu, new_mtu);
            }
        }
    }
    (*(dev)).mtu = ((new_mtu) as u32);
    return (0 as i32);
}

// source line 1432
unsafe extern "C" fn ipa3_wwan_xmit(mut skb: *mut sk_buff, mut dev: *mut net_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut qmap_check: bool = false;
    let mut wwan_ptr: *mut ipa3_wwan_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_wwan_private);
    let mut flags: u64 = 0 as u64;
    '__lbl_out: {
        '__lbl_send: {
            ret = (0 as i32);
            wwan_ptr = ((netdev_priv(((dev) as *const net_device))) as *mut ipa3_wwan_private);
            if (*(rmnet_ipa3_ctx)).ipa_config_is_apq {
                {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_wwan_xmit\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d IPA embedded data on APQ platform\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_xmit\0".as_ptr()) as *const u8), (1440 as i32)) };
}
 };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPA embedded data on APQ platform\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_xmit\0".as_ptr()) as *const u8), (1440 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPA embedded data on APQ platform\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_xmit\0".as_ptr()) as *const u8), (1440 as i32));
                        }
                    }
                }
                dev_kfree_skb_any(skb);
                { let __lp = ((&raw mut ((*(dev)).stats).tx_dropped)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                return (0 as i32);
            }
            if (((((*(skb)).protocol) as i32)) != ((((((((((63744 as i32)) as u16)) as i32)) as u16)) as i32))) {
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d SW filtering out none QMAP packet received from %s\0".as_ptr()) as *const u8), ((b"ipa3_wwan_xmit\0".as_ptr()) as *const u8), (1449 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8));
                        }
                    }
                }
                dev_kfree_skb_any(skb);
                { let __lp = ((&raw mut ((*(dev)).stats).tx_dropped)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                return (0 as i32);
            }
            qmap_check = ((if ((((((*((((((*(skb)).data) as *mut core::ffi::c_void)) as *mut rmnet_map_header))).flags) as u64)) & ((128 as u64)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(wwan_ptr)).lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            if (atomic_read((((((&raw mut (*(rmnet_ipa3_ctx)).ap_suspend)) as *mut atomic_t)) as *const atomic_t))) != 0 {
                netif_stop_queue(dev);
                spin_unlock_irqrestore((((&raw mut (*(wwan_ptr)).lock)) as *mut spinlock), flags);
                return (16 as i32);
            }
            if netif_queue_stopped(((dev) as *const net_device)) {
                if (((((qmap_check) as i32)) != 0) && (((((atomic_read((((((&raw mut (*(wwan_ptr)).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t))) as u32)) < ((*(rmnet_ipa3_ctx)).outstanding_high_ctl)))) {
                    {
                        { {
}
_printk(((b"\x013ipa-wan %s:%d [%s]Queue stop, send ctrl pkts\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_xmit\0".as_ptr()) as *const u8), (1476 as i32), (((&raw mut (*(dev)).name)) as *mut u8)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d [%s]Queue stop, send ctrl pkts\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_xmit\0".as_ptr()) as *const u8), (1476 as i32), (((&raw mut (*(dev)).name)) as *mut u8));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d [%s]Queue stop, send ctrl pkts\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_xmit\0".as_ptr()) as *const u8), (1476 as i32), (((&raw mut (*(dev)).name)) as *mut u8));
                            }
                        }
                    }
                    break '__lbl_send;
                } else {
                    {
                        { {
}
_printk(((b"\x013ipa-wan %s:%d [%s]fatal: %s stopped\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_xmit\0".as_ptr()) as *const u8), (1480 as i32), (((&raw mut (*(dev)).name)) as *mut u8), ((b"ipa3_wwan_xmit\0".as_ptr()) as *const u8)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d [%s]fatal: %s stopped\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_xmit\0".as_ptr()) as *const u8), (1480 as i32), (((&raw mut (*(dev)).name)) as *mut u8), ((b"ipa3_wwan_xmit\0".as_ptr()) as *const u8));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d [%s]fatal: %s stopped\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_xmit\0".as_ptr()) as *const u8), (1480 as i32), (((&raw mut (*(dev)).name)) as *mut u8), ((b"ipa3_wwan_xmit\0".as_ptr()) as *const u8));
                            }
                        }
                    }
                    spin_unlock_irqrestore((((&raw mut (*(wwan_ptr)).lock)) as *mut spinlock), flags);
                    return (16 as i32);
                }
            }
            if ((((atomic_read((((((&raw mut (*(wwan_ptr)).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t))) as u32)) >= ((*(rmnet_ipa3_ctx)).outstanding_high)) {
                if (!(qmap_check)) {
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d pending(%d)/(%d)- stop(%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_xmit\0".as_ptr()) as *const u8), (1492 as i32), atomic_read((((((&raw mut (*(wwan_ptr)).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t)), (*(rmnet_ipa3_ctx)).outstanding_high, ((netif_queue_stopped(((dev) as *const net_device))) as i32));
                            }
                        }
                    }
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d qmap_chk(%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_xmit\0".as_ptr()) as *const u8), (1493 as i32), ((qmap_check) as i32));
                            }
                        }
                    }
                    netif_stop_queue(dev);
                    spin_unlock_irqrestore((((&raw mut (*(wwan_ptr)).lock)) as *mut spinlock), flags);
                    return (16 as i32);
                }
            }
        } // label: send
        if (atomic_read((((((&raw mut (*(ipa3_ctx)).is_suspend_mode_enabled)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            { {
}
_printk(((b"\x013ipa-wan %s:%d User %s sent data in suspend mode.\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_xmit\0".as_ptr()) as *const u8), (1502 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d User %s sent data in suspend mode.\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_xmit\0".as_ptr()) as *const u8), (1502 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d User %s sent data in suspend mode.\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_xmit\0".as_ptr()) as *const u8), (1502 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8));
                }
            }
        }
        ipa_pm_activate((*(rmnet_ipa3_ctx)).q6_pm_hdl);
        ret = ipa_pm_activate((*(rmnet_ipa3_ctx)).pm_hdl);
        if ((ret) == (((115 as i32)).wrapping_neg())) {
            netif_stop_queue(dev);
            spin_unlock_irqrestore((((&raw mut (*(wwan_ptr)).lock)) as *mut spinlock), flags);
            return (16 as i32);
        }
        if (ret) != 0 {
            {
                { {
}
_printk(((b"\x013ipa-wan %s:%d [%s] fatal: ipa pm activate failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_xmit\0".as_ptr()) as *const u8), (1516 as i32), (((&raw mut (*(dev)).name)) as *mut u8), ret) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d [%s] fatal: ipa pm activate failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_xmit\0".as_ptr()) as *const u8), (1516 as i32), (((&raw mut (*(dev)).name)) as *mut u8), ret);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d [%s] fatal: ipa pm activate failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_xmit\0".as_ptr()) as *const u8), (1516 as i32), (((&raw mut (*(dev)).name)) as *mut u8), ret);
                    }
                }
            }
            dev_kfree_skb_any(skb);
            { let __lp = ((&raw mut ((*(dev)).stats).tx_dropped)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            spin_unlock_irqrestore((((&raw mut (*(wwan_ptr)).lock)) as *mut spinlock), flags);
            return (0 as i32);
        }
        atomic_inc((((&raw mut (*(wwan_ptr)).outstanding_pkts)) as *mut atomic_t));
        spin_unlock_irqrestore((((&raw mut (*(wwan_ptr)).lock)) as *mut spinlock), flags);
        ret = ipa_tx_dp((((34 as i32)) as u32), skb, (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_tx_meta));
        if (ret) != 0 {
            atomic_dec((((&raw mut (*(wwan_ptr)).outstanding_pkts)) as *mut atomic_t));
            if ((ret) == (((32 as i32)).wrapping_neg())) {
                {
                    { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_wwan_xmit\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d [%s] fatal: pipe is not valid\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_xmit\0".as_ptr()) as *const u8), (1541 as i32), (((&raw mut (*(dev)).name)) as *mut u8)) };
}
 };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d [%s] fatal: pipe is not valid\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_xmit\0".as_ptr()) as *const u8), (1541 as i32), (((&raw mut (*(dev)).name)) as *mut u8));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d [%s] fatal: pipe is not valid\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_xmit\0".as_ptr()) as *const u8), (1541 as i32), (((&raw mut (*(dev)).name)) as *mut u8));
                        }
                    }
                }
                dev_kfree_skb_any(skb);
                { let __lp = ((&raw mut ((*(dev)).stats).tx_dropped)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                return (0 as i32);
            }
            ret = (16 as i32);
            break '__lbl_out;
        }
        { let __lp = ((&raw mut ((*(dev)).stats).tx_packets)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { let __lp = ((&raw mut ((*(dev)).stats).tx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(skb)).len) as u64)); *__lp = __nv; __nv };
        ret = (0 as i32);
    } // label: out
    if ((atomic_read((((((&raw mut (*(wwan_ptr)).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
        ipa_pm_deferred_deactivate((*(rmnet_ipa3_ctx)).pm_hdl);
        ipa_pm_deferred_deactivate((*(rmnet_ipa3_ctx)).q6_pm_hdl);
    }
    return ret;
    0 as i32
}

// source line 1563
unsafe extern "C" fn ipa3_wwan_tx_timeout(mut dev: *mut net_device, mut txqueue: u32) {
    let mut wwan_ptr: *mut ipa3_wwan_private = ((netdev_priv(((dev) as *const net_device))) as *mut ipa3_wwan_private);
    if ((atomic_read((((((&raw mut (*(wwan_ptr)).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t))) != ((0 as i32))) {
        { {
}
_printk(((b"\x013ipa-wan %s:%d [%s] data stall in UL, %d outstanding\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_tx_timeout\0".as_ptr()) as *const u8), (1573 as i32), (((&raw mut (*(dev)).name)) as *mut u8), atomic_read((((((&raw mut (*(wwan_ptr)).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t))) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d [%s] data stall in UL, %d outstanding\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_tx_timeout\0".as_ptr()) as *const u8), (1573 as i32), (((&raw mut (*(dev)).name)) as *mut u8), atomic_read((((((&raw mut (*(wwan_ptr)).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t)));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d [%s] data stall in UL, %d outstanding\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_tx_timeout\0".as_ptr()) as *const u8), (1573 as i32), (((&raw mut (*(dev)).name)) as *mut u8), atomic_read((((((&raw mut (*(wwan_ptr)).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t)));
            }
        }
    }
}

// source line 1585
unsafe extern "C" fn apps_ipa_tx_complete_notify(mut r#priv: *mut core::ffi::c_void, mut evt: u32, mut data: u64) {
    let mut skb: *mut sk_buff = ((data) as *mut sk_buff);
    let mut dev: *mut net_device = ((r#priv) as *mut net_device);
    let mut wwan_ptr: *mut ipa3_wwan_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_wwan_private);
    if ((dev) != ((if ((!(rmnet_ipa3_ctx).is_null()) && (!((*(rmnet_ipa3_ctx)).wwan_priv).is_null())) { (*((*(rmnet_ipa3_ctx)).wwan_priv)).net } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device) }))) {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Received pre-SSR packet completion\n\0".as_ptr()) as *const u8), ((b"apps_ipa_tx_complete_notify\0".as_ptr()) as *const u8), (1594 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Received pre-SSR packet completion\n\0".as_ptr()) as *const u8), ((b"apps_ipa_tx_complete_notify\0".as_ptr()) as *const u8), (1594 as i32));
                }
            }
        }
        dev_kfree_skb_any(skb);
        return;
    }
    if ((evt) != ((((1 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d unsupported evt on Tx callback, Drop the packet\n\0".as_ptr()) as *const u8), ((b"apps_ipa_tx_complete_notify\0".as_ptr()) as *const u8), (1600 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d unsupported evt on Tx callback, Drop the packet\n\0".as_ptr()) as *const u8), ((b"apps_ipa_tx_complete_notify\0".as_ptr()) as *const u8), (1600 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d unsupported evt on Tx callback, Drop the packet\n\0".as_ptr()) as *const u8), ((b"apps_ipa_tx_complete_notify\0".as_ptr()) as *const u8), (1600 as i32));
                }
            }
        }
        dev_kfree_skb_any(skb);
        { let __lp = ((&raw mut ((*(dev)).stats).tx_dropped)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    wwan_ptr = ((netdev_priv(((dev) as *const net_device))) as *mut ipa3_wwan_private);
    atomic_dec((((&raw mut (*(wwan_ptr)).outstanding_pkts)) as *mut atomic_t));
    __netif_tx_lock_bh(netdev_get_tx_queue(((dev) as *const net_device), (0 as u32)));
    if (((((!((atomic_read((((((&raw mut (*(rmnet_ipa3_ctx)).is_ssr)) as *mut atomic_t)) as *const atomic_t))) != 0))) && ((((netif_queue_stopped((((*(wwan_ptr)).net) as *const net_device))) as i32)) != 0))) && (((((atomic_read((((((&raw mut (*(wwan_ptr)).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t))) as u32)) < ((*(rmnet_ipa3_ctx)).outstanding_low)))) {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Outstanding low (%d) - waking up queue\n\0".as_ptr()) as *const u8), ((b"apps_ipa_tx_complete_notify\0".as_ptr()) as *const u8), (1614 as i32), (*(rmnet_ipa3_ctx)).outstanding_low);
                }
            }
        }
        netif_wake_queue((*(wwan_ptr)).net);
    }
    if ((atomic_read((((((&raw mut (*(wwan_ptr)).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
        ipa_pm_deferred_deactivate((*(rmnet_ipa3_ctx)).pm_hdl);
        ipa_pm_deferred_deactivate((*(rmnet_ipa3_ctx)).q6_pm_hdl);
    }
    __netif_tx_unlock_bh(netdev_get_tx_queue(((dev) as *const net_device), (0 as u32)));
    dev_kfree_skb_any(skb);
}

// source line 1636
unsafe extern "C" fn apps_ipa_packet_receive_notify(mut r#priv: *mut core::ffi::c_void, mut evt: u32, mut data: u64) {
    let mut dev: *mut net_device = ((r#priv) as *mut net_device);
    if ((evt) == ((0 as u32))) {
        let mut skb: *mut sk_buff = ((data) as *mut sk_buff);
        let mut result: i32 = (0 as i32);
        let mut packet_len: u32 = (*(skb)).len;
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Rx packet was received\0".as_ptr()) as *const u8), ((b"apps_ipa_packet_receive_notify\0".as_ptr()) as *const u8), (1647 as i32));
                }
            }
        }
        (*(skb)).dev = (if ((!(rmnet_ipa3_ctx).is_null()) && (!((*(rmnet_ipa3_ctx)).wwan_priv).is_null())) { (*((*(rmnet_ipa3_ctx)).wwan_priv)).net } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device) });
        (*(skb)).protocol = (((((((63744 as i32)) as u16)) as i32)) as u16);
        skb_set_mac_header(skb, (0 as i32));
        skb_record_rx_queue(skb, (0 as u16));
        if (ipa3_rmnet_res).ipa_napi_enable {
            trace_rmnet_ipa_netif_rcv_skb3(((skb) as *const sk_buff), ((*(dev)).stats).rx_packets);
            result = netif_receive_skb(skb);
        } else {
            if (({ let __a: u64 = ((*(dev)).stats).rx_packets; let __b: u64 = (((16 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as u64))) {
                trace_rmnet_ipa_netifrx3(((*(dev)).stats).rx_packets);
                result = netif_rx(skb);
            }
        }
        if (result) != 0 {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"apps_ipa_packet_receive_notify\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d fail on netif_receive_skb\n\0".as_ptr()) as *const u8), ((b"apps_ipa_packet_receive_notify\0".as_ptr()) as *const u8), (1672 as i32)) };
}
 };
            { let __lp = ((&raw mut ((*(dev)).stats).rx_dropped)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        { let __lp = ((&raw mut ((*(dev)).stats).rx_packets)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { let __lp = ((&raw mut ((*(dev)).stats).rx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((packet_len) as u64)); *__lp = __nv; __nv };
    } else {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Invalid evt %d received in wan_ipa_receive\n\0".as_ptr()) as *const u8), ((b"apps_ipa_packet_receive_notify\0".as_ptr()) as *const u8), (1678 as i32), evt) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Invalid evt %d received in wan_ipa_receive\n\0".as_ptr()) as *const u8), ((b"apps_ipa_packet_receive_notify\0".as_ptr()) as *const u8), (1678 as i32), evt);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Invalid evt %d received in wan_ipa_receive\n\0".as_ptr()) as *const u8), ((b"apps_ipa_packet_receive_notify\0".as_ptr()) as *const u8), (1678 as i32), evt);
                }
            }
        }
    }
}

// source line 1683
unsafe extern "C" fn ipa_send_wan_pipe_ind_to_modem(mut ingress_eps_mask: i32) -> i32 {
    let mut req: ipa_endp_desc_indication_msg_v01 = core::mem::zeroed::<ipa_endp_desc_indication_msg_v01>();
    let mut ep_info: *mut ipa_ep_id_type_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ep_id_type_v01);
    if ((ingress_eps_mask) == ((0 as i32))) {
        return (0 as i32);
    }
    memset((((((&raw mut (req))) as *mut ipa_endp_desc_indication_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (512u64));
    if (((ingress_eps_mask) & ((2 as i32)))) != 0 {
        { let __lp = ((&raw mut (req).ep_info_len)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        (req).ep_info_valid = (((1 as i32)) as u8);
        (req).num_eps_valid = (((1 as i32)) as u8);
        { let __lp = ((&raw mut (req).num_eps)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        ep_info = (((((((&raw mut (req).ep_info)) as *mut ipa_ep_id_type_v01)).wrapping_offset(((((req).ep_info_len).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut ipa_ep_id_type_v01);
        (*(ep_info)).ep_id = (*(rmnet_ipa3_ctx)).ipa3_to_apps_hdl;
        (*(ep_info)).ic_type = (4 as i32);
        (*(ep_info)).ep_type = (3 as i32);
        (*(ep_info)).ep_status = (2 as i32);
    }
    if (((ingress_eps_mask) & ((4 as i32)))) != 0 {
        { let __lp = ((&raw mut (req).ep_info_len)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        (req).ep_info_valid = (((1 as i32)) as u8);
        (req).num_eps_valid = (((1 as i32)) as u8);
        { let __lp = ((&raw mut (req).num_eps)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        ep_info = (((((((&raw mut (req).ep_info)) as *mut ipa_ep_id_type_v01)).wrapping_offset(((((req).ep_info_len).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut ipa_ep_id_type_v01);
        (*(ep_info)).ep_id = ((ipa_get_ep_mapping((((105 as i32)) as u32))) as u32);
        (*(ep_info)).ic_type = (4 as i32);
        (*(ep_info)).ep_type = (11 as i32);
        (*(ep_info)).ep_status = (2 as i32);
        { let __lp = ((&raw mut (req).ep_info_len)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { let __lp = ((&raw mut (req).num_eps)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        ep_info = (((((((&raw mut (req).ep_info)) as *mut ipa_ep_id_type_v01)).wrapping_offset(((((req).ep_info_len).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut ipa_ep_id_type_v01);
        (*(ep_info)).ep_id = ((ipa_get_ep_mapping((((104 as i32)) as u32))) as u32);
        (*(ep_info)).ic_type = (4 as i32);
        (*(ep_info)).ep_type = (10 as i32);
        (*(ep_info)).ep_status = (2 as i32);
    }
    if (((req).num_eps) > ((0 as u32))) {
        return ipa3_qmi_send_endp_desc_indication((((&raw mut (req))) as *mut ipa_endp_desc_indication_msg_v01));
    } else {
        return (0 as i32);
    }
    0 as i32
}

// source line 1731
unsafe extern "C" fn handle3_ingress_format(mut dev: *mut net_device, mut r#in: *mut rmnet_ioctl_extended_s) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut ipa_wan_ep_cfg: *mut ipa_sys_connect_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_sys_connect_params);
    let mut ep_idx: i32 = 0 as i32;
    let mut ingress_eps_mask: i32 = 0 as i32;
    let mut rmnet_config: bool = false;
    '__lbl_end: {
        '__lbl_low_lat_fail: {
            ret = (0 as i32);
            ingress_eps_mask = (0 as i32);
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Get RMNET_IOCTL_SET_INGRESS_DATA_FORMAT\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format\0".as_ptr()) as *const u8), (1740 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Get RMNET_IOCTL_SET_INGRESS_DATA_FORMAT\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format\0".as_ptr()) as *const u8), (1740 as i32));
                    }
                }
            }
            ep_idx = ipa_get_ep_mapping((((35 as i32)) as u32));
            if ((ep_idx) == (((1 as i32)).wrapping_neg())) {
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Embedded datapath not supported\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format\0".as_ptr()) as *const u8), (1744 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Embedded datapath not supported\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format\0".as_ptr()) as *const u8), (1744 as i32));
                        }
                    }
                }
                return ((14 as i32)).wrapping_neg();
            }
            ipa_wan_ep_cfg = (((&raw mut (*(rmnet_ipa3_ctx)).ipa_to_apps_ep_cfg)) as *mut ipa_sys_connect_params);
            if (((((*(r#in)).u).data) & ((((16 as i32)) as u32)))) != 0 {
                if ((ipa3_ctx_get_type((0 as u32))) >= ((17 as i32))) {
                    (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).cfg).cs_offload_en = (((1 as i32)) as u32);
                } else {
                    (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).cfg).cs_offload_en = (((2 as i32)) as u32);
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d DL chksum set\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format\0".as_ptr()) as *const u8), (1756 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d DL chksum set\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format\0".as_ptr()) as *const u8), (1756 as i32));
                        }
                    }
                }
            }
            if (((((*(r#in)).u).data) & ((((32 as i32)) as u32)))) != 0 {
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d get AGG size %d count %d\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format\0".as_ptr()) as *const u8), (1762 as i32), (((*(r#in)).u).ingress_format).agg_size, (((*(r#in)).u).ingress_format).agg_count);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d get AGG size %d count %d\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format\0".as_ptr()) as *const u8), (1762 as i32), (((*(r#in)).u).ingress_format).agg_size, (((*(r#in)).u).ingress_format).agg_count);
                        }
                    }
                }
                ret = ipa3_disable_apps_wan_cons_deaggr((((*(r#in)).u).ingress_format).agg_size, (((*(r#in)).u).ingress_format).agg_count);
                if (!((ret) != 0)) {
                    (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).aggr).aggr_byte_limit = (((*(r#in)).u).ingress_format).agg_size;
                    (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).aggr).aggr_pkt_limit = (((*(r#in)).u).ingress_format).agg_count;
                }
            }
            if ((((ipa3_ctx_get_type((0 as u32))) >= ((17 as i32)))) && ((((((*(r#in)).u).data) & ((((16 as i32)) as u32)))) != 0)) {
                (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr).hdr_len = (((8 as i32)) as u32);
                (*(rmnet_ipa3_ctx)).dl_csum_offload_enabled = ((1 as i32)) != 0;
            } else {
                (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr).hdr_len = (((4 as i32)) as u32);
                (*(rmnet_ipa3_ctx)).dl_csum_offload_enabled = ((0 as i32)) != 0;
            }
            (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr).hdr_ofst_metadata_valid = (((1 as i32)) as u32);
            (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr).hdr_ofst_metadata = (((1 as i32)) as u32);
            (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr).hdr_ofst_pkt_size_valid = (((1 as i32)) as u32);
            (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr).hdr_ofst_pkt_size = (((2 as i32)) as u32);
            (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_total_len_or_pad_valid = ((1 as i32)) != 0;
            (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_total_len_or_pad = (0 as u32);
            (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_payload_len_inc_padding = ((1 as i32)) != 0;
            (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_total_len_or_pad_offset = (0 as u32);
            (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_little_endian = ((0 as i32)) != 0;
            (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).metadata_mask).metadata_mask = (4278190080 as u32);
            (*(ipa_wan_ep_cfg)).client = (((35 as i32)) as u32);
            { let __old = ingress_eps_mask; let __nv = (__old | ((1 as i32))); ingress_eps_mask = __nv; __nv };
            if ((((*(dev)).features) & ((36028797018963968 as u64)))) != 0 {
                (*(ipa_wan_ep_cfg)).client = (((95 as i32)) as u32);
                { let __old = ingress_eps_mask; let __nv = (__old | ((2 as i32))); ingress_eps_mask = __nv; __nv };
            }
            (*(ipa_wan_ep_cfg)).ext_ioctl_v2 = ((0 as i32)) != 0;
            (*(ipa_wan_ep_cfg)).notify = Some(apps_ipa_packet_receive_notify);
            (*(ipa_wan_ep_cfg)).r#priv = ((dev) as *mut core::ffi::c_void);
            if (ipa3_rmnet_res).ipa_napi_enable {
                (*(ipa_wan_ep_cfg)).napi_obj = (((&raw mut (*((*(rmnet_ipa3_ctx)).wwan_priv)).napi)) as *mut napi_struct);
            }
            (*(ipa_wan_ep_cfg)).desc_fifo_sz = (((ipa3_rmnet_res).wan_rx_desc_size).wrapping_mul((((8 as i32)) as u32)));
            mutex_lock((((&raw mut (*(rmnet_ipa3_ctx)).pipe_handle_guard)) as *mut mutex));
            if (atomic_read((((((&raw mut (*(rmnet_ipa3_ctx)).is_ssr)) as *mut atomic_t)) as *const atomic_t))) != 0 {
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d In SSR sequence/recovery\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format\0".as_ptr()) as *const u8), (1818 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d In SSR sequence/recovery\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format\0".as_ptr()) as *const u8), (1818 as i32));
                        }
                    }
                }
                mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).pipe_handle_guard)) as *mut mutex));
                return ((14 as i32)).wrapping_neg();
            }
            ret = ipa_setup_sys_pipe((((&raw mut (*(rmnet_ipa3_ctx)).ipa_to_apps_ep_cfg)) as *mut ipa_sys_connect_params), (((&raw mut (*(rmnet_ipa3_ctx)).ipa3_to_apps_hdl)) as *mut u32));
            if (ret) != 0 {
                mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).pipe_handle_guard)) as *mut mutex));
                break '__lbl_end;
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ingress WAN pipe setup successfully\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format\0".as_ptr()) as *const u8), (1829 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ingress WAN pipe setup successfully\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format\0".as_ptr()) as *const u8), (1829 as i32));
                    }
                }
            }
            if (*(ipa3_ctx)).rmnet_ctl_enable {
                rmnet_config = ((0 as i32)) != 0;
                ret = ipa3_setup_apps_low_lat_cons_pipe(rmnet_config, (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_ingress_param));
                if (ret) != 0 {
                    break '__lbl_low_lat_fail;
                }
                { let __old = ingress_eps_mask; let __nv = (__old | ((4 as i32))); ingress_eps_mask = __nv; __nv };
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ingress low latency pipe setup successfully\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format\0".as_ptr()) as *const u8), (1837 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ingress low latency pipe setup successfully\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format\0".as_ptr()) as *const u8), (1837 as i32));
                        }
                    }
                }
            }
        } // label: low_lat_fail
        mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).pipe_handle_guard)) as *mut mutex));
        ret = ipa3_setup_a7_qmap_hdr();
        if (ret) != 0 {
            break '__lbl_end;
        }
        ret = ipa3_setup_dflt_wan_rt_tables();
        if (ret) != 0 {
            ipa3_del_a7_qmap_hdr();
        }
        ipa_send_wan_pipe_ind_to_modem(ingress_eps_mask);
    } // label: end
    if (ret) != 0 {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"handle3_ingress_format\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d failed to configure ingress\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format\0".as_ptr()) as *const u8), (1854 as i32)) };
}
 };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d failed to configure ingress\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format\0".as_ptr()) as *const u8), (1854 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d failed to configure ingress\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format\0".as_ptr()) as *const u8), (1854 as i32));
            }
        }
    }
    return ret;
    0 as i32
}

// source line 1868
unsafe extern "C" fn handle3_egress_format(mut dev: *mut net_device, mut e: *mut rmnet_ioctl_extended_s) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ipa_wan_ep_cfg: *mut ipa_sys_connect_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_sys_connect_params);
    let mut ep_idx: i32 = 0 as i32;
    let mut rmnet_config: bool = false;
    '__lbl_low_lat_fail: {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d get RMNET_IOCTL_SET_EGRESS_DATA_FORMAT %x\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format\0".as_ptr()) as *const u8), (1876 as i32), ((*(e)).u).data);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d get RMNET_IOCTL_SET_EGRESS_DATA_FORMAT %x\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format\0".as_ptr()) as *const u8), (1876 as i32), ((*(e)).u).data);
                }
            }
        }
        if (*(rmnet_ipa3_ctx)).ipa_config_is_apq {
            (*(rmnet_ipa3_ctx)).dl_csum_offload_enabled = ((0 as i32)) != 0;
            rc = ipa3_qmi_set_aggr_info((1 as i32));
            (*(rmnet_ipa3_ctx)).ipa_mhi_aggr_formet_set = ((1 as i32)) != 0;
            return rc;
        }
        ep_idx = ipa_get_ep_mapping((((34 as i32)) as u32));
        if ((ep_idx) == (((1 as i32)).wrapping_neg())) {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Embedded datapath not supported\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format\0".as_ptr()) as *const u8), (1892 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Embedded datapath not supported\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format\0".as_ptr()) as *const u8), (1892 as i32));
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        ipa_wan_ep_cfg = (((&raw mut (*(rmnet_ipa3_ctx)).apps_to_ipa_ep_cfg)) as *mut ipa_sys_connect_params);
        if (((((*(e)).u).data) & ((((16 as i32)) as u32)))) != 0 {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d UL chksum set\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format\0".as_ptr()) as *const u8), (1898 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d UL chksum set\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format\0".as_ptr()) as *const u8), (1898 as i32));
                    }
                }
            }
            (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr).hdr_len = (((8 as i32)) as u32);
            (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).cfg).cs_offload_en = (((1 as i32)) as u32);
            (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).cfg).cs_metadata_hdr_offset = (((1 as i32)) as u8);
        } else {
            (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr).hdr_len = (((4 as i32)) as u32);
        }
        if (((((*(e)).u).data) & ((((4 as i32)) as u32)))) != 0 {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d WAN UL Aggregation enabled\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format\0".as_ptr()) as *const u8), (1908 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d WAN UL Aggregation enabled\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format\0".as_ptr()) as *const u8), (1908 as i32));
                    }
                }
            }
            (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).aggr).aggr_en = (((2 as i32)) as u32);
            (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).aggr).aggr = (((6 as i32)) as u32);
            (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).deaggr).packet_offset_valid = ((0 as i32)) != 0;
            (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr).hdr_ofst_pkt_size = (((2 as i32)) as u32);
            (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_total_len_or_pad_valid = ((1 as i32)) != 0;
            (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_total_len_or_pad = (0 as u32);
            (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_pad_to_alignment = (((2 as i32)) as u32);
            (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_payload_len_inc_padding = ((1 as i32)) != 0;
            (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_total_len_or_pad_offset = (0 as u32);
            (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_little_endian = ((0 as i32)) != 0;
        } else {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d WAN UL Aggregation disabled\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format\0".as_ptr()) as *const u8), (1929 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d WAN UL Aggregation disabled\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format\0".as_ptr()) as *const u8), (1929 as i32));
                    }
                }
            }
            (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).aggr).aggr_en = (0 as u32);
        }
        (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr).hdr_ofst_metadata_valid = (((1 as i32)) as u32);
        (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr).hdr_ofst_metadata = (0 as u32);
        (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).mode).dst = (((34 as i32)) as u32);
        (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).mode).mode = (0 as u32);
        (*(ipa_wan_ep_cfg)).client = (((34 as i32)) as u32);
        (*(ipa_wan_ep_cfg)).notify = Some(apps_ipa_tx_complete_notify);
        (*(ipa_wan_ep_cfg)).desc_fifo_sz = (((4096 as i32)) as u32);
        (*(ipa_wan_ep_cfg)).r#priv = ((dev) as *mut core::ffi::c_void);
        (*(ipa_wan_ep_cfg)).ext_ioctl_v2 = ((0 as i32)) != 0;
        mutex_lock((((&raw mut (*(rmnet_ipa3_ctx)).pipe_handle_guard)) as *mut mutex));
        if (atomic_read((((((&raw mut (*(rmnet_ipa3_ctx)).is_ssr)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d In SSR sequence/recovery\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format\0".as_ptr()) as *const u8), (1948 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d In SSR sequence/recovery\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format\0".as_ptr()) as *const u8), (1948 as i32));
                    }
                }
            }
            mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).pipe_handle_guard)) as *mut mutex));
            return ((14 as i32)).wrapping_neg();
        }
        rc = ipa_setup_sys_pipe(ipa_wan_ep_cfg, (((&raw mut (*(rmnet_ipa3_ctx)).apps_to_ipa3_hdl)) as *mut u32));
        if (rc) != 0 {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"handle3_egress_format\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d failed to setup egress endpoint\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format\0".as_ptr()) as *const u8), (1955 as i32)) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d failed to setup egress endpoint\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format\0".as_ptr()) as *const u8), (1955 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d failed to setup egress endpoint\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format\0".as_ptr()) as *const u8), (1955 as i32));
                    }
                }
            }
            mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).pipe_handle_guard)) as *mut mutex));
            return rc;
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d engress WAN pipe setup successfully\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format\0".as_ptr()) as *const u8), (1959 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d engress WAN pipe setup successfully\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format\0".as_ptr()) as *const u8), (1959 as i32));
                }
            }
        }
        if (*(ipa3_ctx)).rmnet_ctl_enable {
            rmnet_config = ((0 as i32)) != 0;
            rc = ipa3_setup_apps_low_lat_prod_pipe(rmnet_config, (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_egress_param));
            if (rc) != 0 {
                {
                    { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"handle3_egress_format\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d failed to setup egress low lat endpoint\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format\0".as_ptr()) as *const u8), (1964 as i32)) };
}
 };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d failed to setup egress low lat endpoint\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format\0".as_ptr()) as *const u8), (1964 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d failed to setup egress low lat endpoint\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format\0".as_ptr()) as *const u8), (1964 as i32));
                        }
                    }
                }
                mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).pipe_handle_guard)) as *mut mutex));
                break '__lbl_low_lat_fail;
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d engress low lat pipe setup successfully\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format\0".as_ptr()) as *const u8), (1968 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d engress low lat pipe setup successfully\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format\0".as_ptr()) as *const u8), (1968 as i32));
                    }
                }
            }
        }
        mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).pipe_handle_guard)) as *mut mutex));
    } // label: low_lat_fail
    if (((*(rmnet_ipa3_ctx)).num_q6_rules) != ((0 as i32))) {
        if (!((*(ipa3_qmi_ctx)).modem_cfg_emb_pipe_flt)) {
            mutex_lock((((&raw mut (*(rmnet_ipa3_ctx)).add_mux_channel_lock)) as *mut mutex));
            rc = ipa3_wwan_add_ul_flt_rule_to_ipa();
            mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).add_mux_channel_lock)) as *mut mutex));
        }
        if (rc) != 0 {
            { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"handle3_egress_format\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d install UL rules failed\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format\0".as_ptr()) as *const u8), (1983 as i32)) };
}
 };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d install UL rules failed\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format\0".as_ptr()) as *const u8), (1983 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d install UL rules failed\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format\0".as_ptr()) as *const u8), (1983 as i32));
                }
            }
        } else {
            (*(rmnet_ipa3_ctx)).a7_ul_flt_set = ((1 as i32)) != 0;
        }
    } else {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d no UL-rules\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format\0".as_ptr()) as *const u8), (1988 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d no UL-rules\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format\0".as_ptr()) as *const u8), (1988 as i32));
                }
            }
        }
    }
    (*(rmnet_ipa3_ctx)).egress_set = ((1 as i32)) != 0;
    return rc;
    0 as i32
}

// source line 2000
unsafe extern "C" fn ipa3_setup_apps_wan_cons_pipes(mut ingress_param: *mut rmnet_ingress_param, mut pipe_status: *mut rmnet_ipa_pipe_setup_status, mut ingress_eps_mask: *mut i32, mut dev: *mut net_device) -> i32 {
    let mut ipa_wan_ep_cfg: *mut ipa_sys_connect_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_sys_connect_params);
    let mut ep_idx: i32 = 0 as i32;
    let mut coal_ep_idx: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut wan_hdl: i32 = 0 as i32;
    if (((*(ingress_param)).pipe_setup_status) == ((((2 as i32)) as u32))) {
        return rc;
    }
    coal_ep_idx = ipa_get_ep_mapping((((95 as i32)) as u32));
    ep_idx = ipa_get_ep_mapping((((35 as i32)) as u32));
    if ((ep_idx) == (((1 as i32)).wrapping_neg())) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Embedded datapath not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_cons_pipes\0".as_ptr()) as *const u8), (2017 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Embedded datapath not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_cons_pipes\0".as_ptr()) as *const u8), (2017 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Embedded datapath not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_cons_pipes\0".as_ptr()) as *const u8), (2017 as i32));
                }
            }
        }
        return rc;
    }
    ipa_wan_ep_cfg = (((&raw mut (*(rmnet_ipa3_ctx)).ipa_to_apps_ep_cfg)) as *mut ipa_sys_connect_params);
    (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).cfg).cs_offload_en = (((1 as i32)) as u32);
    if (!((ipa3_disable_apps_wan_cons_deaggr((*(ingress_param)).agg_byte_limit, (*(ingress_param)).agg_pkt_limit)) != 0)) {
        (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).aggr).aggr_byte_limit = (*(ingress_param)).agg_byte_limit;
        (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).aggr).aggr_pkt_limit = (*(ingress_param)).agg_pkt_limit;
        (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).aggr).aggr_time_limit = (*(ingress_param)).agg_time_limit;
        if ((((((*(ipa3_ctx)).ulso_wa) as i32)) != 0) && ((((*(ingress_param)).ingress_ep_type) == ((0 as u32))))) {
            (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).aggr).aggr_time_limit = (0 as u32);
        }
    }
    if ((*(ingress_param)).cs_offload_en) != 0 {
        (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr).hdr_len = (((8 as i32)) as u32);
        (*(rmnet_ipa3_ctx)).dl_csum_offload_enabled = ((1 as i32)) != 0;
    } else {
        (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr).hdr_len = (((4 as i32)) as u32);
        (*(rmnet_ipa3_ctx)).dl_csum_offload_enabled = ((0 as i32)) != 0;
    }
    (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr).hdr_ofst_metadata_valid = (((1 as i32)) as u32);
    (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr).hdr_ofst_metadata = (((1 as i32)) as u32);
    (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr).hdr_ofst_pkt_size_valid = (((1 as i32)) as u32);
    (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr).hdr_ofst_pkt_size = (((2 as i32)) as u32);
    (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_total_len_or_pad_valid = ((1 as i32)) != 0;
    (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_total_len_or_pad = (0 as u32);
    (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_payload_len_inc_padding = ((1 as i32)) != 0;
    (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_total_len_or_pad_offset = (0 as u32);
    (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_little_endian = ((0 as i32)) != 0;
    (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).metadata_mask).metadata_mask = (4278190080 as u32);
    if (((*(ingress_param)).ingress_ep_type) == ((((1 as i32)) as u32))) {
        if ((((*(dev)).features) & ((36028797018963968 as u64)))) != 0 {
            if ((coal_ep_idx) == (((1 as i32)).wrapping_neg())) {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d Trying to setup def WAN before coals\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_cons_pipes\0".as_ptr()) as *const u8), (2071 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Trying to setup def WAN before coals\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_cons_pipes\0".as_ptr()) as *const u8), (2071 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Trying to setup def WAN before coals\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_cons_pipes\0".as_ptr()) as *const u8), (2071 as i32));
                        }
                    }
                }
                mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).pipe_handle_guard)) as *mut mutex));
                return ((14 as i32)).wrapping_neg();
            } else {
                if (!((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((coal_ep_idx) as isize))).valid) != 0)) {
                    {
                        { {
}
_printk(((b"\x013ipa-wan %s:%d Trying to setup def WAN before coals.\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_cons_pipes\0".as_ptr()) as *const u8), (2076 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Trying to setup def WAN before coals.\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_cons_pipes\0".as_ptr()) as *const u8), (2076 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Trying to setup def WAN before coals.\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_cons_pipes\0".as_ptr()) as *const u8), (2076 as i32));
                            }
                        }
                    }
                    mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).pipe_handle_guard)) as *mut mutex));
                    return ((14 as i32)).wrapping_neg();
                }
            }
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Setting up default pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_cons_pipes\0".as_ptr()) as *const u8), (2083 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Setting up default pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_cons_pipes\0".as_ptr()) as *const u8), (2083 as i32));
                }
            }
        }
        (*(ipa_wan_ep_cfg)).client = (((35 as i32)) as u32);
        (*(pipe_status)).ep_type = (1 as i32);
        { let __lp = (ingress_eps_mask) as *mut i32; let __old = *__lp; let __nv = (__old | ((1 as i32))); *__lp = __nv; __nv };
    } else {
        if (((((*(ingress_param)).ingress_ep_type) == ((0 as u32)))) && (((((*(dev)).features) & ((36028797018963968 as u64)))) != 0)) {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Setting up coalescing pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_cons_pipes\0".as_ptr()) as *const u8), (2090 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Setting up coalescing pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_cons_pipes\0".as_ptr()) as *const u8), (2090 as i32));
                    }
                }
            }
            (*(ipa_wan_ep_cfg)).client = (((95 as i32)) as u32);
            (*(pipe_status)).ep_type = (0 as i32);
            { let __lp = (ingress_eps_mask) as *mut i32; let __old = *__lp; let __nv = (__old | ((2 as i32))); *__lp = __nv; __nv };
        } else {
            return rc;
        }
    }
    (*(ipa_wan_ep_cfg)).notify = Some(apps_ipa_packet_receive_notify);
    (*(ipa_wan_ep_cfg)).r#priv = ((dev) as *mut core::ffi::c_void);
    if (ipa3_rmnet_res).ipa_napi_enable {
        (*(ipa_wan_ep_cfg)).napi_obj = (((&raw mut (*((*(rmnet_ipa3_ctx)).wwan_priv)).napi)) as *mut napi_struct);
    }
    (*(ipa_wan_ep_cfg)).desc_fifo_sz = (((ipa3_rmnet_res).wan_rx_desc_size).wrapping_mul((((8 as i32)) as u32)));
    if (atomic_read((((((&raw mut (*(rmnet_ipa3_ctx)).is_ssr)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d In SSR sequence/recovery\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_cons_pipes\0".as_ptr()) as *const u8), (2107 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d In SSR sequence/recovery\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_cons_pipes\0".as_ptr()) as *const u8), (2107 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d In SSR sequence/recovery\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_cons_pipes\0".as_ptr()) as *const u8), (2107 as i32));
                }
            }
        }
        return rc;
    }
    (*(ipa_wan_ep_cfg)).ext_ioctl_v2 = ((1 as i32)) != 0;
    (*(ipa_wan_ep_cfg)).int_modt = (*(ingress_param)).int_modt;
    (*(ipa_wan_ep_cfg)).int_modc = (*(ingress_param)).int_modc;
    (*(ipa_wan_ep_cfg)).buff_size = (*(ingress_param)).buff_size;
    if (((((*(ipa_wan_ep_cfg)).client) == ((((35 as i32)) as u32)))) && (((((*(ingress_eps_mask))) & ((2 as i32)))) != 0)) {
        rc = ipa_setup_sys_pipe((((&raw mut (*(rmnet_ipa3_ctx)).ipa_to_apps_ep_cfg)) as *mut ipa_sys_connect_params), (((((&raw mut (wan_hdl))) as *mut i32)) as *mut u32));
    } else {
        rc = ipa_setup_sys_pipe((((&raw mut (*(rmnet_ipa3_ctx)).ipa_to_apps_ep_cfg)) as *mut ipa_sys_connect_params), (((&raw mut (*(rmnet_ipa3_ctx)).ipa3_to_apps_hdl)) as *mut u32));
    }
    if (rc) != 0 {
        (*(pipe_status)).status = (1 as i32);
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d failed to setup default/coal pipe rc = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_cons_pipes\0".as_ptr()) as *const u8), (2126 as i32), rc) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d failed to setup default/coal pipe rc = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_cons_pipes\0".as_ptr()) as *const u8), (2126 as i32), rc);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d failed to setup default/coal pipe rc = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_cons_pipes\0".as_ptr()) as *const u8), (2126 as i32), rc);
                }
            }
        }
        return rc;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Ingress default/coal pipe setup successfully\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_cons_pipes\0".as_ptr()) as *const u8), (2130 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Ingress default/coal pipe setup successfully\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_cons_pipes\0".as_ptr()) as *const u8), (2130 as i32));
            }
        }
    }
    (*(ingress_param)).pipe_setup_status = (0 as u32);
    (*(pipe_status)).status = (2 as i32);
    return rc;
}

// source line 2147
unsafe extern "C" fn handle3_ingress_format_v2(mut dev: *mut net_device, mut ioctl_ptr: u64) -> i32 {
    let mut ingress_ioctl_v2_data: ingress_format_v2 = core::mem::zeroed::<ingress_format_v2>();
    let mut ingress_param: [rmnet_ingress_param; 4] = core::mem::zeroed::<[rmnet_ingress_param; 4]>();
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut rmnet_config: bool = false;
    let mut rc: i32 = (0 as i32);
    if (copy_from_user((((((&raw mut (ingress_ioctl_v2_data))) as *mut ingress_format_v2)) as *mut core::ffi::c_void), (({ (1 as i32);
((ioctl_ptr) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (16u64))) != 0 {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d failed to copy ingress extended ioctl v2 data\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2158 as i32)) };
}
 };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d failed to copy ingress extended ioctl v2 data\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2158 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d failed to copy ingress extended ioctl v2 data\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2158 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (((ingress_ioctl_v2_data).number_of_eps) > ((((4 as i32)) as u32))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d Ingress pipe count mismatch\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2164 as i32)) };
}
 };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Ingress pipe count mismatch\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2164 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Ingress pipe count mismatch\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2164 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (((((ingress_ioctl_v2_data).ingress_param_size) as u64)) != ((40u64))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d Ingress pipe param size mismatch\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2170 as i32)) };
}
 };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Ingress pipe param size mismatch\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2170 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Ingress pipe param size mismatch\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2170 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (copy_from_user((((((&raw mut (ingress_param))) as *mut [rmnet_ingress_param; 4])) as *mut core::ffi::c_void), (({ (1 as i32);
(((ingress_ioctl_v2_data).ingress_param_ptr) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((40u64)).wrapping_mul((((ingress_ioctl_v2_data).number_of_eps) as u64))))) != 0 {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d Failed to copy all ingress pipes' params\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2178 as i32)) };
}
 };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Failed to copy all ingress pipes' params\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2178 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Failed to copy all ingress pipes' params\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2178 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ingress_ioctl_v2_data.number_of_eps = %d\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2183 as i32), (ingress_ioctl_v2_data).number_of_eps);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ingress_ioctl_v2_data.number_of_eps = %d\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2183 as i32), (ingress_ioctl_v2_data).number_of_eps);
            }
        }
    }
    mutex_lock((((&raw mut (*(rmnet_ipa3_ctx)).pipe_handle_guard)) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((ingress_ioctl_v2_data).number_of_eps))) { break '__kf_loop_1; }
            ((*((((&raw mut (ingress_param))) as *mut rmnet_ingress_param)).wrapping_offset((i) as isize))).pipe_setup_status = (((1 as i32)) as u32);
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d pipe ep_type = %d cs_offload_en = %d buff_size =%d\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2192 as i32), ((*((((&raw mut (ingress_param))) as *mut rmnet_ingress_param)).wrapping_offset((i) as isize))).ingress_ep_type, ((*((((&raw mut (ingress_param))) as *mut rmnet_ingress_param)).wrapping_offset((i) as isize))).cs_offload_en, ((*((((&raw mut (ingress_param))) as *mut rmnet_ingress_param)).wrapping_offset((i) as isize))).buff_size);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d pipe ep_type = %d cs_offload_en = %d buff_size =%d\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2192 as i32), ((*((((&raw mut (ingress_param))) as *mut rmnet_ingress_param)).wrapping_offset((i) as isize))).ingress_ep_type, ((*((((&raw mut (ingress_param))) as *mut rmnet_ingress_param)).wrapping_offset((i) as isize))).cs_offload_en, ((*((((&raw mut (ingress_param))) as *mut rmnet_ingress_param)).wrapping_offset((i) as isize))).buff_size);
                    }
                }
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d agg_limit byte =%d time =%d pkt =%d\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2196 as i32), ((*((((&raw mut (ingress_param))) as *mut rmnet_ingress_param)).wrapping_offset((i) as isize))).agg_byte_limit, ((*((((&raw mut (ingress_param))) as *mut rmnet_ingress_param)).wrapping_offset((i) as isize))).agg_time_limit, ((*((((&raw mut (ingress_param))) as *mut rmnet_ingress_param)).wrapping_offset((i) as isize))).agg_pkt_limit);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d agg_limit byte =%d time =%d pkt =%d\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2196 as i32), ((*((((&raw mut (ingress_param))) as *mut rmnet_ingress_param)).wrapping_offset((i) as isize))).agg_byte_limit, ((*((((&raw mut (ingress_param))) as *mut rmnet_ingress_param)).wrapping_offset((i) as isize))).agg_time_limit, ((*((((&raw mut (ingress_param))) as *mut rmnet_ingress_param)).wrapping_offset((i) as isize))).agg_pkt_limit);
                    }
                }
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d int_modt = %d int_modc = %d\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2198 as i32), ((*((((&raw mut (ingress_param))) as *mut rmnet_ingress_param)).wrapping_offset((i) as isize))).int_modt, ((*((((&raw mut (ingress_param))) as *mut rmnet_ingress_param)).wrapping_offset((i) as isize))).int_modc);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d int_modt = %d int_modc = %d\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2198 as i32), ((*((((&raw mut (ingress_param))) as *mut rmnet_ingress_param)).wrapping_offset((i) as isize))).int_modt, ((*((((&raw mut (ingress_param))) as *mut rmnet_ingress_param)).wrapping_offset((i) as isize))).int_modc);
                    }
                }
            }
            if ((((((*((((&raw mut (ingress_param))) as *mut rmnet_ingress_param)).wrapping_offset((i) as isize))).ingress_ep_type) == ((((1 as i32)) as u32)))) || (((((*((((&raw mut (ingress_param))) as *mut rmnet_ingress_param)).wrapping_offset((i) as isize))).ingress_ep_type) == ((0 as u32))))) {
                memset((((((&raw mut (*(rmnet_ipa3_ctx)).ipa_to_apps_ep_cfg)) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((4 as i32)))) { break '__kf_loop_2; }
                        if ((((((((*((((&raw mut (ingress_param))) as *mut rmnet_ingress_param)).wrapping_offset((i) as isize))).ingress_ep_type) == ((((1 as i32)) as u32)))) && (((((*((((&raw mut (ingress_pipe_status))) as *mut rmnet_ipa_pipe_setup_status)).wrapping_offset((j) as isize))).ep_type) == ((1 as i32)))))) && (((((*((((&raw mut (ingress_pipe_status))) as *mut rmnet_ipa_pipe_setup_status)).wrapping_offset((j) as isize))).status) == ((2 as i32))))) {
                            ((*((((&raw mut (ingress_param))) as *mut rmnet_ingress_param)).wrapping_offset((i) as isize))).pipe_setup_status = (((2 as i32)) as u32);
                            {
                                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d Receiving ingress wan default ioctl again\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2214 as i32)) };
}
 };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Receiving ingress wan default ioctl again\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2214 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Receiving ingress wan default ioctl again\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2214 as i32));
                                    }
                                }
                            }
                            break '__kf_loop_2;
                        }
                    }
                }
                {
                    j = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((4 as i32)))) { break '__kf_loop_3; }
                        if ((((((((*((((&raw mut (ingress_param))) as *mut rmnet_ingress_param)).wrapping_offset((i) as isize))).ingress_ep_type) == ((0 as u32)))) && (((((*((((&raw mut (ingress_pipe_status))) as *mut rmnet_ipa_pipe_setup_status)).wrapping_offset((j) as isize))).ep_type) == ((0 as i32)))))) && (((((*((((&raw mut (ingress_pipe_status))) as *mut rmnet_ipa_pipe_setup_status)).wrapping_offset((j) as isize))).status) == ((2 as i32))))) {
                            ((*((((&raw mut (ingress_param))) as *mut rmnet_ingress_param)).wrapping_offset((i) as isize))).pipe_setup_status = (((2 as i32)) as u32);
                            {
                                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d Receiving ingress coal ioctl again\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2226 as i32)) };
}
 };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Receiving ingress coal ioctl again\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2226 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Receiving ingress coal ioctl again\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2226 as i32));
                                    }
                                }
                            }
                            break '__kf_loop_3;
                        }
                    }
                }
                rc = ipa3_setup_apps_wan_cons_pipes((((((((&raw mut (ingress_param))) as *mut rmnet_ingress_param)).wrapping_offset((i) as isize))) as *mut rmnet_ingress_param), (((((((&raw mut (ingress_pipe_status))) as *mut rmnet_ipa_pipe_setup_status)).wrapping_offset((i) as isize))) as *mut rmnet_ipa_pipe_setup_status), (((&raw mut (*(rmnet_ipa3_ctx)).ingress_eps_mask)) as *mut i32), dev);
                if ((rc) == (((14 as i32)).wrapping_neg())) {
                    {
                        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d Failed to setup wan/coal cons pipes\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2237 as i32)) };
}
 };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Failed to setup wan/coal cons pipes\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2237 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Failed to setup wan/coal cons pipes\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2237 as i32));
                            }
                        }
                    }
                    mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).pipe_handle_guard)) as *mut mutex));
                    return rc;
                }
            } else {
                if ((((*((((&raw mut (ingress_param))) as *mut rmnet_ingress_param)).wrapping_offset((i) as isize))).ingress_ep_type) == ((((2 as i32)) as u32))) {
                    {
                        j = (0 as i32);
                        let mut __kf_first_4: bool = true;
                        '__kf_loop_4: loop {
                            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((j) < ((4 as i32)))) { break '__kf_loop_4; }
                            if ((((((*((((&raw mut (ingress_pipe_status))) as *mut rmnet_ipa_pipe_setup_status)).wrapping_offset((j) as isize))).ep_type) == ((2 as i32)))) && (((((*((((&raw mut (ingress_pipe_status))) as *mut rmnet_ipa_pipe_setup_status)).wrapping_offset((j) as isize))).status) == ((2 as i32))))) {
                                ((*((((&raw mut (ingress_param))) as *mut rmnet_ingress_param)).wrapping_offset((i) as isize))).pipe_setup_status = (((2 as i32)) as u32);
                                {
                                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d Receiving ingress low lat ctrl ioctl again\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2251 as i32)) };
}
 };
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Receiving ingress low lat ctrl ioctl again\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2251 as i32));
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Receiving ingress low lat ctrl ioctl again\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2251 as i32));
                                        }
                                    }
                                }
                                break '__kf_loop_4;
                            }
                        }
                    }
                    if ((((((*(ipa3_ctx)).rmnet_ctl_enable) as i32)) != 0) && (((((*((((&raw mut (ingress_param))) as *mut rmnet_ingress_param)).wrapping_offset((i) as isize))).pipe_setup_status) == ((((2 as i32)) as u32))))) {
                        continue '__kf_loop_1;
                    }
                    ((*((((&raw mut (ingress_pipe_status))) as *mut rmnet_ipa_pipe_setup_status)).wrapping_offset((i) as isize))).ep_type = (2 as i32);
                    rmnet_config = ((1 as i32)) != 0;
                    rc = ipa3_setup_apps_low_lat_cons_pipe(rmnet_config, (((((((&raw mut (ingress_param))) as *mut rmnet_ingress_param)).wrapping_offset((i) as isize))) as *mut rmnet_ingress_param));
                    if (rc) != 0 {
                        {
                            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d failed to setup ingress low lat endpoint\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2265 as i32)) };
}
 };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d failed to setup ingress low lat endpoint\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2265 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d failed to setup ingress low lat endpoint\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2265 as i32));
                                }
                            }
                        }
                        ((*((((&raw mut (ingress_pipe_status))) as *mut rmnet_ipa_pipe_setup_status)).wrapping_offset((i) as isize))).status = (1 as i32);
                        continue '__kf_loop_1;
                    }
                    { let __lp = ((&raw mut (*(rmnet_ipa3_ctx)).ingress_eps_mask)) as *mut i32; let __old = *__lp; let __nv = (__old | ((4 as i32))); *__lp = __nv; __nv };
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Ingress LOW LAT CTRL pipe setup successfully\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2270 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Ingress LOW LAT CTRL pipe setup successfully\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2270 as i32));
                            }
                        }
                    }
                    ((*((((&raw mut (ingress_param))) as *mut rmnet_ingress_param)).wrapping_offset((i) as isize))).pipe_setup_status = (0 as u32);
                    ((*((((&raw mut (ingress_pipe_status))) as *mut rmnet_ipa_pipe_setup_status)).wrapping_offset((i) as isize))).status = (2 as i32);
                } else {
                    if ((((*((((&raw mut (ingress_param))) as *mut rmnet_ingress_param)).wrapping_offset((i) as isize))).ingress_ep_type) == ((((3 as i32)) as u32))) {
                        {
                            j = (0 as i32);
                            let mut __kf_first_5: bool = true;
                            '__kf_loop_5: loop {
                                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((j) < ((4 as i32)))) { break '__kf_loop_5; }
                                if ((((((*((((&raw mut (ingress_pipe_status))) as *mut rmnet_ipa_pipe_setup_status)).wrapping_offset((j) as isize))).ep_type) == ((3 as i32)))) && (((((*((((&raw mut (ingress_pipe_status))) as *mut rmnet_ipa_pipe_setup_status)).wrapping_offset((j) as isize))).status) == ((2 as i32))))) {
                                    ((*((((&raw mut (ingress_param))) as *mut rmnet_ingress_param)).wrapping_offset((i) as isize))).pipe_setup_status = (((2 as i32)) as u32);
                                    {
                                        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d Receiving ingress low lat data ioctl again\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2284 as i32)) };
}
 };
                                        {
                                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Receiving ingress low lat data ioctl again\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2284 as i32));
                                            }
                                        }
                                        {
                                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Receiving ingress low lat data ioctl again\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2284 as i32));
                                            }
                                        }
                                    }
                                    break '__kf_loop_5;
                                }
                            }
                        }
                        if ((((((*(ipa3_ctx)).rmnet_ll_enable) as i32)) != 0) && (((((*((((&raw mut (ingress_param))) as *mut rmnet_ingress_param)).wrapping_offset((i) as isize))).pipe_setup_status) == ((((2 as i32)) as u32))))) {
                            continue '__kf_loop_1;
                        }
                        ((*((((&raw mut (ingress_pipe_status))) as *mut rmnet_ipa_pipe_setup_status)).wrapping_offset((i) as isize))).ep_type = (3 as i32);
                        rc = ipa3_setup_apps_low_lat_data_cons_pipe((((((((&raw mut (ingress_param))) as *mut rmnet_ingress_param)).wrapping_offset((i) as isize))) as *mut rmnet_ingress_param), dev);
                        if (rc) != 0 {
                            {
                                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d failed to setup ingress low lat data endpoint\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2297 as i32)) };
}
 };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d failed to setup ingress low lat data endpoint\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2297 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d failed to setup ingress low lat data endpoint\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2297 as i32));
                                    }
                                }
                            }
                            ((*((((&raw mut (ingress_pipe_status))) as *mut rmnet_ipa_pipe_setup_status)).wrapping_offset((i) as isize))).status = (1 as i32);
                            continue '__kf_loop_1;
                        }
                        { let __lp = ((&raw mut (*(rmnet_ipa3_ctx)).ingress_eps_mask)) as *mut i32; let __old = *__lp; let __nv = (__old | ((8 as i32))); *__lp = __nv; __nv };
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Ingress LOW LAT DATA pipe setup successfully\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2302 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Ingress LOW LAT DATA pipe setup successfully\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2302 as i32));
                                }
                            }
                        }
                        ((*((((&raw mut (ingress_param))) as *mut rmnet_ingress_param)).wrapping_offset((i) as isize))).pipe_setup_status = (0 as u32);
                        ((*((((&raw mut (ingress_pipe_status))) as *mut rmnet_ipa_pipe_setup_status)).wrapping_offset((i) as isize))).status = (2 as i32);
                    } else {
                        {
                            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d Ingress ep_type not defined\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2307 as i32)) };
}
 };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Ingress ep_type not defined\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2307 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Ingress ep_type not defined\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2307 as i32));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (copy_to_user({ (1 as i32);
(((ingress_ioctl_v2_data).ingress_param_ptr) as *mut core::ffi::c_void) }, (((((&raw mut (ingress_param))) as *mut [rmnet_ingress_param; 4])) as *const core::ffi::c_void), (((40u64)).wrapping_mul((((ingress_ioctl_v2_data).number_of_eps) as u64))))) != 0 {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d Ingress copy to user failed\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2315 as i32)) };
}
 };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Ingress copy to user failed\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2315 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Ingress copy to user failed\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2315 as i32));
                }
            }
        }
        mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).pipe_handle_guard)) as *mut mutex));
        return ((14 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).pipe_handle_guard)) as *mut mutex));
    if ((if ((((*(dev)).features) & ((36028797018963968 as u64)))) != 0 { (((*(rmnet_ipa3_ctx)).ingress_eps_mask) & ((3 as i32))) } else { (((*(rmnet_ipa3_ctx)).ingress_eps_mask) & ((1 as i32))) })) != 0 {
        if (*(rmnet_ipa3_ctx)).wan_rt_table_setup {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d WAN rt table already exists\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2326 as i32)) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d WAN rt table already exists\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2326 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d WAN rt table already exists\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2326 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        rc = ipa3_setup_a7_qmap_hdr();
        if (rc) != 0 {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d A7 QMAP header setup failed\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2332 as i32)) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d A7 QMAP header setup failed\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2332 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d A7 QMAP header setup failed\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2332 as i32));
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        rc = ipa3_setup_dflt_wan_rt_tables();
        if (rc) != 0 {
            ipa3_del_a7_qmap_hdr();
            return rc;
        }
        if (*(ipa3_ctx)).rmnet_ll_enable {
            rc = ipa3_setup_low_lat_rt_rules();
            if (rc) != 0 {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d low lat rt rule add failed = %d\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2345 as i32), rc) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d low lat rt rule add failed = %d\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2345 as i32), rc);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d low lat rt rule add failed = %d\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2345 as i32), rc);
                    }
                }
            }
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ingress_ep_mask = %d\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2348 as i32), (*(rmnet_ipa3_ctx)).ingress_eps_mask);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ingress_ep_mask = %d\n\0".as_ptr()) as *const u8), ((b"handle3_ingress_format_v2\0".as_ptr()) as *const u8), (2348 as i32), (*(rmnet_ipa3_ctx)).ingress_eps_mask);
                }
            }
        }
        ipa_send_wan_pipe_ind_to_modem((*(rmnet_ipa3_ctx)).ingress_eps_mask);
        (*(rmnet_ipa3_ctx)).wan_rt_table_setup = ((1 as i32)) != 0;
    }
    return (0 as i32);
}

// source line 2360
unsafe extern "C" fn ipa3_setup_apps_wan_prod_pipes(mut egress_param: *mut rmnet_egress_param, mut pipe_status: *mut rmnet_ipa_pipe_setup_status, mut dev: *mut net_device) -> i32 {
    let mut ipa_wan_ep_cfg: *mut ipa_sys_connect_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_sys_connect_params);
    let mut ep_idx: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    if (((*(egress_param)).pipe_setup_status) == ((((2 as i32)) as u32))) {
        return rc;
    }
    ep_idx = ipa_get_ep_mapping((((34 as i32)) as u32));
    if ((ep_idx) == (((1 as i32)).wrapping_neg())) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Embedded datapath not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_prod_pipes\0".as_ptr()) as *const u8), (2374 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Embedded datapath not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_prod_pipes\0".as_ptr()) as *const u8), (2374 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Embedded datapath not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_prod_pipes\0".as_ptr()) as *const u8), (2374 as i32));
                }
            }
        }
        return rc;
    }
    if (((!(((*(egress_param)).cs_offload_en) != 0))) && (((*(egress_param)).ulso_en) != 0)) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d ULSO enabled but cs_offload not enabled\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_prod_pipes\0".as_ptr()) as *const u8), (2380 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ULSO enabled but cs_offload not enabled\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_prod_pipes\0".as_ptr()) as *const u8), (2380 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ULSO enabled but cs_offload not enabled\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_prod_pipes\0".as_ptr()) as *const u8), (2380 as i32));
                }
            }
        }
        (*(pipe_status)).status = (1 as i32);
        return rc;
    }
    ipa_wan_ep_cfg = (((&raw mut (*(rmnet_ipa3_ctx)).apps_to_ipa_ep_cfg)) as *mut ipa_sys_connect_params);
    if ((((*(egress_param)).cs_offload_en) != 0) && (((((*(dev)).features) & ((18 as u64)))) != 0)) {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d UL Chksum set\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_prod_pipes\0".as_ptr()) as *const u8), (2387 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d UL Chksum set\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_prod_pipes\0".as_ptr()) as *const u8), (2387 as i32));
                }
            }
        }
        (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr).hdr_len = (((8 as i32)) as u32);
        (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).cfg).cs_offload_en = (((1 as i32)) as u32);
        (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).cfg).cs_metadata_hdr_offset = (((1 as i32)) as u8);
        if ((((*(egress_param)).ulso_en) != 0) && (((((*(dev)).features) & ((1900545 as u64)))) != 0)) {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ULSO set\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_prod_pipes\0".as_ptr()) as *const u8), (2395 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ULSO set\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_prod_pipes\0".as_ptr()) as *const u8), (2395 as i32));
                    }
                }
            }
            (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).ulso).ipid_min_max_idx = (((*(egress_param)).ipid_min_max_idx) as i32);
            (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).ulso).is_ulso_pipe = ((1 as i32)) != 0;
        }
    } else {
        (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr).hdr_len = (((4 as i32)) as u32);
        (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).cfg).cs_offload_en = (0 as u32);
    }
    if ((*(egress_param)).aggr_en) != 0 {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d WAN UL Aggr enabled\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_prod_pipes\0".as_ptr()) as *const u8), (2407 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d WAN UL Aggr enabled\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_prod_pipes\0".as_ptr()) as *const u8), (2407 as i32));
                }
            }
        }
        (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).aggr).aggr_en = (((2 as i32)) as u32);
        (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).aggr).aggr = (((6 as i32)) as u32);
        (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).deaggr).packet_offset_valid = ((0 as i32)) != 0;
        (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr).hdr_ofst_pkt_size = (((2 as i32)) as u32);
        (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_total_len_or_pad_valid = ((1 as i32)) != 0;
        (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_total_len_or_pad = (0 as u32);
        (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_pad_to_alignment = (((2 as i32)) as u32);
        (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_payload_len_inc_padding = ((1 as i32)) != 0;
        (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_total_len_or_pad_offset = (0 as u32);
        (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_little_endian = ((0 as i32)) != 0;
    } else {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d WAN UL Aggregation disabled\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_prod_pipes\0".as_ptr()) as *const u8), (2423 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d WAN UL Aggregation disabled\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_prod_pipes\0".as_ptr()) as *const u8), (2423 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d WAN UL Aggregation disabled\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_prod_pipes\0".as_ptr()) as *const u8), (2423 as i32));
                }
            }
        }
        (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).aggr).aggr_en = (0 as u32);
    }
    (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr).hdr_ofst_metadata_valid = (((1 as i32)) as u32);
    (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).hdr).hdr_ofst_metadata = (0 as u32);
    (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).mode).dst = (((34 as i32)) as u32);
    (((*(ipa_wan_ep_cfg)).ipa_ep_cfg).mode).mode = (0 as u32);
    (*(ipa_wan_ep_cfg)).client = (((34 as i32)) as u32);
    (*(ipa_wan_ep_cfg)).notify = Some(apps_ipa_tx_complete_notify);
    (*(ipa_wan_ep_cfg)).desc_fifo_sz = (((4096 as i32)) as u32);
    (*(ipa_wan_ep_cfg)).r#priv = ((dev) as *mut core::ffi::c_void);
    (*(ipa_wan_ep_cfg)).ext_ioctl_v2 = ((1 as i32)) != 0;
    (*(ipa_wan_ep_cfg)).int_modt = (*(egress_param)).int_modt;
    (*(ipa_wan_ep_cfg)).int_modc = (*(egress_param)).int_modc;
    if (atomic_read((((((&raw mut (*(rmnet_ipa3_ctx)).is_ssr)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d In SSR sequence/recovery\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_prod_pipes\0".as_ptr()) as *const u8), (2441 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d In SSR sequence/recovery\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_prod_pipes\0".as_ptr()) as *const u8), (2441 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d In SSR sequence/recovery\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_prod_pipes\0".as_ptr()) as *const u8), (2441 as i32));
                }
            }
        }
        return rc;
    }
    (*(pipe_status)).ep_type = (0 as i32);
    rc = ipa_setup_sys_pipe(ipa_wan_ep_cfg, (((&raw mut (*(rmnet_ipa3_ctx)).apps_to_ipa3_hdl)) as *mut u32));
    if (rc) != 0 {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d failed to setup egress default pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_prod_pipes\0".as_ptr()) as *const u8), (2451 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d failed to setup egress default pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_prod_pipes\0".as_ptr()) as *const u8), (2451 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d failed to setup egress default pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_prod_pipes\0".as_ptr()) as *const u8), (2451 as i32));
                }
            }
        }
        (*(pipe_status)).status = (1 as i32);
        return rc;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Egress WAN pipe setup successful\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_prod_pipes\0".as_ptr()) as *const u8), (2456 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Egress WAN pipe setup successful\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_wan_prod_pipes\0".as_ptr()) as *const u8), (2456 as i32));
            }
        }
    }
    (*(egress_param)).pipe_setup_status = (0 as u32);
    (*(pipe_status)).status = (2 as i32);
    return rc;
}

// source line 2472
unsafe extern "C" fn handle3_egress_format_v2(mut dev: *mut net_device, mut ioctl_ptr: u64) -> i32 {
    let mut egress_ioctl_v2_data: egress_format_v2 = core::mem::zeroed::<egress_format_v2>();
    let mut egress_param: [rmnet_egress_param; 3] = core::mem::zeroed::<[rmnet_egress_param; 3]>();
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut rmnet_config: bool = false;
    if (copy_from_user((((((&raw mut (egress_ioctl_v2_data))) as *mut egress_format_v2)) as *mut core::ffi::c_void), (({ (1 as i32);
((ioctl_ptr) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (16u64))) != 0 {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d failed to copy egress extended ioctl v2 data\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2483 as i32)) };
}
 };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d failed to copy egress extended ioctl v2 data\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2483 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d failed to copy egress extended ioctl v2 data\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2483 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (((egress_ioctl_v2_data).number_of_eps) > ((((3 as i32)) as u32))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d Egress pipe count mismatch = %d\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2490 as i32), (egress_ioctl_v2_data).number_of_eps) };
}
 };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Egress pipe count mismatch = %d\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2490 as i32), (egress_ioctl_v2_data).number_of_eps);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Egress pipe count mismatch = %d\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2490 as i32), (egress_ioctl_v2_data).number_of_eps);
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (((((egress_ioctl_v2_data).egress_param_size) as u64)) != ((32u64))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d Egress pipe param size mismatch\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2496 as i32)) };
}
 };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Egress pipe param size mismatch\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2496 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Egress pipe param size mismatch\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2496 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (copy_from_user((((((&raw mut (egress_param))) as *mut [rmnet_egress_param; 3])) as *mut core::ffi::c_void), (({ (1 as i32);
(((egress_ioctl_v2_data).egress_param_ptr) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((32u64)).wrapping_mul((((egress_ioctl_v2_data).number_of_eps) as u64))))) != 0 {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d Failed to copy all egress pipes' params\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2504 as i32)) };
}
 };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Failed to copy all egress pipes' params\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2504 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Failed to copy all egress pipes' params\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2504 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d egress_ioctl_v2_data.number_of_eps = %d\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2509 as i32), (egress_ioctl_v2_data).number_of_eps);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d egress_ioctl_v2_data.number_of_eps = %d\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2509 as i32), (egress_ioctl_v2_data).number_of_eps);
            }
        }
    }
    mutex_lock((((&raw mut (*(rmnet_ipa3_ctx)).pipe_handle_guard)) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((egress_ioctl_v2_data).number_of_eps))) { break '__kf_loop_1; }
            ((*((((&raw mut (egress_param))) as *mut rmnet_egress_param)).wrapping_offset((i) as isize))).pipe_setup_status = (((1 as i32)) as u32);
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d cs_offload_en = %d, aggr_en = %d, ulso_en = %d\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2518 as i32), ((*((((&raw mut (egress_param))) as *mut rmnet_egress_param)).wrapping_offset((i) as isize))).cs_offload_en, ((*((((&raw mut (egress_param))) as *mut rmnet_egress_param)).wrapping_offset((i) as isize))).aggr_en, ((*((((&raw mut (egress_param))) as *mut rmnet_egress_param)).wrapping_offset((i) as isize))).ulso_en);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d cs_offload_en = %d, aggr_en = %d, ulso_en = %d\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2518 as i32), ((*((((&raw mut (egress_param))) as *mut rmnet_egress_param)).wrapping_offset((i) as isize))).cs_offload_en, ((*((((&raw mut (egress_param))) as *mut rmnet_egress_param)).wrapping_offset((i) as isize))).aggr_en, ((*((((&raw mut (egress_param))) as *mut rmnet_egress_param)).wrapping_offset((i) as isize))).ulso_en);
                    }
                }
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ipid_min_max_idx = %d, int_modt = %d, int_modc = %d\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2522 as i32), ((*((((&raw mut (egress_param))) as *mut rmnet_egress_param)).wrapping_offset((i) as isize))).ipid_min_max_idx, ((*((((&raw mut (egress_param))) as *mut rmnet_egress_param)).wrapping_offset((i) as isize))).int_modt, ((*((((&raw mut (egress_param))) as *mut rmnet_egress_param)).wrapping_offset((i) as isize))).int_modc);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ipid_min_max_idx = %d, int_modt = %d, int_modc = %d\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2522 as i32), ((*((((&raw mut (egress_param))) as *mut rmnet_egress_param)).wrapping_offset((i) as isize))).ipid_min_max_idx, ((*((((&raw mut (egress_param))) as *mut rmnet_egress_param)).wrapping_offset((i) as isize))).int_modt, ((*((((&raw mut (egress_param))) as *mut rmnet_egress_param)).wrapping_offset((i) as isize))).int_modc);
                    }
                }
            }
            if ((((*((((&raw mut (egress_param))) as *mut rmnet_egress_param)).wrapping_offset((i) as isize))).egress_ep_type) == ((0 as u32))) {
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((3 as i32)))) { break '__kf_loop_2; }
                        if ((((((*((((&raw mut (egress_pipe_status))) as *mut rmnet_ipa_pipe_setup_status)).wrapping_offset((j) as isize))).ep_type) == ((0 as i32)))) && (((((*((((&raw mut (egress_pipe_status))) as *mut rmnet_ipa_pipe_setup_status)).wrapping_offset((j) as isize))).status) == ((2 as i32))))) {
                            {
                                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d Receiving egress default ioctl again\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2528 as i32)) };
}
 };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Receiving egress default ioctl again\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2528 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Receiving egress default ioctl again\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2528 as i32));
                                    }
                                }
                            }
                            ((*((((&raw mut (egress_param))) as *mut rmnet_egress_param)).wrapping_offset((i) as isize))).pipe_setup_status = (((2 as i32)) as u32);
                            break '__kf_loop_2;
                        }
                    }
                }
                rc = ipa3_setup_apps_wan_prod_pipes((((((((&raw mut (egress_param))) as *mut rmnet_egress_param)).wrapping_offset((i) as isize))) as *mut rmnet_egress_param), (((((((&raw mut (egress_pipe_status))) as *mut rmnet_ipa_pipe_setup_status)).wrapping_offset((i) as isize))) as *mut rmnet_ipa_pipe_setup_status), dev);
                if ((rc) == (((14 as i32)).wrapping_neg())) {
                    {
                        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d Failed to setup wan prod pipes\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2539 as i32)) };
}
 };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Failed to setup wan prod pipes\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2539 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Failed to setup wan prod pipes\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2539 as i32));
                            }
                        }
                    }
                    mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).pipe_handle_guard)) as *mut mutex));
                    return rc;
                }
            } else {
                if ((((*((((&raw mut (egress_param))) as *mut rmnet_egress_param)).wrapping_offset((i) as isize))).egress_ep_type) == ((((1 as i32)) as u32))) {
                    {
                        j = (0 as i32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((j) < ((3 as i32)))) { break '__kf_loop_3; }
                            if ((((((*((((&raw mut (egress_pipe_status))) as *mut rmnet_ipa_pipe_setup_status)).wrapping_offset((j) as isize))).ep_type) == ((1 as i32)))) && (((((*((((&raw mut (egress_pipe_status))) as *mut rmnet_ipa_pipe_setup_status)).wrapping_offset((j) as isize))).status) == ((2 as i32))))) {
                                ((*((((&raw mut (egress_param))) as *mut rmnet_egress_param)).wrapping_offset((i) as isize))).pipe_setup_status = (((2 as i32)) as u32);
                                {
                                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d Receiving egress low lat ioctl again\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2552 as i32)) };
}
 };
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Receiving egress low lat ioctl again\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2552 as i32));
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Receiving egress low lat ioctl again\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2552 as i32));
                                        }
                                    }
                                }
                                break '__kf_loop_3;
                            }
                        }
                    }
                    if ((((((*(ipa3_ctx)).rmnet_ctl_enable) as i32)) != 0) && (((((*((((&raw mut (egress_param))) as *mut rmnet_egress_param)).wrapping_offset((i) as isize))).pipe_setup_status) == ((((2 as i32)) as u32))))) {
                        continue '__kf_loop_1;
                    }
                    ((*((((&raw mut (egress_pipe_status))) as *mut rmnet_ipa_pipe_setup_status)).wrapping_offset((i) as isize))).ep_type = (1 as i32);
                    rmnet_config = ((1 as i32)) != 0;
                    rc = ipa3_setup_apps_low_lat_prod_pipe(rmnet_config, (((((((&raw mut (egress_param))) as *mut rmnet_egress_param)).wrapping_offset((i) as isize))) as *mut rmnet_egress_param));
                    if (rc) != 0 {
                        {
                            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d failed to setup egress low lat endpoint\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2567 as i32)) };
}
 };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d failed to setup egress low lat endpoint\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2567 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d failed to setup egress low lat endpoint\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2567 as i32));
                                }
                            }
                        }
                        ((*((((&raw mut (egress_pipe_status))) as *mut rmnet_ipa_pipe_setup_status)).wrapping_offset((i) as isize))).status = (1 as i32);
                        continue '__kf_loop_1;
                    }
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Egress LOW LAT CTRL pipe setup successfully\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2571 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Egress LOW LAT CTRL pipe setup successfully\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2571 as i32));
                            }
                        }
                    }
                    ((*((((&raw mut (egress_param))) as *mut rmnet_egress_param)).wrapping_offset((i) as isize))).pipe_setup_status = (0 as u32);
                    ((*((((&raw mut (egress_pipe_status))) as *mut rmnet_ipa_pipe_setup_status)).wrapping_offset((i) as isize))).status = (2 as i32);
                } else {
                    if ((((*((((&raw mut (egress_param))) as *mut rmnet_egress_param)).wrapping_offset((i) as isize))).egress_ep_type) == ((((2 as i32)) as u32))) {
                        {
                            j = (0 as i32);
                            let mut __kf_first_4: bool = true;
                            '__kf_loop_4: loop {
                                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((j) < ((3 as i32)))) { break '__kf_loop_4; }
                                if ((((((*((((&raw mut (egress_pipe_status))) as *mut rmnet_ipa_pipe_setup_status)).wrapping_offset((j) as isize))).ep_type) == ((2 as i32)))) && (((((*((((&raw mut (egress_pipe_status))) as *mut rmnet_ipa_pipe_setup_status)).wrapping_offset((j) as isize))).status) == ((2 as i32))))) {
                                    ((*((((&raw mut (egress_param))) as *mut rmnet_egress_param)).wrapping_offset((i) as isize))).pipe_setup_status = (((2 as i32)) as u32);
                                    {
                                        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d Receiving egress low lat data ioctl again\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2584 as i32)) };
}
 };
                                        {
                                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Receiving egress low lat data ioctl again\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2584 as i32));
                                            }
                                        }
                                        {
                                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Receiving egress low lat data ioctl again\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2584 as i32));
                                            }
                                        }
                                    }
                                    break '__kf_loop_4;
                                }
                            }
                        }
                        if ((((((*(ipa3_ctx)).rmnet_ll_enable) as i32)) != 0) && (((((*((((&raw mut (egress_param))) as *mut rmnet_egress_param)).wrapping_offset((i) as isize))).pipe_setup_status) == ((((2 as i32)) as u32))))) {
                            continue '__kf_loop_1;
                        }
                        ((*((((&raw mut (egress_pipe_status))) as *mut rmnet_ipa_pipe_setup_status)).wrapping_offset((i) as isize))).ep_type = (2 as i32);
                        rc = ipa3_setup_apps_low_lat_data_prod_pipe((((((((&raw mut (egress_param))) as *mut rmnet_egress_param)).wrapping_offset((i) as isize))) as *mut rmnet_egress_param), dev);
                        if (rc) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa-wan %s:%d failed to setup egress low lat data endpoint\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2598 as i32)) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d failed to setup egress low lat data endpoint\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2598 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d failed to setup egress low lat data endpoint\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2598 as i32));
                                    }
                                }
                            }
                            ((*((((&raw mut (egress_pipe_status))) as *mut rmnet_ipa_pipe_setup_status)).wrapping_offset((i) as isize))).status = (1 as i32);
                            continue '__kf_loop_1;
                        }
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Egress LOW LAT DATA pipe setup successfully\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2602 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Egress LOW LAT DATA pipe setup successfully\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2602 as i32));
                                }
                            }
                        }
                        ((*((((&raw mut (egress_param))) as *mut rmnet_egress_param)).wrapping_offset((i) as isize))).pipe_setup_status = (0 as u32);
                        ((*((((&raw mut (egress_pipe_status))) as *mut rmnet_ipa_pipe_setup_status)).wrapping_offset((i) as isize))).status = (2 as i32);
                    } else {
                        {
                            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d Egress ep type not defined\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2607 as i32)) };
}
 };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Egress ep type not defined\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2607 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Egress ep type not defined\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2607 as i32));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (copy_to_user({ (1 as i32);
(((egress_ioctl_v2_data).egress_param_ptr) as *mut core::ffi::c_void) }, (((((&raw mut (egress_param))) as *mut [rmnet_egress_param; 3])) as *const core::ffi::c_void), (((32u64)).wrapping_mul((((egress_ioctl_v2_data).number_of_eps) as u64))))) != 0 {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d Egress copy to user failed\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2614 as i32)) };
}
 };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Egress copy to user failed\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2614 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Egress copy to user failed\n\0".as_ptr()) as *const u8), ((b"handle3_egress_format_v2\0".as_ptr()) as *const u8), (2614 as i32));
                }
            }
        }
        mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).pipe_handle_guard)) as *mut mutex));
        return ((14 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).pipe_handle_guard)) as *mut mutex));
    (*(rmnet_ipa3_ctx)).egress_set = ((1 as i32)) != 0;
    return (0 as i32);
}

// source line 2642
unsafe extern "C" fn ipa3_wwan_ioctl(mut dev: *mut net_device, mut ifr: *mut ifreq, mut data: *mut core::ffi::c_void, mut cmd: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut mru: i32 = (1000 as i32);
    let mut epid: i32 = (1 as i32);
    let mut mux_index: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut epid_ll: i32 = (5 as i32);
    let mut msg_meta: ipa_msg_meta = core::mem::zeroed::<ipa_msg_meta>();
    let mut wan_msg: *mut ipa_wan_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wan_msg);
    let mut ext_ioctl_data: rmnet_ioctl_extended_s = core::mem::zeroed::<rmnet_ioctl_extended_s>();
    let mut ext_ioctl_v2_data: rmnet_ioctl_extended_s_v2 = core::mem::zeroed::<rmnet_ioctl_extended_s_v2>();
    let mut ioctl_data: rmnet_ioctl_data_s = core::mem::zeroed::<rmnet_ioctl_data_s>();
    let mut mux_channel: *mut ipa3_rmnet_mux_val = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rmnet_mux_val);
    let mut rmnet_index: i32 = 0 as i32;
    let mut mux_id: u32 = 0 as u32;
    let mut v_name: *mut i8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i8);
    let mut mux_mutex_ptr: *mut mutex = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex);
    let mut wan_ep: i32 = 0 as i32;
    let mut rmnet_ll_ep: i32 = 0 as i32;
    let mut tcp_en: bool = ((0 as i32)) != 0;
    let mut udp_en: bool = ((0 as i32)) != 0;
    let mut mtu_v4_set: bool = ((0 as i32)) != 0;
    let mut mtu_v6_set: bool = ((0 as i32)) != 0;
    let mut iptype: u32 = 0 as u32;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d rmnet_ipa got ioctl number 0x%08x\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2662 as i32), cmd);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d rmnet_ipa got ioctl number 0x%08x\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2662 as i32), cmd);
            }
        }
    }
    match ((cmd) as i128) {
        35313 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        35314 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        35315 => '__kf_sw_1: {
            ((ioctl_data).u).operation_mode = (((2 as i32)) as u32);
            if (copy_to_user(((*(ifr)).ifr_ifru).ifru_data, (((((&raw mut (ioctl_data))) as *mut rmnet_ioctl_data_s)) as *const core::ffi::c_void), (4u64))) != 0 {
                rc = ((14 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        35316 => '__kf_sw_1: {
            return ((22 as i32)).wrapping_neg();
        },
        35317 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        35318 => '__kf_sw_1: {
            ((ioctl_data).u).operation_mode = (0 as u32);
            if (copy_to_user(((*(ifr)).ifr_ifru).ifru_data, (((((&raw mut (ioctl_data))) as *mut rmnet_ioctl_data_s)) as *const core::ffi::c_void), (4u64))) != 0 {
                rc = ((14 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        35319 => '__kf_sw_1: {
            ((ioctl_data).u).operation_mode = (((2 as i32)) as u32);
            if (copy_to_user(((*(ifr)).ifr_ifru).ifru_data, (((((&raw mut (ioctl_data))) as *mut rmnet_ioctl_data_s)) as *const core::ffi::c_void), (4u64))) != 0 {
                rc = ((14 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        35320 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        35321 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        35322 => '__kf_sw_1: {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d RMNET_IOCTL_FLOW_ENABLE not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2705 as i32)) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d RMNET_IOCTL_FLOW_ENABLE not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2705 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d RMNET_IOCTL_FLOW_ENABLE not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2705 as i32));
                    }
                }
            }
            rc = ((14 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
        35323 => '__kf_sw_1: {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d RMNET_IOCTL_FLOW_DISABLE not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2710 as i32)) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d RMNET_IOCTL_FLOW_DISABLE not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2710 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d RMNET_IOCTL_FLOW_DISABLE not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2710 as i32));
                    }
                }
            }
            rc = ((14 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
        35324 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        35325 => '__kf_sw_1: {
            if (!(ns_capable((*(dev_net(((dev) as *const net_device)))).user_ns, (12 as i32)))) {
                return ((1 as i32)).wrapping_neg();
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d get ioctl: RMNET_IOCTL_EXTENDED\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2721 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d get ioctl: RMNET_IOCTL_EXTENDED\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2721 as i32));
                    }
                }
            }
            if (copy_from_user((((((&raw mut (ext_ioctl_data))) as *mut rmnet_ioctl_extended_s)) as *mut core::ffi::c_void), ((((((*(ifr)).ifr_ifru).ifru_data) as *mut u8)) as *const core::ffi::c_void), (24u64))) != 0 {
                {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d failed to copy extended ioctl data\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2725 as i32)) };
}
 };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d failed to copy extended ioctl data\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2725 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d failed to copy extended ioctl data\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2725 as i32));
                        }
                    }
                }
                rc = ((14 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            match (((ext_ioctl_data).extended_ioctl) as i128) {
                0 => '__kf_sw_2: {
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d get RMNET_IOCTL_GET_SUPPORTED_FEATURES\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2732 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d get RMNET_IOCTL_GET_SUPPORTED_FEATURES\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2732 as i32));
                            }
                        }
                    }
                    ((ext_ioctl_data).u).data = (((7 as i32)) as u32);
                    if (copy_to_user(((((((*(ifr)).ifr_ifru).ifru_data) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (ext_ioctl_data))) as *mut rmnet_ioctl_extended_s)) as *const core::ffi::c_void), (24u64))) != 0 {
                        rc = ((14 as i32)).wrapping_neg();
                    }
                    break '__kf_sw_2;
                },
                1 => '__kf_sw_2: {
                    mru = ((((ext_ioctl_data).u).data) as i32);
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d get MRU size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2746 as i32), ((ext_ioctl_data).u).data);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d get MRU size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2746 as i32), ((ext_ioctl_data).u).data);
                            }
                        }
                    }
                    break '__kf_sw_2;
                },
                2 => '__kf_sw_2: {
                    ((ext_ioctl_data).u).data = ((mru) as u32);
                    if (copy_to_user(((((((*(ifr)).ifr_ifru).ifru_data) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (ext_ioctl_data))) as *mut rmnet_ioctl_extended_s)) as *const core::ffi::c_void), (24u64))) != 0 {
                        rc = ((14 as i32)).wrapping_neg();
                    }
                    break '__kf_sw_2;
                },
                23 => '__kf_sw_2: {
                    ((ext_ioctl_data).u).data = (((ipa3_rmnet_res).ipa_advertise_sg_support) as u32);
                    if (copy_to_user(((((((*(ifr)).ifr_ifru).ifru_data) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (ext_ioctl_data))) as *mut rmnet_ioctl_extended_s)) as *const core::ffi::c_void), (24u64))) != 0 {
                        rc = ((14 as i32)).wrapping_neg();
                    }
                    break '__kf_sw_2;
                },
                3 => '__kf_sw_2: {
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d get ioctl: RMNET_IOCTL_GET_EPID\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2767 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d get ioctl: RMNET_IOCTL_GET_EPID\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2767 as i32));
                            }
                        }
                    }
                    ((ext_ioctl_data).u).data = ((epid) as u32);
                    if (copy_to_user(((((((*(ifr)).ifr_ifru).ifru_data) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (ext_ioctl_data))) as *mut rmnet_ioctl_extended_s)) as *const core::ffi::c_void), (24u64))) != 0 {
                        rc = ((14 as i32)).wrapping_neg();
                    }
                    if (copy_from_user((((((&raw mut (ext_ioctl_data))) as *mut rmnet_ioctl_extended_s)) as *mut core::ffi::c_void), ((((((*(ifr)).ifr_ifru).ifru_data) as *mut u8)) as *const core::ffi::c_void), (24u64))) != 0 {
                        {
                            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d copy extended ioctl data failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2776 as i32)) };
}
 };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d copy extended ioctl data failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2776 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d copy extended ioctl data failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2776 as i32));
                                }
                            }
                        }
                        rc = ((14 as i32)).wrapping_neg();
                        break '__kf_sw_2;
                    }
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d RMNET_IOCTL_GET_EPID return %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2781 as i32), ((ext_ioctl_data).u).data);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d RMNET_IOCTL_GET_EPID return %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2781 as i32), ((ext_ioctl_data).u).data);
                            }
                        }
                    }
                    break '__kf_sw_2;
                },
                16 => '__kf_sw_2: {
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d get ioctl: RMNET_IOCTL_GET_EP_PAIR\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2785 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d get ioctl: RMNET_IOCTL_GET_EP_PAIR\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2785 as i32));
                            }
                        }
                    }
                    wan_ep = ipa_get_ep_mapping((((35 as i32)) as u32));
                    if ((wan_ep) == (((1 as i32)).wrapping_neg())) {
                        {
                            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d Embedded datapath not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2788 as i32)) };
}
 };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Embedded datapath not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2788 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Embedded datapath not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2788 as i32));
                                }
                            }
                        }
                        rc = ((14 as i32)).wrapping_neg();
                        break '__kf_sw_2;
                    }
                    (((ext_ioctl_data).u).ipa_ep_pair).producer_pipe_num = ((wan_ep) as u32);
                    wan_ep = ipa_get_ep_mapping((((34 as i32)) as u32));
                    if ((wan_ep) == (((1 as i32)).wrapping_neg())) {
                        {
                            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d Embedded datapath not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2797 as i32)) };
}
 };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Embedded datapath not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2797 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Embedded datapath not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2797 as i32));
                                }
                            }
                        }
                        rc = ((14 as i32)).wrapping_neg();
                        break '__kf_sw_2;
                    }
                    (((ext_ioctl_data).u).ipa_ep_pair).consumer_pipe_num = ((wan_ep) as u32);
                    if (copy_to_user(((((((*(ifr)).ifr_ifru).ifru_data) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (ext_ioctl_data))) as *mut rmnet_ioctl_extended_s)) as *const core::ffi::c_void), (24u64))) != 0 {
                        rc = ((14 as i32)).wrapping_neg();
                    }
                    if (copy_from_user((((((&raw mut (ext_ioctl_data))) as *mut rmnet_ioctl_extended_s)) as *mut core::ffi::c_void), ((((((*(ifr)).ifr_ifru).ifru_data) as *mut u8)) as *const core::ffi::c_void), (24u64))) != 0 {
                        {
                            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d copy extended ioctl data failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2810 as i32)) };
}
 };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d copy extended ioctl data failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2810 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d copy extended ioctl data failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2810 as i32));
                                }
                            }
                        }
                        rc = ((14 as i32)).wrapping_neg();
                        break '__kf_sw_2;
                    }
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d RMNET_IOCTL_GET_EP_PAIR c: %d p: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2816 as i32), (((ext_ioctl_data).u).ipa_ep_pair).consumer_pipe_num, (((ext_ioctl_data).u).ipa_ep_pair).producer_pipe_num);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d RMNET_IOCTL_GET_EP_PAIR c: %d p: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2816 as i32), (((ext_ioctl_data).u).ipa_ep_pair).consumer_pipe_num, (((ext_ioctl_data).u).ipa_ep_pair).producer_pipe_num);
                            }
                        }
                    }
                    break '__kf_sw_2;
                },
                33 => '__kf_sw_2: {
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d get ioctl: RMNET_IOCTL_GET_EPID_LL\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2820 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d get ioctl: RMNET_IOCTL_GET_EPID_LL\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2820 as i32));
                            }
                        }
                    }
                    ((ext_ioctl_data).u).data = ((epid_ll) as u32);
                    if (copy_to_user(((((((*(ifr)).ifr_ifru).ifru_data) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (ext_ioctl_data))) as *mut rmnet_ioctl_extended_s)) as *const core::ffi::c_void), (24u64))) != 0 {
                        rc = ((14 as i32)).wrapping_neg();
                    }
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d RMNET_IOCTL_GET_EPID_LL return %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2827 as i32), ((ext_ioctl_data).u).data);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d RMNET_IOCTL_GET_EPID_LL return %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2827 as i32), ((ext_ioctl_data).u).data);
                            }
                        }
                    }
                    break '__kf_sw_2;
                },
                34 => '__kf_sw_2: {
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d get ioctl: RMNET_IOCTL_GET_EP_PAIR_LL\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2831 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d get ioctl: RMNET_IOCTL_GET_EP_PAIR_LL\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2831 as i32));
                            }
                        }
                    }
                    rmnet_ll_ep = ipa_get_ep_mapping((((121 as i32)) as u32));
                    if ((rmnet_ll_ep) == (((1 as i32)).wrapping_neg())) {
                        {
                            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d Embedded datapath not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2835 as i32)) };
}
 };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Embedded datapath not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2835 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Embedded datapath not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2835 as i32));
                                }
                            }
                        }
                        rc = ((14 as i32)).wrapping_neg();
                        break '__kf_sw_2;
                    }
                    (((ext_ioctl_data).u).ipa_ep_pair).producer_pipe_num = ((rmnet_ll_ep) as u32);
                    rmnet_ll_ep = ipa_get_ep_mapping((((120 as i32)) as u32));
                    if ((rmnet_ll_ep) == (((1 as i32)).wrapping_neg())) {
                        {
                            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d Embedded datapath not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2845 as i32)) };
}
 };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Embedded datapath not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2845 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Embedded datapath not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2845 as i32));
                                }
                            }
                        }
                        rc = ((14 as i32)).wrapping_neg();
                        break '__kf_sw_2;
                    }
                    (((ext_ioctl_data).u).ipa_ep_pair).consumer_pipe_num = ((rmnet_ll_ep) as u32);
                    if (copy_to_user(((((((*(ifr)).ifr_ifru).ifru_data) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (ext_ioctl_data))) as *mut rmnet_ioctl_extended_s)) as *const core::ffi::c_void), (24u64))) != 0 {
                        rc = ((14 as i32)).wrapping_neg();
                    }
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d RMNET_IOCTL_GET_EP_PAIR_LL c: %d p: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2857 as i32), (((ext_ioctl_data).u).ipa_ep_pair).consumer_pipe_num, (((ext_ioctl_data).u).ipa_ep_pair).producer_pipe_num);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d RMNET_IOCTL_GET_EP_PAIR_LL c: %d p: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2857 as i32), (((ext_ioctl_data).u).ipa_ep_pair).consumer_pipe_num, (((ext_ioctl_data).u).ipa_ep_pair).producer_pipe_num);
                            }
                        }
                    }
                    break '__kf_sw_2;
                },
                4 => '__kf_sw_2: {
                    if (((if ((!(rmnet_ipa3_ctx).is_null()) && (!((*(rmnet_ipa3_ctx)).wwan_priv).is_null())) { (*((*(rmnet_ipa3_ctx)).wwan_priv)).net } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device) })) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device))) {
                        memcpy((((((&raw mut ((ext_ioctl_data).u).if_name)) as *mut [i8; 16])) as *mut core::ffi::c_void), (((((&raw mut (*((if ((!(rmnet_ipa3_ctx).is_null()) && (!((*(rmnet_ipa3_ctx)).wwan_priv).is_null())) { (*((*(rmnet_ipa3_ctx)).wwan_priv)).net } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device) }))).name)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u64));
                        (*((((&raw mut ((ext_ioctl_data).u).if_name)) as *mut i8)).wrapping_offset(((15 as i32)) as isize)) = (0 as i8);
                        if (copy_to_user(((*(ifr)).ifr_ifru).ifru_data, (((((&raw mut (ext_ioctl_data))) as *mut rmnet_ioctl_extended_s)) as *const core::ffi::c_void), (24u64))) != 0 {
                            rc = ((14 as i32)).wrapping_neg();
                        }
                    } else {
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPA_NETDEV is NULL\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2870 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPA_NETDEV is NULL\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2870 as i32));
                                }
                            }
                        }
                        rc = ((14 as i32)).wrapping_neg();
                    }
                    break '__kf_sw_2;
                },
                5 => '__kf_sw_2: {
                    mux_id = (((ext_ioctl_data).u).rmnet_mux_val).mux_id;
                    mux_index = ipa3_find_mux_channel_index((((ext_ioctl_data).u).rmnet_mux_val).mux_id);
                    if ((mux_index) < ((15 as i32))) {
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d already setup mux(%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2880 as i32), mux_id);
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d already setup mux(%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2880 as i32), mux_id);
                                }
                            }
                        }
                        return rc;
                    }
                    mutex_lock((((&raw mut (*(rmnet_ipa3_ctx)).add_mux_channel_lock)) as *mut mutex));
                    if (((*(rmnet_ipa3_ctx)).rmnet_index) >= ((15 as i32))) {
                        {
                            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d Exceed mux_channel limit(%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2887 as i32), (*(rmnet_ipa3_ctx)).rmnet_index) };
}
 };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Exceed mux_channel limit(%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2887 as i32), (*(rmnet_ipa3_ctx)).rmnet_index);
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Exceed mux_channel limit(%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2887 as i32), (*(rmnet_ipa3_ctx)).rmnet_index);
                                }
                            }
                        }
                        mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).add_mux_channel_lock)) as *mut mutex));
                        return ((14 as i32)).wrapping_neg();
                    }
                    (*((((&raw mut (((ext_ioctl_data).u).rmnet_mux_val).vchannel_name)) as *mut i8)).wrapping_offset(((15 as i32)) as isize)) = (0 as i8);
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ADD_MUX_CHANNEL(%d, name: %s)\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2896 as i32), (((ext_ioctl_data).u).rmnet_mux_val).mux_id, (((&raw mut (((ext_ioctl_data).u).rmnet_mux_val).vchannel_name)) as *mut i8));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ADD_MUX_CHANNEL(%d, name: %s)\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2896 as i32), (((ext_ioctl_data).u).rmnet_mux_val).mux_id, (((&raw mut (((ext_ioctl_data).u).rmnet_mux_val).vchannel_name)) as *mut i8));
                            }
                        }
                    }
                    mux_channel = (((&raw mut (*(rmnet_ipa3_ctx)).mux_channel)) as *mut ipa3_rmnet_mux_val);
                    rmnet_index = (*(rmnet_ipa3_ctx)).rmnet_index;
                    ((*(mux_channel).wrapping_offset((rmnet_index) as isize))).mux_id = (((ext_ioctl_data).u).rmnet_mux_val).mux_id;
                    memcpy((((((&raw mut ((*(mux_channel).wrapping_offset((rmnet_index) as isize))).vchannel_name)) as *mut i8)) as *mut core::ffi::c_void), (((((&raw mut (((ext_ioctl_data).u).rmnet_mux_val).vchannel_name)) as *mut i8)) as *const core::ffi::c_void), (16u64));
                    (*((((&raw mut ((*(mux_channel).wrapping_offset((rmnet_index) as isize))).vchannel_name)) as *mut i8)).wrapping_offset(((15 as i32)) as isize)) = (0 as i8);
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d cashe device[%s:%d] in IPA_wan[%d]\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2913 as i32), (((&raw mut ((*(mux_channel).wrapping_offset((rmnet_index) as isize))).vchannel_name)) as *mut i8), ((*(mux_channel).wrapping_offset((rmnet_index) as isize))).mux_id, rmnet_index);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d cashe device[%s:%d] in IPA_wan[%d]\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2913 as i32), (((&raw mut ((*(mux_channel).wrapping_offset((rmnet_index) as isize))).vchannel_name)) as *mut i8), ((*(mux_channel).wrapping_offset((rmnet_index) as isize))).mux_id, rmnet_index);
                            }
                        }
                    }
                    v_name = (((&raw mut (((ext_ioctl_data).u).rmnet_mux_val).vchannel_name)) as *mut i8);
                    if (((((*(rmnet_ipa3_ctx)).num_q6_rules) != ((0 as i32)))) || (((((*(rmnet_ipa3_ctx)).ipa_config_is_apq) as i32)) != 0)) {
                        mux_mutex_ptr = (((&raw mut (*(rmnet_ipa3_ctx)).add_mux_channel_lock)) as *mut mutex);
                        {
                            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d dev(%s) register to IPA\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2922 as i32), v_name) };
}
 };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d dev(%s) register to IPA\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2922 as i32), v_name);
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d dev(%s) register to IPA\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2922 as i32), v_name);
                                }
                            }
                        }
                        rc = ipa3_wwan_register_to_ipa((*(rmnet_ipa3_ctx)).rmnet_index);
                        if ((rc) < ((0 as i32))) {
                            {
                                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d device %s reg IPA failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2927 as i32), v_name) };
}
 };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d device %s reg IPA failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2927 as i32), v_name);
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d device %s reg IPA failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2927 as i32), v_name);
                                    }
                                }
                            }
                            mutex_unlock(mux_mutex_ptr);
                            return ((19 as i32)).wrapping_neg();
                        }
                        ((*(mux_channel).wrapping_offset((rmnet_index) as isize))).mux_channel_set = ((1 as i32)) != 0;
                        ((*(mux_channel).wrapping_offset((rmnet_index) as isize))).ul_flt_reg = ((1 as i32)) != 0;
                    } else {
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d dev(%s) haven't registered to IPA\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2937 as i32), v_name);
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d dev(%s) haven't registered to IPA\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2937 as i32), v_name);
                                }
                            }
                        }
                        ((*(mux_channel).wrapping_offset((rmnet_index) as isize))).mux_channel_set = ((1 as i32)) != 0;
                        ((*(mux_channel).wrapping_offset((rmnet_index) as isize))).ul_flt_reg = ((0 as i32)) != 0;
                    }
                    { let __lp = ((&raw mut (*(rmnet_ipa3_ctx)).rmnet_index)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).add_mux_channel_lock)) as *mut mutex));
                    break '__kf_sw_2;
                },
                6 => '__kf_sw_2: {
                    rc = handle3_egress_format(dev, (((&raw mut (ext_ioctl_data))) as *mut rmnet_ioctl_extended_s));
                    break '__kf_sw_2;
                },
                7 => '__kf_sw_2: {
                    rc = handle3_ingress_format(dev, (((&raw mut (ext_ioctl_data))) as *mut rmnet_ioctl_extended_s));
                    break '__kf_sw_2;
                },
                21 => '__kf_sw_2: {
                    wan_msg = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((88u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((88u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_wan_msg);
                    if (!(!(wan_msg).is_null())) {
                        return ((12 as i32)).wrapping_neg();
                    }
                    (*((((&raw mut ((ext_ioctl_data).u).if_name)) as *mut i8)).wrapping_offset(((15 as i32)) as isize)) = (0 as i8);
                    len = (((16u64)) as i32);
                    sized_strscpy((((&raw mut (*(wan_msg)).upstream_ifname)) as *mut u8), (((((&raw mut ((ext_ioctl_data).u).if_name)) as *mut i8)) as *const u8), ((len) as u64));
                    (*((((&raw mut (*(wan_msg)).upstream_ifname)) as *mut u8)).wrapping_offset((((len).wrapping_sub((1 as i32)))) as isize)) = (0 as u8);
                    memset((((((&raw mut (msg_meta))) as *mut ipa_msg_meta)) as *mut core::ffi::c_void), (0 as i32), (4u64));
                    (msg_meta).msg_type = (((18 as i32)) as u8);
                    (msg_meta).msg_len = (((88u64)) as u16);
                    rc = ipa_send_msg((((&raw mut (msg_meta))) as *mut ipa_msg_meta), ((wan_msg) as *mut core::ffi::c_void), Some(ipa3_wwan_msg_free_cb));
                    if (rc) != 0 {
                        {
                            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d Failed to send XLAT_CONNECT msg\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2971 as i32)) };
}
 };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Failed to send XLAT_CONNECT msg\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2971 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Failed to send XLAT_CONNECT msg\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (2971 as i32));
                                }
                            }
                        }
                        kfree(((wan_msg) as *const core::ffi::c_void));
                    }
                    break '__kf_sw_2;
                },
                9 => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
                8 => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
                11 => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
                10 => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
                12 => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
                13 => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
                14 => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
                15 => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
                24 => '__kf_sw_2: {
                    if ((((((ext_ioctl_data).u).offload_params).flags) & ((((1 as i32)) as u32)))) != 0 {
                        tcp_en = ((1 as i32)) != 0;
                    }
                    if ((((((ext_ioctl_data).u).offload_params).flags) & ((((2 as i32)) as u32)))) != 0 {
                        udp_en = ((1 as i32)) != 0;
                    }
                    rc = rmnet_ipa_send_coalesce_notification((((ext_ioctl_data).u).offload_params).mux_id, (((((tcp_en) as i32)) != 0) || ((((udp_en) as i32)) != 0)), tcp_en, udp_en);
                    break '__kf_sw_2;
                },
                20 => '__kf_sw_2: {
                    mutex_lock((((&raw mut ((*(rmnet_ipa3_ctx)).clock_vote).mutex)) as *mut mutex));
                    if (((ext_ioctl_data).u).data) != 0 {
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ioctl: unvote IPA clock\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3016 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ioctl: unvote IPA clock\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3016 as i32));
                                }
                            }
                        }
                        if (atomic_read((((((&raw mut ((*(rmnet_ipa3_ctx)).clock_vote).cnt)) as *mut atomic_t)) as *const atomic_t))) != 0 {
                            atomic_dec((((&raw mut ((*(rmnet_ipa3_ctx)).clock_vote).cnt)) as *mut atomic_t));
                            {
                                let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
                                (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/rmnet_ipa.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/rmnet_ipa.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/rmnet_ipa.c\0".as_ptr()) as *mut u8) });
                                (log_info).line = (3019 as i32);
                                (log_info).r#type = (((3 as i32)) as u32);
                                (log_info).id_string = ((b"NETMGR\0".as_ptr()) as *const u8);
                                ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                            }
                        }
                    } else {
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ioctl: vote IPA clock\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3023 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ioctl: vote IPA clock\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3023 as i32));
                                }
                            }
                        }
                        if ((((atomic_read((((((&raw mut ((*(rmnet_ipa3_ctx)).clock_vote).cnt)) as *mut atomic_t)) as *const atomic_t))).wrapping_add((1 as i32)))) <= ((500 as i32))) {
                            {
                                let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
                                (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/rmnet_ipa.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/rmnet_ipa.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/rmnet_ipa.c\0".as_ptr()) as *mut u8) });
                                (log_info).line = (3026 as i32);
                                (log_info).r#type = (((3 as i32)) as u32);
                                (log_info).id_string = ((b"NETMGR\0".as_ptr()) as *const u8);
                                ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                            }
                            atomic_inc((((&raw mut ((*(rmnet_ipa3_ctx)).clock_vote).cnt)) as *mut atomic_t));
                        }
                    }
                    mutex_unlock((((&raw mut ((*(rmnet_ipa3_ctx)).clock_vote).mutex)) as *mut mutex));
                    break '__kf_sw_2;
                },
                25 => '__kf_sw_2: {
                    mux_channel = (((&raw mut (*(rmnet_ipa3_ctx)).mux_channel)) as *mut ipa3_rmnet_mux_val);
                    (*((((&raw mut (((ext_ioctl_data).u).mtu_params).if_name)) as *mut i8)).wrapping_offset(((15 as i32)) as isize)) = (0 as i8);
                    rmnet_index = find_vchannel_name_index((((((&raw mut (((ext_ioctl_data).u).mtu_params).if_name)) as *mut i8)) as *const u8));
                    if ((rmnet_index) == ((15 as i32))) {
                        {
                            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d %s is an invalid iface name\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3042 as i32), (((&raw mut (((ext_ioctl_data).u).mtu_params).if_name)) as *mut i8)) };
}
 };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d %s is an invalid iface name\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3042 as i32), (((&raw mut (((ext_ioctl_data).u).mtu_params).if_name)) as *mut i8));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d %s is an invalid iface name\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3042 as i32), (((&raw mut (((ext_ioctl_data).u).mtu_params).if_name)) as *mut i8));
                                }
                            }
                        }
                        return ((19 as i32)).wrapping_neg();
                    }
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d getting v4 MTU = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3046 as i32), ((((*(mux_channel).wrapping_offset((rmnet_index) as isize))).mtu_v4) as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d getting v4 MTU = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3046 as i32), ((((*(mux_channel).wrapping_offset((rmnet_index) as isize))).mtu_v4) as i32));
                            }
                        }
                    }
                    (((ext_ioctl_data).u).mtu_params).mtu_v4 = ((*(mux_channel).wrapping_offset((rmnet_index) as isize))).mtu_v4;
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d getting v6 MTU = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3050 as i32), ((((*(mux_channel).wrapping_offset((rmnet_index) as isize))).mtu_v6) as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d getting v6 MTU = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3050 as i32), ((((*(mux_channel).wrapping_offset((rmnet_index) as isize))).mtu_v6) as i32));
                            }
                        }
                    }
                    (((ext_ioctl_data).u).mtu_params).mtu_v6 = ((*(mux_channel).wrapping_offset((rmnet_index) as isize))).mtu_v6;
                    break '__kf_sw_2;
                },
                32 => '__kf_sw_2: {
                    mux_channel = (((&raw mut (*(rmnet_ipa3_ctx)).mux_channel)) as *mut ipa3_rmnet_mux_val);
                    (*((((&raw mut (((ext_ioctl_data).u).mtu_params).if_name)) as *mut i8)).wrapping_offset(((15 as i32)) as isize)) = (0 as i8);
                    rmnet_index = find_vchannel_name_index((((((&raw mut (((ext_ioctl_data).u).mtu_params).if_name)) as *mut i8)) as *const u8));
                    if ((rmnet_index) == ((15 as i32))) {
                        {
                            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d %s is an invalid iface name\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3064 as i32), (((&raw mut (((ext_ioctl_data).u).mtu_params).if_name)) as *mut i8)) };
}
 };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d %s is an invalid iface name\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3064 as i32), (((&raw mut (((ext_ioctl_data).u).mtu_params).if_name)) as *mut i8));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d %s is an invalid iface name\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3064 as i32), (((&raw mut (((ext_ioctl_data).u).mtu_params).if_name)) as *mut i8));
                                }
                            }
                        }
                        return ((19 as i32)).wrapping_neg();
                    }
                    if (((((((ext_ioctl_data).u).mtu_params).mtu_v4) as i32)) > ((0 as i32))) {
                        ((*(mux_channel).wrapping_offset((rmnet_index) as isize))).mtu_v4 = (((ext_ioctl_data).u).mtu_params).mtu_v4;
                        mtu_v4_set = ((1 as i32)) != 0;
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Set v4 MTU = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3073 as i32), ((((*(mux_channel).wrapping_offset((rmnet_index) as isize))).mtu_v4) as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Set v4 MTU = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3073 as i32), ((((*(mux_channel).wrapping_offset((rmnet_index) as isize))).mtu_v4) as i32));
                                }
                            }
                        }
                        iptype = (0 as u32);
                    }
                    if (((((((ext_ioctl_data).u).mtu_params).mtu_v6) as i32)) > ((0 as i32))) {
                        ((*(mux_channel).wrapping_offset((rmnet_index) as isize))).mtu_v6 = (((ext_ioctl_data).u).mtu_params).mtu_v6;
                        mtu_v6_set = ((1 as i32)) != 0;
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Set v6 MTU = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3081 as i32), ((((*(mux_channel).wrapping_offset((rmnet_index) as isize))).mtu_v6) as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Set v6 MTU = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3081 as i32), ((((*(mux_channel).wrapping_offset((rmnet_index) as isize))).mtu_v6) as i32));
                                }
                            }
                        }
                        iptype = (((1 as i32)) as u32);
                    }
                    if (((((mtu_v4_set) as i32)) != 0) && ((((mtu_v6_set) as i32)) != 0)) {
                        iptype = (((2 as i32)) as u32);
                    }
                    if (((((mtu_v4_set) as i32)) != 0) || ((((mtu_v6_set) as i32)) != 0)) {
                        rc = rmnet_ipa_send_set_mtu_notification((((((&raw mut (((ext_ioctl_data).u).mtu_params).if_name)) as *mut i8)) as *mut u8), ((*(mux_channel).wrapping_offset((rmnet_index) as isize))).mtu_v4, ((*(mux_channel).wrapping_offset((rmnet_index) as isize))).mtu_v6, iptype);
                    }
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    {
                        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d [%s] unsupported extended cmd[%d]\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3099 as i32), (((&raw mut (*(dev)).name)) as *mut u8), (ext_ioctl_data).extended_ioctl) };
}
 };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d [%s] unsupported extended cmd[%d]\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3099 as i32), (((&raw mut (*(dev)).name)) as *mut u8), (ext_ioctl_data).extended_ioctl);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d [%s] unsupported extended cmd[%d]\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3099 as i32), (((&raw mut (*(dev)).name)) as *mut u8), (ext_ioctl_data).extended_ioctl);
                            }
                        }
                    }
                    rc = ((22 as i32)).wrapping_neg();
                },
            }
            break '__kf_sw_1;
        },
        35326 => '__kf_sw_1: {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d RMNET_IOCTL_EXTENDED_V2 received\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3104 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d RMNET_IOCTL_EXTENDED_V2 received\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3104 as i32));
                    }
                }
            }
            if (copy_from_user((((((&raw mut (ext_ioctl_v2_data))) as *mut rmnet_ioctl_extended_s_v2)) as *mut core::ffi::c_void), ((((((*(ifr)).ifr_ifru).ifru_data) as *mut u8)) as *const core::ffi::c_void), (16u64))) != 0 {
                {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d failed to copy extended ioctl data\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3108 as i32)) };
}
 };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d failed to copy extended ioctl data\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3108 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d failed to copy extended ioctl data\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3108 as i32));
                        }
                    }
                }
                rc = ((14 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            match (((ext_ioctl_v2_data).extended_v2_ioctl_type) as i128) {
                0 => '__kf_sw_3: {
                    if (((((ext_ioctl_v2_data).ioctl_data_size) as u64)) != ((16u64))) {
                        {
                            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d Egress ioctl v2 format size mismatch\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3116 as i32)) };
}
 };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Egress ioctl v2 format size mismatch\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3116 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Egress ioctl v2 format size mismatch\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3116 as i32));
                                }
                            }
                        }
                        rc = ((14 as i32)).wrapping_neg();
                        break '__kf_sw_3;
                    }
                    rc = handle3_egress_format_v2(dev, (ext_ioctl_v2_data).ioctl_ptr);
                    break '__kf_sw_3;
                },
                1 => '__kf_sw_3: {
                    if (((((ext_ioctl_v2_data).ioctl_data_size) as u64)) != ((16u64))) {
                        {
                            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d ingress ioctl v2 format size mismatch\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3126 as i32)) };
}
 };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ingress ioctl v2 format size mismatch\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3126 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ingress ioctl v2 format size mismatch\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3126 as i32));
                                }
                            }
                        }
                        rc = ((14 as i32)).wrapping_neg();
                        break '__kf_sw_3;
                    }
                    rc = handle3_ingress_format_v2(dev, (ext_ioctl_v2_data).ioctl_ptr);
                    break '__kf_sw_3;
                },
                _ => '__kf_sw_3: {
                    {
                        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d %d is Unsupported extended ioctl v2\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3135 as i32), (ext_ioctl_v2_data).extended_v2_ioctl_type) };
}
 };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d %d is Unsupported extended ioctl v2\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3135 as i32), (ext_ioctl_v2_data).extended_v2_ioctl_type);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d %d is Unsupported extended ioctl v2\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3135 as i32), (ext_ioctl_v2_data).extended_v2_ioctl_type);
                            }
                        }
                    }
                    rc = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_3;
                },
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
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d [%s] unsupported cmd[%d]\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3142 as i32), (((&raw mut (*(dev)).name)) as *mut u8), cmd) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d [%s] unsupported cmd[%d]\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3142 as i32), (((&raw mut (*(dev)).name)) as *mut u8), cmd);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d [%s] unsupported cmd[%d]\0".as_ptr()) as *const u8), ((b"ipa3_wwan_ioctl\0".as_ptr()) as *const u8), (3142 as i32), (((&raw mut (*(dev)).name)) as *mut u8), cmd);
                    }
                }
            }
            rc = ((22 as i32)).wrapping_neg();
        },
    }
    return rc;
}

// source line 3172
unsafe extern "C" fn ipa3_wwan_setup(mut dev: *mut net_device) {
    (*(dev)).netdev_ops = (((&raw const (ipa3_wwan_ops_ip))) as *const net_device_ops);
    ether_setup(dev);
    (*(dev)).header_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *const header_ops);
    (*(dev)).r#type = (((519 as i32)) as u16);
    (*(dev)).hard_header_len = (0 as u16);
    (*(dev)).mtu = (((9216 as i32)) as u32);
    (*(dev)).addr_len = (0 as u8);
    { let __lp = ((&raw mut (*(dev)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((4098 as i32)))) as u32))); *__lp = __nv; __nv };
    (*(dev)).needed_headroom = (((8 as i32)) as u16);
    (*(dev)).needed_tailroom = (0 as u16);
    (*(dev)).watchdog_timeo = ((msecs_to_jiffies((((10000 as i32)) as u32))) as i32);
}

// source line 3196
unsafe extern "C" fn rmnet_ipa_send_coalesce_notification(mut qmap_id: u8, mut enable: bool, mut tcp: bool, mut udp: bool) -> i32 {
    let mut msg_meta: ipa_msg_meta = core::mem::zeroed::<ipa_msg_meta>();
    let mut coalesce_info: *mut ipa_coalesce_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_coalesce_info);
    let mut rc: i32 = 0 as i32;
    memset((((((&raw mut (msg_meta))) as *mut ipa_msg_meta)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    coalesce_info = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((3u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((3u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_coalesce_info);
    if (!(!(coalesce_info).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(coalesce_info)).qmap_id = qmap_id;
    (*(coalesce_info)).tcp_enable = ((tcp) as u8);
    (*(coalesce_info)).udp_enable = ((udp) as u8);
    (msg_meta).msg_len = (((3u64)) as u16);
    if enable {
        (msg_meta).msg_type = (((37 as i32)) as u8);
    } else {
        (msg_meta).msg_type = (((38 as i32)) as u8);
    }
    rc = ipa_send_msg((((&raw mut (msg_meta))) as *mut ipa_msg_meta), ((coalesce_info) as *mut core::ffi::c_void), Some(ipa3_wwan_msg_free_cb));
    if (rc) != 0 {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"rmnet_ipa_send_coalesce_notification\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d ipa_send_msg failed: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_send_coalesce_notification\0".as_ptr()) as *const u8), (3220 as i32), rc) };
}
 };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ipa_send_msg failed: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_send_coalesce_notification\0".as_ptr()) as *const u8), (3220 as i32), rc);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ipa_send_msg failed: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_send_coalesce_notification\0".as_ptr()) as *const u8), (3220 as i32), rc);
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d qmap-id(%d),enable(%d),tcp(%d),udp(%d)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_send_coalesce_notification\0".as_ptr()) as *const u8), (3224 as i32), ((qmap_id) as i32), ((enable) as i32), ((tcp) as i32), ((udp) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d qmap-id(%d),enable(%d),tcp(%d),udp(%d)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_send_coalesce_notification\0".as_ptr()) as *const u8), (3224 as i32), ((qmap_id) as i32), ((enable) as i32), ((tcp) as i32), ((udp) as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 3228
unsafe extern "C" fn rmnet_ipa_send_set_mtu_notification(mut if_name: *mut u8, mut mtu_v4: u16, mut mtu_v6: u16, mut ip: u32) -> i32 {
    let mut msg_meta: ipa_msg_meta = core::mem::zeroed::<ipa_msg_meta>();
    let mut mtu_info: *mut ipa_mtu_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_mtu_info);
    let mut rc: i32 = 0 as i32;
    memset((((((&raw mut (msg_meta))) as *mut ipa_msg_meta)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    mtu_info = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_mtu_info);
    if (!(!(mtu_info).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    sized_strscpy((((&raw mut (*(mtu_info)).if_name)) as *mut u8), ((if_name) as *const u8), (((32 as i32)) as u64));
    (*(mtu_info)).mtu_v4 = mtu_v4;
    (*(mtu_info)).mtu_v6 = mtu_v6;
    (*(mtu_info)).ip_type = ip;
    (msg_meta).msg_type = (((39 as i32)) as u8);
    (msg_meta).msg_len = (((40u64)) as u16);
    rc = ipa_send_msg((((&raw mut (msg_meta))) as *mut ipa_msg_meta), ((mtu_info) as *mut core::ffi::c_void), Some(ipa3_wwan_msg_free_cb));
    if (rc) != 0 {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d ipa_send_msg failed: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_send_set_mtu_notification\0".as_ptr()) as *const u8), (3249 as i32), rc) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ipa_send_msg failed: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_send_set_mtu_notification\0".as_ptr()) as *const u8), (3249 as i32), rc);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ipa_send_msg failed: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_send_set_mtu_notification\0".as_ptr()) as *const u8), (3249 as i32), rc);
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d sent new mtu_v4(%d)/mtu_v6(%d) with iptype(%d) for iface(%s) to IPACM\0".as_ptr()) as *const u8), ((b"rmnet_ipa_send_set_mtu_notification\0".as_ptr()) as *const u8), (3254 as i32), ((mtu_v4) as i32), ((mtu_v6) as i32), ip, if_name);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d sent new mtu_v4(%d)/mtu_v6(%d) with iptype(%d) for iface(%s) to IPACM\0".as_ptr()) as *const u8), ((b"rmnet_ipa_send_set_mtu_notification\0".as_ptr()) as *const u8), (3254 as i32), ((mtu_v4) as i32), ((mtu_v6) as i32), ip, if_name);
            }
        }
    }
    return (0 as i32);
}

// source line 3259
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_wwan_set_modem_state(mut state: *mut wan_ioctl_notify_wan_state) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut alert_msg: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    let mut wan_iface: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    let mut wan_state: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    let mut envp: [*mut u8; 4] = { let mut __init: [*mut u8; 4] = core::mem::zeroed();
__init[0] = (((&raw mut (alert_msg))) as *mut u8);
__init[1] = (((&raw mut (wan_iface))) as *mut u8);
__init[2] = (((&raw mut (wan_state))) as *mut u8);
__init[3] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
__init };
    let mut res: i32 = 0 as i32;
    if (!(!(state).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((*(state)).up) != 0 {
        ret = ipa_pm_activate_sync((*(rmnet_ipa3_ctx)).q6_teth_pm_hdl);
    } else {
        ret = ipa_pm_deactivate_sync((*(rmnet_ipa3_ctx)).q6_teth_pm_hdl);
    }
    if ((!((if ((!(rmnet_ipa3_ctx).is_null()) && (!((*(rmnet_ipa3_ctx)).wwan_priv).is_null())) { (*((*(rmnet_ipa3_ctx)).wwan_priv)).net } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device) })).is_null()) && (((((*((if ((!(rmnet_ipa3_ctx).is_null()) && (!((*(rmnet_ipa3_ctx)).wwan_priv).is_null())) { (*((*(rmnet_ipa3_ctx)).wwan_priv)).net } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device) }))).features) & ((36028797018963968 as u64)))) != 0)) {
        res = snprintf((((&raw mut (alert_msg))) as *mut u8), (((64 as i32)) as u64), ((b"ALERT_NAME=%s\0".as_ptr()) as *const u8), ((b"upstreamEvent\0".as_ptr()) as *mut u8));
        if ((((res) >= ((64 as i32)))) || (((res) < ((0 as i32))))) {
            {
                { {
}
_printk(((b"\x013ipa-wan %s:%d alert message invalid (%d)\0".as_ptr()) as *const u8), ((b"ipa3_wwan_set_modem_state\0".as_ptr()) as *const u8), (3283 as i32), res) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d alert message invalid (%d)\0".as_ptr()) as *const u8), ((b"ipa3_wwan_set_modem_state\0".as_ptr()) as *const u8), (3283 as i32), res);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d alert message invalid (%d)\0".as_ptr()) as *const u8), ((b"ipa3_wwan_set_modem_state\0".as_ptr()) as *const u8), (3283 as i32), res);
                    }
                }
            }
        } else {
            (*((((&raw mut (*(state)).upstreamIface)) as *mut u8)).wrapping_offset(((15 as i32)) as isize)) = (0 as u8);
            res = snprintf((((&raw mut (wan_iface))) as *mut u8), (((64 as i32)) as u64), ((b"UPSTREAM=%s\0".as_ptr()) as *const u8), (((&raw mut (*(state)).upstreamIface)) as *mut u8));
            if ((((res) >= ((64 as i32)))) || (((res) < ((0 as i32))))) {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d Iface name invalid (%d)\0".as_ptr()) as *const u8), ((b"ipa3_wwan_set_modem_state\0".as_ptr()) as *const u8), (3291 as i32), res) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Iface name invalid (%d)\0".as_ptr()) as *const u8), ((b"ipa3_wwan_set_modem_state\0".as_ptr()) as *const u8), (3291 as i32), res);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Iface name invalid (%d)\0".as_ptr()) as *const u8), ((b"ipa3_wwan_set_modem_state\0".as_ptr()) as *const u8), (3291 as i32), res);
                        }
                    }
                }
            } else {
                res = snprintf((((&raw mut (wan_state))) as *mut u8), (((64 as i32)) as u64), ((b"STATE=%s\0".as_ptr()) as *const u8), (if ((((*(state)).up) as i32)) != 0 { ((b"UP\0".as_ptr()) as *mut u8) } else { ((b"DOWN\0".as_ptr()) as *mut u8) }));
                if ((((res) >= ((64 as i32)))) || (((res) < ((0 as i32))))) {
                    {
                        { {
}
_printk(((b"\x013ipa-wan %s:%d Iface state invalid (%d)\0".as_ptr()) as *const u8), ((b"ipa3_wwan_set_modem_state\0".as_ptr()) as *const u8), (3300 as i32), res) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Iface state invalid (%d)\0".as_ptr()) as *const u8), ((b"ipa3_wwan_set_modem_state\0".as_ptr()) as *const u8), (3300 as i32), res);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Iface state invalid (%d)\0".as_ptr()) as *const u8), ((b"ipa3_wwan_set_modem_state\0".as_ptr()) as *const u8), (3300 as i32), res);
                            }
                        }
                    }
                } else {
                    {
                        { {
}
_printk(((b"\x013ipa-wan %s:%d nlmsg: <%s> <%s> <%s>\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_set_modem_state\0".as_ptr()) as *const u8), (3303 as i32), (((&raw mut (alert_msg))) as *mut u8), (((&raw mut (wan_iface))) as *mut u8), (((&raw mut (wan_state))) as *mut u8)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d nlmsg: <%s> <%s> <%s>\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_set_modem_state\0".as_ptr()) as *const u8), (3303 as i32), (((&raw mut (alert_msg))) as *mut u8), (((&raw mut (wan_iface))) as *mut u8), (((&raw mut (wan_state))) as *mut u8));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d nlmsg: <%s> <%s> <%s>\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_set_modem_state\0".as_ptr()) as *const u8), (3303 as i32), (((&raw mut (alert_msg))) as *mut u8), (((&raw mut (wan_iface))) as *mut u8), (((&raw mut (wan_state))) as *mut u8));
                            }
                        }
                    }
                    if !((if ((!(rmnet_ipa3_ctx).is_null()) && (!((*(rmnet_ipa3_ctx)).wwan_priv).is_null())) { (*((*(rmnet_ipa3_ctx)).wwan_priv)).net } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device) })).is_null() {
                        kobject_uevent_env((((&raw mut ((*((if ((!(rmnet_ipa3_ctx).is_null()) && (!((*(rmnet_ipa3_ctx)).wwan_priv).is_null())) { (*((*(rmnet_ipa3_ctx)).wwan_priv)).net } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device) }))).dev).kobj)) as *mut kobject), (((2 as i32)) as u32), (((&raw mut (envp))) as *mut *mut u8));
                    }
                }
            }
        }
    }
    return ret;
}

// source line 3325
unsafe extern "C" fn ipa3_q6_register_pm() -> i32 {
    let mut result: i32 = 0 as i32;
    let mut pm_reg: ipa_pm_register_params = core::mem::zeroed::<ipa_pm_register_params>();
    memset((((((&raw mut (pm_reg))) as *mut ipa_pm_register_params)) as *mut core::ffi::c_void), (0 as i32), (32u64));
    (pm_reg).name = ((b"EMB MODEM\0".as_ptr()) as *const u8);
    (pm_reg).group = (((2 as i32)) as u32);
    (pm_reg).skip_clk_vote = ((1 as i32)) != 0;
    result = ipa_pm_register((((&raw mut (pm_reg))) as *mut ipa_pm_register_params), (((&raw mut (*(rmnet_ipa3_ctx)).q6_pm_hdl)) as *mut u32));
    if (result) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d failed to create IPA PM client %d\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_register_pm\0".as_ptr()) as *const u8), (3336 as i32), result) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to create IPA PM client %d\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_register_pm\0".as_ptr()) as *const u8), (3336 as i32), result);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to create IPA PM client %d\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_register_pm\0".as_ptr()) as *const u8), (3336 as i32), result);
                    }
                }
            }
        }
        return result;
    }
    (pm_reg).name = ((b"TETH MODEM\0".as_ptr()) as *const u8);
    (pm_reg).group = (((2 as i32)) as u32);
    (pm_reg).skip_clk_vote = ((1 as i32)) != 0;
    result = ipa_pm_register((((&raw mut (pm_reg))) as *mut ipa_pm_register_params), (((&raw mut (*(rmnet_ipa3_ctx)).q6_teth_pm_hdl)) as *mut u32));
    if (result) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d failed to create IPA PM client %d\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_register_pm\0".as_ptr()) as *const u8), (3345 as i32), result) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to create IPA PM client %d\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_register_pm\0".as_ptr()) as *const u8), (3345 as i32), result);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to create IPA PM client %d\n\0".as_ptr()) as *const u8), ((b"ipa3_q6_register_pm\0".as_ptr()) as *const u8), (3345 as i32), result);
                    }
                }
            }
        }
        return result;
    }
    return (0 as i32);
}

// source line 3352
unsafe extern "C" fn ipa3_q6_deregister_pm() {
    ipa_pm_deactivate_sync((*(rmnet_ipa3_ctx)).q6_pm_hdl);
    ipa_pm_deregister((*(rmnet_ipa3_ctx)).q6_pm_hdl);
}

// source line 3358
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_wwan_set_modem_perf_profile(mut throughput: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d throughput: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_set_modem_perf_profile\0".as_ptr()) as *const u8), (3362 as i32), throughput);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d throughput: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_set_modem_perf_profile\0".as_ptr()) as *const u8), (3362 as i32), throughput);
            }
        }
    }
    ret = ipa_pm_set_throughput((*(rmnet_ipa3_ctx)).q6_teth_pm_hdl, throughput);
    return ret;
}

// source line 3370
unsafe extern "C" fn ipa3_wake_tx_queue(mut work: *mut work_struct) {
    if !((if ((!(rmnet_ipa3_ctx).is_null()) && (!((*(rmnet_ipa3_ctx)).wwan_priv).is_null())) { (*((*(rmnet_ipa3_ctx)).wwan_priv)).net } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device) })).is_null() {
        __netif_tx_lock_bh(netdev_get_tx_queue((((if ((!(rmnet_ipa3_ctx).is_null()) && (!((*(rmnet_ipa3_ctx)).wwan_priv).is_null())) { (*((*(rmnet_ipa3_ctx)).wwan_priv)).net } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device) })) as *const net_device), (0 as u32)));
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Waking up the workqueue.\n\0".as_ptr()) as *const u8), ((b"ipa3_wake_tx_queue\0".as_ptr()) as *const u8), (3374 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Waking up the workqueue.\n\0".as_ptr()) as *const u8), ((b"ipa3_wake_tx_queue\0".as_ptr()) as *const u8), (3374 as i32));
                }
            }
        }
        netif_wake_queue((if ((!(rmnet_ipa3_ctx).is_null()) && (!((*(rmnet_ipa3_ctx)).wwan_priv).is_null())) { (*((*(rmnet_ipa3_ctx)).wwan_priv)).net } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device) }));
        __netif_tx_unlock_bh(netdev_get_tx_queue((((if ((!(rmnet_ipa3_ctx).is_null()) && (!((*(rmnet_ipa3_ctx)).wwan_priv).is_null())) { (*((*(rmnet_ipa3_ctx)).wwan_priv)).net } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device) })) as *const net_device), (0 as u32)));
    }
}

// source line 3389
unsafe extern "C" fn ipa3_pm_resource_granted(mut dev: *mut core::ffi::c_void) {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Resource Granted - starting queue\n\0".as_ptr()) as *const u8), ((b"ipa3_pm_resource_granted\0".as_ptr()) as *const u8), (3391 as i32));
            }
        }
    }
    schedule_work((((&raw mut (ipa3_tx_wakequeue_work))) as *mut work_struct));
}

// source line 3413
unsafe extern "C" fn get_ipa_rmnet_dts_configuration(mut pdev: *mut platform_device, mut ipa_rmnet_drv_res: *mut ipa3_rmnet_plat_drv_res) -> i32 {
    let mut result: i32 = 0 as i32;
    (*(ipa_rmnet_drv_res)).wan_rx_desc_size = (((256 as i32)) as u32);
    (*(ipa_rmnet_drv_res)).ipa_rmnet_ssr = of_property_read_bool(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,rmnet-ipa-ssr\0".as_ptr()) as *const u8));
    { {
}
_printk(((b"\x016IPA SSR support = %s\n\0".as_ptr()) as *const u8), (if ((((*(ipa_rmnet_drv_res)).ipa_rmnet_ssr) as i32)) != 0 { ((b"True\0".as_ptr()) as *mut u8) } else { ((b"False\0".as_ptr()) as *mut u8) })) };
    (*(ipa_rmnet_drv_res)).ipa_advertise_sg_support = of_property_read_bool(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,ipa-advertise-sg-support\0".as_ptr()) as *const u8));
    { {
}
_printk(((b"\x016IPA SG support = %s\n\0".as_ptr()) as *const u8), (if ((((*(ipa_rmnet_drv_res)).ipa_advertise_sg_support) as i32)) != 0 { ((b"True\0".as_ptr()) as *mut u8) } else { ((b"False\0".as_ptr()) as *mut u8) })) };
    (*(ipa_rmnet_drv_res)).ipa_napi_enable = of_property_read_bool(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,ipa-napi-enable\0".as_ptr()) as *const u8));
    { {
}
_printk(((b"\x016IPA Napi Enable = %s\n\0".as_ptr()) as *const u8), (if ((((*(ipa_rmnet_drv_res)).ipa_napi_enable) as i32)) != 0 { ((b"True\0".as_ptr()) as *mut u8) } else { ((b"False\0".as_ptr()) as *mut u8) })) };
    result = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,wan-rx-desc-size\0".as_ptr()) as *const u8), (((&raw mut (*(ipa_rmnet_drv_res)).wan_rx_desc_size)) as *mut u32));
    if (result) != 0 {
        { {
}
_printk(((b"\x016using default for wan-rx-desc-size = %u\n\0".as_ptr()) as *const u8), (*(ipa_rmnet_drv_res)).wan_rx_desc_size) };
    } else {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d : found ipa_drv_res->wan-rx-desc-size = %u\n\0".as_ptr()) as *const u8), ((b"get_ipa_rmnet_dts_configuration\0".as_ptr()) as *const u8), (3446 as i32), (*(ipa_rmnet_drv_res)).wan_rx_desc_size);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d : found ipa_drv_res->wan-rx-desc-size = %u\n\0".as_ptr()) as *const u8), ((b"get_ipa_rmnet_dts_configuration\0".as_ptr()) as *const u8), (3446 as i32), (*(ipa_rmnet_drv_res)).wan_rx_desc_size);
            }
        }
    }
    return (0 as i32);
}

// source line 3455
unsafe extern "C" fn ipa3_delayed_probe(mut work: *mut work_struct) {
    ipa3_wwan_probe(m_pdev);
}

// source line 3462
unsafe extern "C" fn ipa3_ready_cb(mut user_data: *mut core::ffi::c_void) {
    let mut pdev: *mut platform_device = ((user_data) as *mut platform_device);
    m_pdev = pdev;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPA ready callback has been triggered\n\0".as_ptr()) as *const u8), ((b"ipa3_ready_cb\0".as_ptr()) as *const u8), (3468 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPA ready callback has been triggered\n\0".as_ptr()) as *const u8), ((b"ipa3_ready_cb\0".as_ptr()) as *const u8), (3468 as i32));
            }
        }
    }
    schedule_work((((&raw mut (ipa3_scheduled_probe))) as *mut work_struct));
}

// source line 3473
unsafe extern "C" fn ipa_pm_wwan_pm_cb(mut p: *mut core::ffi::c_void, mut event: u32) {
    let mut dev: *mut net_device = ((p) as *mut net_device);
    let mut wwan_ptr: *mut ipa3_wwan_private = ((netdev_priv(((dev) as *const net_device))) as *mut ipa3_wwan_private);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d event %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wwan_pm_cb\0".as_ptr()) as *const u8), (3478 as i32), event);
            }
        }
    }
    match ((event) as i128) {
        0 => '__kf_sw_1: {
            if (((*(wwan_ptr)).device_status) == ((0 as u32))) {
                complete_all((((&raw mut (*(wwan_ptr)).resource_granted_completion)) as *mut completion));
                break '__kf_sw_1;
            }
            ipa3_pm_resource_granted(((dev) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013%s: unknown event %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_wwan_pm_cb\0".as_ptr()) as *const u8), event) };
            break '__kf_sw_1;
        },
    }
}

// source line 3493
unsafe extern "C" fn ipa3_wwan_register_netdev_pm_client(mut dev: *mut net_device) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut pm_reg: ipa_pm_register_params = core::mem::zeroed::<ipa_pm_register_params>();
    memset((((((&raw mut (pm_reg))) as *mut ipa_pm_register_params)) as *mut core::ffi::c_void), (0 as i32), (32u64));
    (pm_reg).name = (((((&raw mut (*((if ((!(rmnet_ipa3_ctx).is_null()) && (!((*(rmnet_ipa3_ctx)).wwan_priv).is_null())) { (*((*(rmnet_ipa3_ctx)).wwan_priv)).net } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device) }))).name)) as *mut u8)) as *const u8);
    (pm_reg).user_data = ((dev) as *mut core::ffi::c_void);
    (pm_reg).callback = Some(ipa_pm_wwan_pm_cb);
    (pm_reg).group = (((1 as i32)) as u32);
    result = ipa_pm_register((((&raw mut (pm_reg))) as *mut ipa_pm_register_params), (((&raw mut (*(rmnet_ipa3_ctx)).pm_hdl)) as *mut u32));
    if (result) != 0 {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d failed to create IPA PM client %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_register_netdev_pm_client\0".as_ptr()) as *const u8), (3505 as i32), result) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d failed to create IPA PM client %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_register_netdev_pm_client\0".as_ptr()) as *const u8), (3505 as i32), result);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d failed to create IPA PM client %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_register_netdev_pm_client\0".as_ptr()) as *const u8), (3505 as i32), result);
                }
            }
        }
        return result;
    }
    {
        { {
}
_printk(((b"\x013ipa-wan %s:%d %s register done\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_register_netdev_pm_client\0".as_ptr()) as *const u8), (3509 as i32), (pm_reg).name) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d %s register done\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_register_netdev_pm_client\0".as_ptr()) as *const u8), (3509 as i32), (pm_reg).name);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d %s register done\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_register_netdev_pm_client\0".as_ptr()) as *const u8), (3509 as i32), (pm_reg).name);
            }
        }
    }
    return (0 as i32);
}

// source line 3514
unsafe extern "C" fn ipa3_wwan_deregister_netdev_pm_client() {
    ipa_pm_deactivate_sync((*(rmnet_ipa3_ctx)).pm_hdl);
    ipa_pm_deregister((*(rmnet_ipa3_ctx)).pm_hdl);
}

// source line 3533
unsafe extern "C" fn ipa3_wwan_probe(mut pdev: *mut platform_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut wan_cons_ep: i32 = 0 as i32;
    '__lbl_wan_ioctl_init_err: {
        '__lbl_alloc_netdev_err: {
            '__lbl_q6_init_err: {
                '__lbl_fail_pm: {
                    '__lbl_set_perf_err: {
                        '__lbl_config_err: {
                            { {
}
_printk(((b"\x016rmnet_ipa3 started initialization\n\0".as_ptr()) as *const u8)) };
                            if (!(ipa_is_ready())) {
                                {
                                    (0 as i32);
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPA driver not ready, registering callback\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_probe\0".as_ptr()) as *const u8), (3542 as i32));
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPA driver not ready, registering callback\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_probe\0".as_ptr()) as *const u8), (3542 as i32));
                                        }
                                    }
                                }
                                ret = ipa_register_ipa_ready_cb(Some(ipa3_ready_cb), ((pdev) as *mut core::ffi::c_void));
                                if ((ret) != (((17 as i32)).wrapping_neg())) {
                                    if (ret) != 0 {
                                        { {
}
_printk(((b"\x013ipa-wan %s:%d IPA CB reg failed - %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_probe\0".as_ptr()) as *const u8), (3551 as i32), ret) };
                                        {
                                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPA CB reg failed - %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_probe\0".as_ptr()) as *const u8), (3551 as i32), ret);
                                            }
                                        }
                                        {
                                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPA CB reg failed - %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_probe\0".as_ptr()) as *const u8), (3551 as i32), ret);
                                            }
                                        }
                                    }
                                    return ret;
                                }
                            }
                            wan_cons_ep = ipa_get_ep_mapping((((35 as i32)) as u32));
                            ret = get_ipa_rmnet_dts_configuration(pdev, (((&raw mut (ipa3_rmnet_res))) as *mut ipa3_rmnet_plat_drv_res));
                            (ipa3_rmnet_ctx).ipa_rmnet_ssr = (ipa3_rmnet_res).ipa_rmnet_ssr;
                            (*(rmnet_ipa3_ctx)).ipa_config_is_apq = ipa3_is_apq();
                            ret = ipa3_init_q6_smem();
                            if (ret) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa-wan %s:%d ipa3_init_q6_smem failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_probe\0".as_ptr()) as *const u8), (3566 as i32)) };
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ipa3_init_q6_smem failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_probe\0".as_ptr()) as *const u8), (3566 as i32));
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ipa3_init_q6_smem failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_probe\0".as_ptr()) as *const u8), (3566 as i32));
                                        }
                                    }
                                }
                                return ret;
                            }
                            memset((((((&raw mut (*(rmnet_ipa3_ctx)).apps_to_ipa_ep_cfg)) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
                            memset((((((&raw mut (*(rmnet_ipa3_ctx)).ipa_to_apps_ep_cfg)) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
                            (*(rmnet_ipa3_ctx)).num_q6_rules = (0 as i32);
                            (*(rmnet_ipa3_ctx)).old_num_q6_rules = (0 as i32);
                            (*(rmnet_ipa3_ctx)).rmnet_index = (0 as i32);
                            (*(rmnet_ipa3_ctx)).egress_set = ((0 as i32)) != 0;
                            (*(rmnet_ipa3_ctx)).a7_ul_flt_set = ((0 as i32)) != 0;
                            (*(rmnet_ipa3_ctx)).ipa_mhi_aggr_formet_set = ((0 as i32)) != 0;
                            (*(rmnet_ipa3_ctx)).ingress_eps_mask = (0 as i32);
                            (*(rmnet_ipa3_ctx)).wan_rt_table_setup = ((0 as i32)) != 0;
                            {
                                i = (0 as i32);
                                let mut __kf_first_1: bool = true;
                                '__kf_loop_1: loop {
                                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((i) < ((15 as i32)))) { break '__kf_loop_1; }
                                    memset((((((((((&raw mut (*(rmnet_ipa3_ctx)).mux_channel)) as *mut ipa3_rmnet_mux_val)).wrapping_offset((i) as isize))) as *mut ipa3_rmnet_mux_val)) as *mut core::ffi::c_void), (0 as i32), (32u64));
                                }
                            }
                            if ((((ipa3_ctx_get_type((((1 as i32)) as u32))) == ((1 as i32)))) || (((ipa3_ctx_get_type((((1 as i32)) as u32))) == ((2 as i32))))) {
                                ipa3_qmi_service_init((((3 as i32)) as u32));
                            } else {
                                if ipa3_ctx_get_flag((((2 as i32)) as u32)) {
                                    ipa3_qmi_service_init((((6 as i32)) as u32));
                                } else {
                                    ipa3_qmi_service_init((((2 as i32)) as u32));
                                }
                            }
                            if (!((atomic_read((((((&raw mut (*(rmnet_ipa3_ctx)).is_ssr)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
                                ret = ipa3_wan_ioctl_init();
                                if (ret) != 0 {
                                    break '__lbl_wan_ioctl_init_err;
                                }
                            } else {
                                ipa3_wan_ioctl_enable_qmi_messages();
                            }
                            dev = alloc_netdev_mqs((((760u64)) as i32), ((b"rmnet_ipa%d\0".as_ptr()) as *const u8), (0 as u8), Some(ipa3_wwan_setup), (((1 as i32)) as u32), (((2 as i32)) as u32));
                            if (!(!(dev).is_null())) {
                                {
                                    { {
}
_printk(((b"\x013ipa-wan %s:%d no memory for netdev\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_probe\0".as_ptr()) as *const u8), (3617 as i32)) };
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d no memory for netdev\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_probe\0".as_ptr()) as *const u8), (3617 as i32));
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d no memory for netdev\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_probe\0".as_ptr()) as *const u8), (3617 as i32));
                                        }
                                    }
                                }
                                ret = ((12 as i32)).wrapping_neg();
                                break '__lbl_alloc_netdev_err;
                            }
                            (*(rmnet_ipa3_ctx)).wwan_priv = ((netdev_priv(((dev) as *const net_device))) as *mut ipa3_wwan_private);
                            memset((((*(rmnet_ipa3_ctx)).wwan_priv) as *mut core::ffi::c_void), (0 as i32), (760u64));
                            {
                                (0 as i32);
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d wwan_ptr (private) = %pK\0".as_ptr()) as *const u8), ((b"ipa3_wwan_probe\0".as_ptr()) as *const u8), (3624 as i32), (*(rmnet_ipa3_ctx)).wwan_priv);
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d wwan_ptr (private) = %pK\0".as_ptr()) as *const u8), ((b"ipa3_wwan_probe\0".as_ptr()) as *const u8), (3624 as i32), (*(rmnet_ipa3_ctx)).wwan_priv);
                                    }
                                }
                            }
                            (*((*(rmnet_ipa3_ctx)).wwan_priv)).net = dev;
                            atomic_set((((&raw mut (*((*(rmnet_ipa3_ctx)).wwan_priv)).outstanding_pkts)) as *mut atomic_t), (0 as i32));
                            {
                                spinlock_check((((&raw mut (*((*(rmnet_ipa3_ctx)).wwan_priv)).lock)) as *mut spinlock));
                                (*((((&raw mut (*((*(rmnet_ipa3_ctx)).wwan_priv)).lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                            }
                            init_completion((((&raw mut (*((*(rmnet_ipa3_ctx)).wwan_priv)).resource_granted_completion)) as *mut completion));
                            if (!((atomic_read((((((&raw mut (*(rmnet_ipa3_ctx)).is_ssr)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
                                ret = ipa3_q6_register_pm();
                                if (ret) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa-wan %s:%d ipa3_q6_register_pm failed, ret: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_probe\0".as_ptr()) as *const u8), (3636 as i32), ret) };
                                        {
                                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ipa3_q6_register_pm failed, ret: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_probe\0".as_ptr()) as *const u8), (3636 as i32), ret);
                                            }
                                        }
                                        {
                                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ipa3_q6_register_pm failed, ret: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_probe\0".as_ptr()) as *const u8), (3636 as i32), ret);
                                            }
                                        }
                                    }
                                    break '__lbl_q6_init_err;
                                }
                            }
                            ret = ipa3_wwan_register_netdev_pm_client(dev);
                            if (ret) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa-wan %s:%d fail to create/register pm resources\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_probe\0".as_ptr()) as *const u8), (3643 as i32)) };
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d fail to create/register pm resources\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_probe\0".as_ptr()) as *const u8), (3643 as i32));
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d fail to create/register pm resources\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_probe\0".as_ptr()) as *const u8), (3643 as i32));
                                        }
                                    }
                                }
                                break '__lbl_fail_pm;
                            }
                            if (ipa3_rmnet_res).ipa_advertise_sg_support {
                                { let __lp = ((&raw mut (*(dev)).hw_features)) as *mut u64; let __old = *__lp; let __nv = (__old | ((1 as u64))); *__lp = __nv; __nv };
                            }
                            if ipa3_is_ulso_supported() {
                                { let __lp = ((&raw mut (*(dev)).hw_features)) as *mut u64; let __old = *__lp; let __nv = (__old | ((8589934592 as u64))); *__lp = __nv; __nv };
                                { let __lp = ((&raw mut (*(dev)).hw_features)) as *mut u64; let __old = *__lp; let __nv = (__old | ((1900544 as u64))); *__lp = __nv; __nv };
                                (*(dev)).gso_max_size = (((64000 as i32)) as u32);
                            }
                            if (ipa3_rmnet_res).ipa_napi_enable {
                                netif_napi_add(dev, (((&raw mut (*((*(rmnet_ipa3_ctx)).wwan_priv)).napi)) as *mut napi_struct), Some(ipa3_rmnet_poll));
                            }
                            ret = register_netdev(dev);
                            if (ret) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa-wan %s:%d unable to register ipa_netdev %d rc=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_probe\0".as_ptr()) as *const u8), (3668 as i32), (0 as i32), ret) };
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d unable to register ipa_netdev %d rc=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_probe\0".as_ptr()) as *const u8), (3668 as i32), (0 as i32), ret);
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d unable to register ipa_netdev %d rc=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_probe\0".as_ptr()) as *const u8), (3668 as i32), (0 as i32), ret);
                                        }
                                    }
                                }
                                break '__lbl_set_perf_err;
                            }
                            {
                                (0 as i32);
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPA-WWAN devices (%s) initialization ok :>>>>\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_probe\0".as_ptr()) as *const u8), (3672 as i32), (((&raw mut (*(dev)).name)) as *mut u8));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPA-WWAN devices (%s) initialization ok :>>>>\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_probe\0".as_ptr()) as *const u8), (3672 as i32), (((&raw mut (*(dev)).name)) as *mut u8));
                                    }
                                }
                            }
                            if (ret) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa-wan %s:%d default configuration failed rc=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_probe\0".as_ptr()) as *const u8), (3675 as i32), ret) };
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d default configuration failed rc=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_probe\0".as_ptr()) as *const u8), (3675 as i32), ret);
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d default configuration failed rc=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_probe\0".as_ptr()) as *const u8), (3675 as i32), ret);
                                        }
                                    }
                                }
                                break '__lbl_config_err;
                            }
                            if ((ipa3_ctx_get_type((0 as u32))) >= ((17 as i32))) {
                                { let __lp = ((&raw mut (*(dev)).hw_features)) as *mut u64; let __old = *__lp; let __nv = (__old | ((36029896530591744 as u64))); *__lp = __nv; __nv };
                                { let __lp = ((&raw mut (*(dev)).hw_features)) as *mut u64; let __old = *__lp; let __nv = (__old | ((18 as u64))); *__lp = __nv; __nv };
                            }
                            atomic_set((((&raw mut (*(rmnet_ipa3_ctx)).is_initialized)) as *mut atomic_t), (1 as i32));
                            if (((!((atomic_read((((((&raw mut (*(rmnet_ipa3_ctx)).is_ssr)) as *mut atomic_t)) as *const atomic_t))) != 0))) && (((ipa3_ctx_get_type((0 as u32))) != ((14 as i32))))) {
                                ipa3_proxy_clk_unvote();
                            }
                            atomic_set((((&raw mut (*(rmnet_ipa3_ctx)).is_ssr)) as *mut atomic_t), (0 as i32));
                            atomic_set((((&raw mut (*(rmnet_ipa3_ctx)).ap_suspend)) as *mut atomic_t), (0 as i32));
                            ipa3_update_ssr_state(((0 as i32)) != 0);
                            {
                                j = (0 as i32);
                                let mut __kf_first_2: bool = true;
                                '__kf_loop_2: loop {
                                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                    if !(((j) < ((4 as i32)))) { break '__kf_loop_2; }
                                    ((*((((&raw mut (ingress_pipe_status))) as *mut rmnet_ipa_pipe_setup_status)).wrapping_offset((j) as isize))).ep_type = (0 as i32);
                                    ((*((((&raw mut (ingress_pipe_status))) as *mut rmnet_ipa_pipe_setup_status)).wrapping_offset((j) as isize))).status = (0 as i32);
                                }
                            }
                            {
                                j = (0 as i32);
                                let mut __kf_first_3: bool = true;
                                '__kf_loop_3: loop {
                                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                    if !(((j) < ((3 as i32)))) { break '__kf_loop_3; }
                                    ((*((((&raw mut (egress_pipe_status))) as *mut rmnet_ipa_pipe_setup_status)).wrapping_offset((j) as isize))).ep_type = (0 as i32);
                                    ((*((((&raw mut (egress_pipe_status))) as *mut rmnet_ipa_pipe_setup_status)).wrapping_offset((j) as isize))).status = (0 as i32);
                                }
                            }
                            (*(ipa3_ctx)).rmnet_napi_enable = ((0 as i32)) != 0;
                            {
                                { {
}
_printk(((b"\x013ipa-wan %s:%d rmnet_ipa completed initialization\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_probe\0".as_ptr()) as *const u8), (3710 as i32)) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d rmnet_ipa completed initialization\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_probe\0".as_ptr()) as *const u8), (3710 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d rmnet_ipa completed initialization\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_probe\0".as_ptr()) as *const u8), (3710 as i32));
                                    }
                                }
                            }
                            return (0 as i32);
                        } // label: config_err
                        if (ipa3_rmnet_res).ipa_napi_enable {
                            netif_napi_del((((&raw mut (*((*(rmnet_ipa3_ctx)).wwan_priv)).napi)) as *mut napi_struct));
                        }
                        unregister_netdev(dev);
                    } // label: set_perf_err
                    ipa3_wwan_deregister_netdev_pm_client();
                } // label: fail_pm
                if (!((atomic_read((((((&raw mut (*(rmnet_ipa3_ctx)).is_ssr)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
                    ipa3_q6_deregister_pm();
                }
            } // label: q6_init_err
            free_netdev(dev);
            (*(rmnet_ipa3_ctx)).wwan_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_wwan_private);
        } // label: alloc_netdev_err
        ipa3_wan_ioctl_deinit();
    } // label: wan_ioctl_init_err
    ipa3_qmi_service_exit();
    atomic_set((((&raw mut (*(rmnet_ipa3_ctx)).is_ssr)) as *mut atomic_t), (0 as i32));
    return ret;
    0 as i32
}

// source line 3733
unsafe extern "C" fn ipa3_wwan_remove(mut pdev: *mut platform_device) {
    let mut ret: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    {
        { {
}
_printk(((b"\x016ipa-wan %s:%d rmnet_ipa started deinitialization\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_remove\0".as_ptr()) as *const u8), (3737 as i32)) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d rmnet_ipa started deinitialization\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_remove\0".as_ptr()) as *const u8), (3737 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d rmnet_ipa started deinitialization\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_remove\0".as_ptr()) as *const u8), (3737 as i32));
            }
        }
    }
    mutex_lock((((&raw mut (*(rmnet_ipa3_ctx)).pipe_handle_guard)) as *mut mutex));
    if (*(ipa3_ctx)).rmnet_ctl_enable {
        ret = ipa3_teardown_apps_low_lat_pipes();
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Failed to teardown IPA->APPS qmap pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_remove\0".as_ptr()) as *const u8), (3742 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Failed to teardown IPA->APPS qmap pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_remove\0".as_ptr()) as *const u8), (3742 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Failed to teardown IPA->APPS qmap pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_remove\0".as_ptr()) as *const u8), (3742 as i32));
                }
            }
        }
    }
    if (*(ipa3_ctx)).rmnet_ll_enable {
        ret = ipa3_teardown_apps_low_lat_data_pipes();
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Failed to teardown IPA->APPS LL pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_remove\0".as_ptr()) as *const u8), (3747 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Failed to teardown IPA->APPS LL pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_remove\0".as_ptr()) as *const u8), (3747 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Failed to teardown IPA->APPS LL pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_remove\0".as_ptr()) as *const u8), (3747 as i32));
                }
            }
        }
    }
    ret = ipa_teardown_sys_pipe((*(rmnet_ipa3_ctx)).ipa3_to_apps_hdl);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013ipa-wan %s:%d Failed to teardown IPA->APPS pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_remove\0".as_ptr()) as *const u8), (3751 as i32)) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Failed to teardown IPA->APPS pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_remove\0".as_ptr()) as *const u8), (3751 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Failed to teardown IPA->APPS pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_remove\0".as_ptr()) as *const u8), (3751 as i32));
            }
        }
    } else {
        (*(rmnet_ipa3_ctx)).ipa3_to_apps_hdl = ((((1 as i32)).wrapping_neg()) as u32);
    }
    ret = ipa_teardown_sys_pipe((*(rmnet_ipa3_ctx)).apps_to_ipa3_hdl);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013ipa-wan %s:%d Failed to teardown APPS->IPA pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_remove\0".as_ptr()) as *const u8), (3756 as i32)) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Failed to teardown APPS->IPA pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_remove\0".as_ptr()) as *const u8), (3756 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Failed to teardown APPS->IPA pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_remove\0".as_ptr()) as *const u8), (3756 as i32));
            }
        }
    } else {
        (*(rmnet_ipa3_ctx)).apps_to_ipa3_hdl = ((((1 as i32)).wrapping_neg()) as u32);
    }
    {
        j = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < ((4 as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (ingress_pipe_status))) as *mut rmnet_ipa_pipe_setup_status)).wrapping_offset((j) as isize))).ep_type = (0 as i32);
            ((*((((&raw mut (ingress_pipe_status))) as *mut rmnet_ipa_pipe_setup_status)).wrapping_offset((j) as isize))).status = (0 as i32);
        }
    }
    {
        j = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < ((3 as i32)))) { break '__kf_loop_2; }
            ((*((((&raw mut (egress_pipe_status))) as *mut rmnet_ipa_pipe_setup_status)).wrapping_offset((j) as isize))).ep_type = (0 as i32);
            ((*((((&raw mut (egress_pipe_status))) as *mut rmnet_ipa_pipe_setup_status)).wrapping_offset((j) as isize))).status = (0 as i32);
        }
    }
    (*(rmnet_ipa3_ctx)).ingress_eps_mask = (0 as i32);
    (*(rmnet_ipa3_ctx)).wan_rt_table_setup = ((0 as i32)) != 0;
    mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).pipe_handle_guard)) as *mut mutex));
    cancel_work_sync((((&raw mut (ipa3_tx_wakequeue_work))) as *mut work_struct));
    cancel_delayed_work((((&raw mut (ipa_tether_stats_poll_wakequeue_work))) as *mut delayed_work));
    if (!((atomic_read((((((&raw mut (*(rmnet_ipa3_ctx)).is_ssr)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        ipa3_wan_ioctl_deinit();
    }
    if ((((((*(ipa3_ctx)).rmnet_ll_enable) as i32)) != 0) && (((ipa_get_ep_mapping((((121 as i32)) as u32))) != (((1 as i32)).wrapping_neg())))) {
        ipa3_del_low_lat_rt_rule();
    }
    if ((ipa_get_ep_mapping((((35 as i32)) as u32))) != (((1 as i32)).wrapping_neg())) {
        ipa3_del_dflt_wan_rt_tables();
        ipa3_del_a7_qmap_hdr();
    }
    ipa3_del_mux_qmap_hdrs();
    if ((!(ipa3_qmi_ctx).is_null()) && ((!((*(ipa3_qmi_ctx)).modem_cfg_emb_pipe_flt)))) {
        ipa3_wwan_del_ul_flt_rule_to_ipa();
    }
    ipa3_cleanup_deregister_intf();
    (*(rmnet_ipa3_ctx)).dl_csum_offload_enabled = ((0 as i32)) != 0;
    atomic_set((((&raw mut (*(rmnet_ipa3_ctx)).is_initialized)) as *mut atomic_t), (0 as i32));
    {
        { {
}
_printk(((b"\x016ipa-wan %s:%d rmnet_ipa completed deinitialization\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_remove\0".as_ptr()) as *const u8), (3805 as i32)) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d rmnet_ipa completed deinitialization\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_remove\0".as_ptr()) as *const u8), (3805 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d rmnet_ipa completed deinitialization\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_remove\0".as_ptr()) as *const u8), (3805 as i32));
            }
        }
    }
}

// source line 3823
unsafe extern "C" fn rmnet_ipa_ap_suspend(mut dev: *mut device) -> i32 {
    let mut netdev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut wwan_ptr: *mut ipa3_wwan_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_wwan_private);
    let mut ret: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    '__lbl_bail: {
        netdev = (if ((!(rmnet_ipa3_ctx).is_null()) && (!((*(rmnet_ipa3_ctx)).wwan_priv).is_null())) { (*((*(rmnet_ipa3_ctx)).wwan_priv)).net } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device) });
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Enter...\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_ap_suspend\0".as_ptr()) as *const u8), (3830 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Enter...\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_ap_suspend\0".as_ptr()) as *const u8), (3830 as i32));
                }
            }
        }
        if ((netdev) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device))) {
            {
                { {
}
_printk(((b"\x013ipa-wan %s:%d netdev is NULL.\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_ap_suspend\0".as_ptr()) as *const u8), (3833 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d netdev is NULL.\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_ap_suspend\0".as_ptr()) as *const u8), (3833 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d netdev is NULL.\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_ap_suspend\0".as_ptr()) as *const u8), (3833 as i32));
                    }
                }
            }
            ret = (0 as i32);
            break '__lbl_bail;
        }
        wwan_ptr = ((netdev_priv(((netdev) as *const net_device))) as *mut ipa3_wwan_private);
        if ((wwan_ptr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_wwan_private))) {
            {
                { {
}
_printk(((b"\x013ipa-wan %s:%d wwan_ptr is NULL.\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_ap_suspend\0".as_ptr()) as *const u8), (3840 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d wwan_ptr is NULL.\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_ap_suspend\0".as_ptr()) as *const u8), (3840 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d wwan_ptr is NULL.\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_ap_suspend\0".as_ptr()) as *const u8), (3840 as i32));
                    }
                }
            }
            ret = (0 as i32);
            break '__lbl_bail;
        }
        atomic_set((((&raw mut (*(rmnet_ipa3_ctx)).ap_suspend)) as *mut atomic_t), (1 as i32));
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(wwan_ptr)).lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        if ((atomic_read((((((&raw mut (*(wwan_ptr)).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t))) != ((0 as i32))) {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Outstanding packets, postponing AP suspend.\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_ap_suspend\0".as_ptr()) as *const u8), (3854 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Outstanding packets, postponing AP suspend.\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_ap_suspend\0".as_ptr()) as *const u8), (3854 as i32));
                    }
                }
            }
            ret = ((11 as i32)).wrapping_neg();
            atomic_set((((&raw mut (*(rmnet_ipa3_ctx)).ap_suspend)) as *mut atomic_t), (0 as i32));
            spin_unlock_irqrestore((((&raw mut (*(wwan_ptr)).lock)) as *mut spinlock), flags);
            break '__lbl_bail;
        }
        netif_device_detach(netdev);
        spin_unlock_irqrestore((((&raw mut (*(wwan_ptr)).lock)) as *mut spinlock), flags);
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d De-activating the PM resource.\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_ap_suspend\0".as_ptr()) as *const u8), (3865 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d De-activating the PM resource.\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_ap_suspend\0".as_ptr()) as *const u8), (3865 as i32));
                }
            }
        }
        ipa_pm_deactivate_sync((*(rmnet_ipa3_ctx)).pm_hdl);
        ret = (0 as i32);
    } // label: bail
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Exit with %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_ap_suspend\0".as_ptr()) as *const u8), (3869 as i32), ret);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Exit with %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_ap_suspend\0".as_ptr()) as *const u8), (3869 as i32), ret);
            }
        }
    }
    return ret;
    0 as i32
}

// source line 3883
unsafe extern "C" fn rmnet_ipa_ap_resume(mut dev: *mut device) -> i32 {
    let mut netdev: *mut net_device = (if ((!(rmnet_ipa3_ctx).is_null()) && (!((*(rmnet_ipa3_ctx)).wwan_priv).is_null())) { (*((*(rmnet_ipa3_ctx)).wwan_priv)).net } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device) });
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Enter...\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_ap_resume\0".as_ptr()) as *const u8), (3887 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Enter...\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_ap_resume\0".as_ptr()) as *const u8), (3887 as i32));
            }
        }
    }
    if !(rmnet_ipa3_ctx).is_null() {
        atomic_set((((&raw mut (*(rmnet_ipa3_ctx)).ap_suspend)) as *mut atomic_t), (0 as i32));
    }
    if !(netdev).is_null() {
        netif_device_attach(netdev);
        netif_trans_update(netdev);
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Exit\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_ap_resume\0".as_ptr()) as *const u8), (3895 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Exit\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_ap_resume\0".as_ptr()) as *const u8), (3895 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 3900
unsafe extern "C" fn ipa_stop_polling_stats() {
    cancel_delayed_work((((&raw mut (ipa_tether_stats_poll_wakequeue_work))) as *mut delayed_work));
    (ipa3_rmnet_ctx).polling_interval = (0 as u64);
}

// source line 3933
unsafe extern "C" fn rmnet_ipa_send_ssr_notification(mut ssr_done: bool) {
    let mut msg_meta: ipa_msg_meta = core::mem::zeroed::<ipa_msg_meta>();
    let mut rc: i32 = 0 as i32;
    memset((((((&raw mut (msg_meta))) as *mut ipa_msg_meta)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    if ssr_done {
        (msg_meta).msg_type = (((25 as i32)) as u8);
    } else {
        (msg_meta).msg_type = (((24 as i32)) as u8);
    }
    rc = ipa_send_msg((((&raw mut (msg_meta))) as *mut ipa_msg_meta), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u32)>::None));
    if (rc) != 0 {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d ipa_send_msg failed: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_send_ssr_notification\0".as_ptr()) as *const u8), (3945 as i32), rc) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ipa_send_msg failed: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_send_ssr_notification\0".as_ptr()) as *const u8), (3945 as i32), rc);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ipa_send_msg failed: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_send_ssr_notification\0".as_ptr()) as *const u8), (3945 as i32), rc);
                }
            }
        }
        return;
    }
}

// source line 3950
unsafe extern "C" fn ipa3_handle_modem_minidump() {
    if ipa_minidump_enabled() {
        if (ipa_retrieve_and_dump()) != 0 {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPA ELF DUMP Failed\0".as_ptr()) as *const u8), ((b"ipa3_handle_modem_minidump\0".as_ptr()) as *const u8), (3954 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPA ELF DUMP Failed\0".as_ptr()) as *const u8), ((b"ipa3_handle_modem_minidump\0".as_ptr()) as *const u8), (3954 as i32));
                    }
                }
            }
        } else {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPA ELF DUMP Success\0".as_ptr()) as *const u8), ((b"ipa3_handle_modem_minidump\0".as_ptr()) as *const u8), (3956 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPA ELF DUMP Success\0".as_ptr()) as *const u8), ((b"ipa3_handle_modem_minidump\0".as_ptr()) as *const u8), (3956 as i32));
                    }
                }
            }
        }
    }
}

// source line 3960
unsafe extern "C" fn ipa3_lcl_mdm_ssr_notifier_cb(mut this: *mut notifier_block, mut code: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut notify_data: *mut qcom_ssr_notify_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcom_ssr_notify_data);
    if (!((ipa3_rmnet_ctx).ipa_rmnet_ssr)) {
        return (0 as i32);
    }
    if (!(!(ipa3_ctx).is_null())) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d ipa3_ctx was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (3970 as i32)) };
}
 };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ipa3_ctx was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (3970 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ipa3_ctx was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (3970 as i32));
                }
            }
        }
        return (0 as i32);
    }
    if (*(rmnet_ipa3_ctx)).ipa_config_is_apq {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Local modem SSR event=%lu on APQ platform\n\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (3976 as i32), code) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Local modem SSR event=%lu on APQ platform\n\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (3976 as i32), code);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Local modem SSR event=%lu on APQ platform\n\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (3976 as i32), code);
                }
            }
        }
        return (0 as i32);
    }
    match ((code) as i128) {
        2 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x016ipa-wan %s:%d IPA received MPSS BEFORE_SHUTDOWN\n\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (3986 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPA received MPSS BEFORE_SHUTDOWN\n\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (3986 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPA received MPSS BEFORE_SHUTDOWN\n\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (3986 as i32));
                    }
                }
            }
            if (!(ipa3_is_modem_up())) {
                ipa3_proxy_clk_unvote();
            }
            ipa3_proxy_clk_vote((atomic_read((((((&raw mut (*(rmnet_ipa3_ctx)).is_ssr)) as *mut atomic_t)) as *const atomic_t))) != 0);
            notify_data = ((data) as *mut qcom_ssr_notify_data);
            if (*(notify_data)).crashed {
                ipa3_handle_modem_minidump();
            }
            ipa3_set_modem_up(((0 as i32)) != 0);
            rmnet_ipa_send_ssr_notification(((0 as i32)) != 0);
            atomic_set((((&raw mut (*(rmnet_ipa3_ctx)).is_ssr)) as *mut atomic_t), (1 as i32));
            ipa3_q6_pre_shutdown_cleanup();
            if !((if ((!(rmnet_ipa3_ctx).is_null()) && (!((*(rmnet_ipa3_ctx)).wwan_priv).is_null())) { (*((*(rmnet_ipa3_ctx)).wwan_priv)).net } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device) })).is_null() {
                netif_device_detach((if ((!(rmnet_ipa3_ctx).is_null()) && (!((*(rmnet_ipa3_ctx)).wwan_priv).is_null())) { (*((*(rmnet_ipa3_ctx)).wwan_priv)).net } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device) }));
            }
            ipa3_qmi_stop_workqueues();
            ipa3_wan_ioctl_stop_qmi_messages();
            ipa_stop_polling_stats();
            if (atomic_read((((((&raw mut (*(rmnet_ipa3_ctx)).is_initialized)) as *mut atomic_t)) as *const atomic_t))) != 0 {
                platform_driver_unregister((((&raw mut (rmnet_ipa_driver))) as *mut platform_driver));
            }
            if (*(ipa3_ctx)).ipa_mhi_proxy {
                imp_handle_modem_shutdown();
            }
            if (((atomic_read((((((&raw mut (*(rmnet_ipa3_ctx)).is_ssr)) as *mut atomic_t)) as *const atomic_t))) != 0) && (((ipa3_ctx_get_type((0 as u32))) >= ((14 as i32))))) {
                ipa3_q6_post_shutdown_cleanup();
            }
            ipa3_odl_pipe_cleanup_from_ssr();
            {
                { {
}
_printk(((b"\x016ipa-wan %s:%d IPA BEFORE_SHUTDOWN handling is complete\n\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4016 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPA BEFORE_SHUTDOWN handling is complete\n\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4016 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPA BEFORE_SHUTDOWN handling is complete\n\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4016 as i32));
                    }
                }
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x016ipa-wan %s:%d IPA Received MPSS AFTER_SHUTDOWN\n\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4023 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPA Received MPSS AFTER_SHUTDOWN\n\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4023 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPA Received MPSS AFTER_SHUTDOWN\n\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4023 as i32));
                    }
                }
            }
            ipa3_proxy_clk_unvote();
            {
                { {
}
_printk(((b"\x016ipa-wan %s:%d rmnet_ipa unregister_netdev\n\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4028 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d rmnet_ipa unregister_netdev\n\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4028 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d rmnet_ipa unregister_netdev\n\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4028 as i32));
                    }
                }
            }
            if (!(rmnet_ipa3_ctx).is_null()) && (!((*(rmnet_ipa3_ctx)).wwan_priv).is_null()) && (!(ipa3_ctx).is_null()) && ((*(ipa3_ctx)).rmnet_napi_enable) {
                napi_disable((((&raw mut (*((*(rmnet_ipa3_ctx)).wwan_priv)).napi)) as *mut napi_struct));
                (*(ipa3_ctx)).rmnet_napi_enable = ((0 as i32)) != 0;
            }
            if !((if ((!(rmnet_ipa3_ctx).is_null()) && (!((*(rmnet_ipa3_ctx)).wwan_priv).is_null())) { (*((*(rmnet_ipa3_ctx)).wwan_priv)).net } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device) })).is_null() {
                unregister_netdev((if ((!(rmnet_ipa3_ctx).is_null()) && (!((*(rmnet_ipa3_ctx)).wwan_priv).is_null())) { (*((*(rmnet_ipa3_ctx)).wwan_priv)).net } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device) }));
            }
            ipa3_wwan_deregister_netdev_pm_client();
            if !((if ((!(rmnet_ipa3_ctx).is_null()) && (!((*(rmnet_ipa3_ctx)).wwan_priv).is_null())) { (*((*(rmnet_ipa3_ctx)).wwan_priv)).net } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device) })).is_null() {
                free_netdev((if ((!(rmnet_ipa3_ctx).is_null()) && (!((*(rmnet_ipa3_ctx)).wwan_priv).is_null())) { (*((*(rmnet_ipa3_ctx)).wwan_priv)).net } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device) }));
            }
            (*(rmnet_ipa3_ctx)).wwan_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_wwan_private);
            if (((atomic_read((((((&raw mut (*(rmnet_ipa3_ctx)).is_ssr)) as *mut atomic_t)) as *const atomic_t))) != 0) && (((ipa3_ctx_get_type((0 as u32))) < ((14 as i32))))) {
                ipa3_q6_post_shutdown_cleanup();
            }
            if ipa3_ctx_get_flag((0 as u32)) {
                ipa3_client_prod_post_shutdown_cleanup();
            }
            '__kf_loop_2: while ((atomic_read((((((&raw mut ((*(rmnet_ipa3_ctx)).clock_vote).cnt)) as *mut atomic_t)) as *const atomic_t))) > ((0 as i32))) {
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ioctl: unvoting pending IPA clock\n\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4043 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ioctl: unvoting pending IPA clock\n\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4043 as i32));
                        }
                    }
                }
                atomic_dec((((&raw mut ((*(rmnet_ipa3_ctx)).clock_vote).cnt)) as *mut atomic_t));
                {
                    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
                    (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/rmnet_ipa.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/rmnet_ipa.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/rmnet_ipa.c\0".as_ptr()) as *mut u8) });
                    (log_info).line = (4045 as i32);
                    (log_info).r#type = (((3 as i32)) as u32);
                    (log_info).id_string = ((b"NETMGR\0".as_ptr()) as *const u8);
                    ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                }
            }
            {
                { {
}
_printk(((b"\x016ipa-wan %s:%d IPA AFTER_SHUTDOWN handling is complete\n\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4047 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPA AFTER_SHUTDOWN handling is complete\n\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4047 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPA AFTER_SHUTDOWN handling is complete\n\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4047 as i32));
                    }
                }
            }
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x016ipa-wan %s:%d IPA received MPSS BEFORE_POWERUP\n\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4054 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPA received MPSS BEFORE_POWERUP\n\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4054 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPA received MPSS BEFORE_POWERUP\n\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4054 as i32));
                    }
                }
            }
            if (atomic_read((((((&raw mut (*(rmnet_ipa3_ctx)).is_ssr)) as *mut atomic_t)) as *const atomic_t))) != 0 {
                ipa3_qmi_service_exit();
                ipa3_q6_pre_powerup_cleanup();
            }
            ipa3_proxy_clk_vote((atomic_read((((((&raw mut (*(rmnet_ipa3_ctx)).is_ssr)) as *mut atomic_t)) as *const atomic_t))) != 0);
            ipa3_reset_freeze_vote();
            {
                { {
}
_printk(((b"\x016ipa-wan %s:%d IPA BEFORE_POWERUP handling is complete\n\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4063 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPA BEFORE_POWERUP handling is complete\n\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4063 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPA BEFORE_POWERUP handling is complete\n\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4063 as i32));
                    }
                }
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x016ipa-wan %s:%d IPA received MPSS AFTER_POWERUP\n\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4070 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPA received MPSS AFTER_POWERUP\n\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4070 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPA received MPSS AFTER_POWERUP\n\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4070 as i32));
                    }
                }
            }
            if (((!((atomic_read((((((&raw mut (*(rmnet_ipa3_ctx)).is_initialized)) as *mut atomic_t)) as *const atomic_t))) != 0))) && ((atomic_read((((((&raw mut (*(rmnet_ipa3_ctx)).is_ssr)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
                __platform_driver_register((((&raw mut (rmnet_ipa_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"ipam\0".as_ptr()) as *const u8));
            }
            ipa3_odl_pipe_open_from_ssr();
            {
                { {
}
_printk(((b"\x016ipa-wan %s:%d IPA AFTER_POWERUP handling is complete\n\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4075 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPA AFTER_POWERUP handling is complete\n\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4075 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPA AFTER_POWERUP handling is complete\n\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4075 as i32));
                    }
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Unsupported subsys notification, IPA received: %lu\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4079 as i32), code);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Unsupported subsys notification, IPA received: %lu\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4079 as i32), code);
                    }
                }
            }
            break '__kf_sw_1;
        },
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Exit\n\0".as_ptr()) as *const u8), ((b"ipa3_lcl_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4083 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 4087
unsafe extern "C" fn ipa3_rmt_mdm_ssr_notifier_cb(mut this: *mut notifier_block, mut code: u64, mut data: *mut core::ffi::c_void) -> i32 {
    if (!((ipa3_rmnet_ctx).ipa_rmnet_ssr)) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d SSR event=%lu while not enabled\n\0".as_ptr()) as *const u8), ((b"ipa3_rmt_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4092 as i32), code) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d SSR event=%lu while not enabled\n\0".as_ptr()) as *const u8), ((b"ipa3_rmt_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4092 as i32), code);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d SSR event=%lu while not enabled\n\0".as_ptr()) as *const u8), ((b"ipa3_rmt_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4092 as i32), code);
                }
            }
        }
        return (0 as i32);
    }
    if (!((*(rmnet_ipa3_ctx)).ipa_config_is_apq)) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Remote mdm SSR event=%lu on non-APQ platform=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_rmt_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4098 as i32), code, ipa3_ctx_get_type((((1 as i32)) as u32))) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Remote mdm SSR event=%lu on non-APQ platform=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_rmt_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4098 as i32), code, ipa3_ctx_get_type((((1 as i32)) as u32)));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Remote mdm SSR event=%lu on non-APQ platform=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_rmt_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4098 as i32), code, ipa3_ctx_get_type((((1 as i32)) as u32)));
                }
            }
        }
        return (0 as i32);
    }
    match ((code) as i128) {
        2 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x016ipa-wan %s:%d IPA received RMT MPSS BEFORE_SHUTDOWN\n\0".as_ptr()) as *const u8), ((b"ipa3_rmt_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4108 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPA received RMT MPSS BEFORE_SHUTDOWN\n\0".as_ptr()) as *const u8), ((b"ipa3_rmt_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4108 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPA received RMT MPSS BEFORE_SHUTDOWN\n\0".as_ptr()) as *const u8), ((b"ipa3_rmt_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4108 as i32));
                    }
                }
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x016ipa-wan %s:%d IPA Received RMT MPSS AFTER_SHUTDOWN\n\0".as_ptr()) as *const u8), ((b"ipa3_rmt_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4115 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPA Received RMT MPSS AFTER_SHUTDOWN\n\0".as_ptr()) as *const u8), ((b"ipa3_rmt_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4115 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPA Received RMT MPSS AFTER_SHUTDOWN\n\0".as_ptr()) as *const u8), ((b"ipa3_rmt_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4115 as i32));
                    }
                }
            }
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x016ipa-wan %s:%d IPA received RMT MPSS BEFORE_POWERUP\n\0".as_ptr()) as *const u8), ((b"ipa3_rmt_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4122 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPA received RMT MPSS BEFORE_POWERUP\n\0".as_ptr()) as *const u8), ((b"ipa3_rmt_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4122 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPA received RMT MPSS BEFORE_POWERUP\n\0".as_ptr()) as *const u8), ((b"ipa3_rmt_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4122 as i32));
                    }
                }
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x016ipa-wan %s:%d IPA received RMT MPSS AFTER_POWERUP\n\0".as_ptr()) as *const u8), ((b"ipa3_rmt_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4129 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPA received RMT MPSS AFTER_POWERUP\n\0".as_ptr()) as *const u8), ((b"ipa3_rmt_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4129 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPA received RMT MPSS AFTER_POWERUP\n\0".as_ptr()) as *const u8), ((b"ipa3_rmt_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4129 as i32));
                    }
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPA received RMT MPSS event %lu\0".as_ptr()) as *const u8), ((b"ipa3_rmt_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4132 as i32), code);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPA received RMT MPSS event %lu\0".as_ptr()) as *const u8), ((b"ipa3_rmt_mdm_ssr_notifier_cb\0".as_ptr()) as *const u8), (4132 as i32), code);
                    }
                }
            }
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 4147
unsafe extern "C" fn rmnet_ipa_free_msg(mut buff: *mut core::ffi::c_void, mut len: u32, mut r#type: u32) {
    if (!(!(buff).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Null buffer\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_free_msg\0".as_ptr()) as *const u8), (4150 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Null buffer\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_free_msg\0".as_ptr()) as *const u8), (4150 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Null buffer\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_free_msg\0".as_ptr()) as *const u8), (4150 as i32));
                }
            }
        }
        return;
    }
    if ((((((((r#type) != ((((21 as i32)) as u32)))) && (((r#type) != ((((22 as i32)) as u32)))))) && (((r#type) != ((((30 as i32)) as u32)))))) && (((r#type) != ((((31 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Wrong type given. buff %pK type %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_free_msg\0".as_ptr()) as *const u8), (4159 as i32), buff, r#type) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Wrong type given. buff %pK type %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_free_msg\0".as_ptr()) as *const u8), (4159 as i32), buff, r#type);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Wrong type given. buff %pK type %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_free_msg\0".as_ptr()) as *const u8), (4159 as i32), buff, r#type);
                }
            }
        }
    }
    kfree(((buff) as *const core::ffi::c_void));
}

// source line 4170
unsafe extern "C" fn rmnet_ipa_get_stats_and_update() {
    let mut req: ipa_get_data_stats_req_msg_v01 = core::mem::zeroed::<ipa_get_data_stats_req_msg_v01>();
    let mut resp: *mut ipa_get_data_stats_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_get_data_stats_resp_msg_v01);
    let mut msg_meta: ipa_msg_meta = core::mem::zeroed::<ipa_msg_meta>();
    let mut rc: i32 = 0 as i32;
    resp = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((2664u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((2664u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_get_data_stats_resp_msg_v01);
    if (!(!(resp).is_null())) {
        return;
    }
    memset((((((&raw mut (req))) as *mut ipa_get_data_stats_req_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (8u64));
    memset(((resp) as *mut core::ffi::c_void), (0 as i32), (2664u64));
    (req).ipa_stats_type = (1 as i32);
    rc = ipa3_qmi_get_data_stats((((&raw mut (req))) as *mut ipa_get_data_stats_req_msg_v01), resp);
    if (rc) != 0 {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d ipa3_qmi_get_data_stats failed: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_get_stats_and_update\0".as_ptr()) as *const u8), (4189 as i32), rc) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ipa3_qmi_get_data_stats failed: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_get_stats_and_update\0".as_ptr()) as *const u8), (4189 as i32), rc);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ipa3_qmi_get_data_stats failed: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_get_stats_and_update\0".as_ptr()) as *const u8), (4189 as i32), rc);
                }
            }
        }
        kfree(((resp) as *const core::ffi::c_void));
        return;
    }
    memset((((((&raw mut (msg_meta))) as *mut ipa_msg_meta)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    (msg_meta).msg_type = (((21 as i32)) as u8);
    (msg_meta).msg_len = (((2664u64)) as u16);
    rc = ipa_send_msg((((&raw mut (msg_meta))) as *mut ipa_msg_meta), ((resp) as *mut core::ffi::c_void), Some(rmnet_ipa_free_msg));
    if (rc) != 0 {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d ipa_send_msg failed: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_get_stats_and_update\0".as_ptr()) as *const u8), (4199 as i32), rc) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ipa_send_msg failed: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_get_stats_and_update\0".as_ptr()) as *const u8), (4199 as i32), rc);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ipa_send_msg failed: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_get_stats_and_update\0".as_ptr()) as *const u8), (4199 as i32), rc);
                }
            }
        }
        kfree(((resp) as *const core::ffi::c_void));
        return;
    }
}

// source line 4212
unsafe extern "C" fn tethering_stats_poll_queue(mut work: *mut work_struct) {
    rmnet_ipa_get_stats_and_update();
    if (((ipa3_rmnet_ctx).polling_interval) != ((0 as u64))) {
        schedule_delayed_work((((&raw mut (ipa_tether_stats_poll_wakequeue_work))) as *mut delayed_work), msecs_to_jiffies((((((ipa3_rmnet_ctx).polling_interval).wrapping_mul((((1000 as i32)) as u64)))) as u32)));
    }
}

// source line 4228
unsafe extern "C" fn rmnet_ipa_get_network_stats_and_update() {
    let mut req: ipa_get_apn_data_stats_req_msg_v01 = core::mem::zeroed::<ipa_get_apn_data_stats_req_msg_v01>();
    let mut resp: *mut ipa_get_apn_data_stats_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_get_apn_data_stats_resp_msg_v01);
    let mut msg_meta: ipa_msg_meta = core::mem::zeroed::<ipa_msg_meta>();
    let mut rc: i32 = 0 as i32;
    resp = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((336u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((336u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_get_apn_data_stats_resp_msg_v01);
    if (!(!(resp).is_null())) {
        return;
    }
    memset((((((&raw mut (req))) as *mut ipa_get_apn_data_stats_req_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (40u64));
    memset(((resp) as *mut core::ffi::c_void), (0 as i32), (336u64));
    (req).mux_id_list_valid = (((1 as i32)) as u8);
    (req).mux_id_list_len = (((1 as i32)) as u32);
    (*((((&raw mut (req).mux_id_list)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (ipa3_rmnet_ctx).metered_mux_id;
    rc = ipa3_qmi_get_network_stats((((&raw mut (req))) as *mut ipa_get_apn_data_stats_req_msg_v01), resp);
    if (rc) != 0 {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d ipa3_qmi_get_network_stats failed: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_get_network_stats_and_update\0".as_ptr()) as *const u8), (4249 as i32), rc) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ipa3_qmi_get_network_stats failed: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_get_network_stats_and_update\0".as_ptr()) as *const u8), (4249 as i32), rc);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ipa3_qmi_get_network_stats failed: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_get_network_stats_and_update\0".as_ptr()) as *const u8), (4249 as i32), rc);
                }
            }
        }
        kfree(((resp) as *const core::ffi::c_void));
        return;
    }
    memset((((((&raw mut (msg_meta))) as *mut ipa_msg_meta)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    (msg_meta).msg_type = (((22 as i32)) as u8);
    (msg_meta).msg_len = (((336u64)) as u16);
    rc = ipa_send_msg((((&raw mut (msg_meta))) as *mut ipa_msg_meta), ((resp) as *mut core::ffi::c_void), Some(rmnet_ipa_free_msg));
    if (rc) != 0 {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d ipa_send_msg failed: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_get_network_stats_and_update\0".as_ptr()) as *const u8), (4259 as i32), rc) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ipa_send_msg failed: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_get_network_stats_and_update\0".as_ptr()) as *const u8), (4259 as i32), rc);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ipa_send_msg failed: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_get_network_stats_and_update\0".as_ptr()) as *const u8), (4259 as i32), rc);
                }
            }
        }
        kfree(((resp) as *const core::ffi::c_void));
        return;
    }
}

// source line 4271
unsafe extern "C" fn rmnet_ipa_send_quota_reach_ind(mut is_warning_limit: bool) {
    let mut msg_meta: ipa_msg_meta = core::mem::zeroed::<ipa_msg_meta>();
    let mut rc: i32 = 0 as i32;
    memset((((((&raw mut (msg_meta))) as *mut ipa_msg_meta)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    if (!(is_warning_limit)) {
        (msg_meta).msg_type = (((23 as i32)) as u8);
    } else {
        (msg_meta).msg_type = (((48 as i32)) as u8);
    }
    rc = ipa_send_msg((((&raw mut (msg_meta))) as *mut ipa_msg_meta), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u32)>::None));
    if (rc) != 0 {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d ipa_send_msg failed: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_send_quota_reach_ind\0".as_ptr()) as *const u8), (4285 as i32), rc) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ipa_send_msg failed: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_send_quota_reach_ind\0".as_ptr()) as *const u8), (4285 as i32), rc);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ipa_send_msg failed: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_send_quota_reach_ind\0".as_ptr()) as *const u8), (4285 as i32), rc);
                }
            }
        }
        return;
    }
}

// source line 4302
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_ipa3_poll_tethering_stats(mut data: *mut wan_ioctl_poll_tethering_stats) -> i32 {
    let mut stop_req: ipa_stop_data_usage_quota_req_msg_v01 = core::mem::zeroed::<ipa_stop_data_usage_quota_req_msg_v01>();
    memset((((((&raw mut (stop_req))) as *mut ipa_stop_data_usage_quota_req_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    (ipa3_rmnet_ctx).polling_interval = (*(data)).polling_interval_secs;
    cancel_delayed_work_sync((((&raw mut (ipa_tether_stats_poll_wakequeue_work))) as *mut delayed_work));
    if (((ipa3_rmnet_ctx).polling_interval) == ((0 as u64))) {
        (stop_req).is_quota_limit_valid = (((1 as i32)) as u8);
        (stop_req).is_quota_limit = (((1 as i32)) as u8);
        ipa3_qmi_stop_data_quota((((&raw mut (stop_req))) as *mut ipa_stop_data_usage_quota_req_msg_v01));
        rmnet_ipa_get_network_stats_and_update();
        rmnet_ipa_get_stats_and_update();
        return (0 as i32);
    }
    schedule_delayed_work((((&raw mut (ipa_tether_stats_poll_wakequeue_work))) as *mut delayed_work), (0 as u64));
    return (0 as i32);
}

// source line 4342
unsafe extern "C" fn rmnet_ipa3_set_data_quota_modem(mut data: *mut wan_ioctl_set_data_quota) -> i32 {
    let mut mux_id: u32 = 0 as u32;
    let mut index: i32 = 0 as i32;
    let mut req: ipa_set_data_usage_quota_req_msg_v01 = core::mem::zeroed::<ipa_set_data_usage_quota_req_msg_v01>();
    let mut stop_req: ipa_stop_data_usage_quota_req_msg_v01 = core::mem::zeroed::<ipa_stop_data_usage_quota_req_msg_v01>();
    memset((((((&raw mut (stop_req))) as *mut ipa_stop_data_usage_quota_req_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    if (!(((*(data)).set_quota) != 0)) {
        (stop_req).is_quota_limit_valid = (((1 as i32)) as u8);
        (stop_req).is_quota_limit = (((1 as i32)) as u8);
        ipa3_qmi_stop_data_quota((((&raw mut (stop_req))) as *mut ipa_stop_data_usage_quota_req_msg_v01));
    }
    (*((((&raw mut (*(data)).interface_name)) as *mut u8)).wrapping_offset(((15 as i32)) as isize)) = (0 as u8);
    index = find_vchannel_name_index((((((&raw mut (*(data)).interface_name)) as *mut u8)) as *const u8));
    {
        { {
}
_printk(((b"\x013ipa-wan %s:%d iface name %s, quota %lu\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_data_quota_modem\0".as_ptr()) as *const u8), (4366 as i32), (((&raw mut (*(data)).interface_name)) as *mut u8), (*(data)).quota_mbytes) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d iface name %s, quota %lu\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_data_quota_modem\0".as_ptr()) as *const u8), (4366 as i32), (((&raw mut (*(data)).interface_name)) as *mut u8), (*(data)).quota_mbytes);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d iface name %s, quota %lu\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_data_quota_modem\0".as_ptr()) as *const u8), (4366 as i32), (((&raw mut (*(data)).interface_name)) as *mut u8), (*(data)).quota_mbytes);
            }
        }
    }
    if ((index) == ((15 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d %s is an invalid iface name\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_data_quota_modem\0".as_ptr()) as *const u8), (4370 as i32), (((&raw mut (*(data)).interface_name)) as *mut u8)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d %s is an invalid iface name\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_data_quota_modem\0".as_ptr()) as *const u8), (4370 as i32), (((&raw mut (*(data)).interface_name)) as *mut u8));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d %s is an invalid iface name\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_data_quota_modem\0".as_ptr()) as *const u8), (4370 as i32), (((&raw mut (*(data)).interface_name)) as *mut u8));
                }
            }
        }
        return ((19 as i32)).wrapping_neg();
    }
    mux_id = ((*((((&raw mut (*(rmnet_ipa3_ctx)).mux_channel)) as *mut ipa3_rmnet_mux_val)).wrapping_offset((index) as isize))).mux_id;
    (ipa3_rmnet_ctx).metered_mux_id = mux_id;
    memset((((((&raw mut (req))) as *mut ipa_set_data_usage_quota_req_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (272u64));
    (req).apn_quota_list_valid = (((1 as i32)) as u8);
    (req).apn_quota_list_len = (((1 as i32)) as u32);
    ((*((((&raw mut (req).apn_quota_list)) as *mut ipa_data_usage_quota_info_type_v01)).wrapping_offset(((0 as i32)) as isize))).mux_id = mux_id;
    ((*((((&raw mut (req).apn_quota_list)) as *mut ipa_data_usage_quota_info_type_v01)).wrapping_offset(((0 as i32)) as isize))).num_Mbytes = (*(data)).quota_mbytes;
    return ipa3_qmi_set_data_quota((((&raw mut (req))) as *mut ipa_set_data_usage_quota_req_msg_v01));
}

// source line 4401
unsafe extern "C" fn rmnet_ipa3_set_data_quota_warning_modem(mut data: *mut wan_ioctl_set_data_quota_warning) -> i32 {
    let mut mux_id: u32 = 0 as u32;
    let mut index: i32 = 0 as i32;
    let mut req: ipa_set_data_usage_quota_req_msg_v01 = core::mem::zeroed::<ipa_set_data_usage_quota_req_msg_v01>();
    let mut stop_req: ipa_stop_data_usage_quota_req_msg_v01 = core::mem::zeroed::<ipa_stop_data_usage_quota_req_msg_v01>();
    (*((((&raw mut (*(data)).interface_name)) as *mut u8)).wrapping_offset(((15 as i32)) as isize)) = (0 as u8);
    index = find_vchannel_name_index((((((&raw mut (*(data)).interface_name)) as *mut u8)) as *const u8));
    {
        { {
}
_printk(((b"\x013ipa-wan %s:%d iface name %s, quota %lu, warning %lu\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_data_quota_warning_modem\0".as_ptr()) as *const u8), (4417 as i32), (((&raw mut (*(data)).interface_name)) as *mut u8), (*(data)).quota_mbytes, (*(data)).warning_mbytes) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d iface name %s, quota %lu, warning %lu\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_data_quota_warning_modem\0".as_ptr()) as *const u8), (4417 as i32), (((&raw mut (*(data)).interface_name)) as *mut u8), (*(data)).quota_mbytes, (*(data)).warning_mbytes);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d iface name %s, quota %lu, warning %lu\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_data_quota_warning_modem\0".as_ptr()) as *const u8), (4417 as i32), (((&raw mut (*(data)).interface_name)) as *mut u8), (*(data)).quota_mbytes, (*(data)).warning_mbytes);
            }
        }
    }
    if ((index) == ((15 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d %s is an invalid iface name\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_data_quota_warning_modem\0".as_ptr()) as *const u8), (4421 as i32), (((&raw mut (*(data)).interface_name)) as *mut u8)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d %s is an invalid iface name\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_data_quota_warning_modem\0".as_ptr()) as *const u8), (4421 as i32), (((&raw mut (*(data)).interface_name)) as *mut u8));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d %s is an invalid iface name\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_data_quota_warning_modem\0".as_ptr()) as *const u8), (4421 as i32), (((&raw mut (*(data)).interface_name)) as *mut u8));
                }
            }
        }
        return ((19 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (stop_req))) as *mut ipa_stop_data_usage_quota_req_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    if (((!(((*(data)).set_quota) != 0))) || ((!(((*(data)).set_warning) != 0)))) {
        if (!(((*(data)).set_quota) != 0)) {
            (stop_req).is_quota_limit_valid = (((1 as i32)) as u8);
            (stop_req).is_quota_limit = (((1 as i32)) as u8);
        }
        if (!(((*(data)).set_warning) != 0)) {
            (stop_req).is_warning_limit_valid = (((1 as i32)) as u8);
            (stop_req).is_warning_limit = (((1 as i32)) as u8);
        }
        ipa3_qmi_stop_data_quota((((&raw mut (stop_req))) as *mut ipa_stop_data_usage_quota_req_msg_v01));
    }
    mux_id = ((*((((&raw mut (*(rmnet_ipa3_ctx)).mux_channel)) as *mut ipa3_rmnet_mux_val)).wrapping_offset((index) as isize))).mux_id;
    (ipa3_rmnet_ctx).metered_mux_id = mux_id;
    memset((((((&raw mut (req))) as *mut ipa_set_data_usage_quota_req_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (272u64));
    if ((((((*(data)).set_quota) as i32)) != 0) && ((((*(data)).quota_mbytes) != ((0 as u64))))) {
        (req).apn_quota_list_valid = (((1 as i32)) as u8);
        (req).apn_quota_list_len = (((1 as i32)) as u32);
        ((*((((&raw mut (req).apn_quota_list)) as *mut ipa_data_usage_quota_info_type_v01)).wrapping_offset(((0 as i32)) as isize))).mux_id = mux_id;
        ((*((((&raw mut (req).apn_quota_list)) as *mut ipa_data_usage_quota_info_type_v01)).wrapping_offset(((0 as i32)) as isize))).num_Mbytes = (*(data)).quota_mbytes;
    }
    if ((((((*(data)).set_warning) as i32)) != 0) && ((((*(data)).warning_mbytes) != ((0 as u64))))) {
        (req).apn_warning_list_valid = (((1 as i32)) as u8);
        (req).apn_warning_list_len = (((1 as i32)) as u32);
        ((*((((&raw mut (req).apn_warning_list)) as *mut ipa_data_usage_quota_info_type_v01)).wrapping_offset(((0 as i32)) as isize))).mux_id = mux_id;
        ((*((((&raw mut (req).apn_warning_list)) as *mut ipa_data_usage_quota_info_type_v01)).wrapping_offset(((0 as i32)) as isize))).num_Mbytes = (*(data)).warning_mbytes;
    }
    return ipa3_qmi_set_data_quota((((&raw mut (req))) as *mut ipa_set_data_usage_quota_req_msg_v01));
}

// source line 4462
unsafe extern "C" fn rmnet_ipa3_set_data_quota_wifi(mut data: *mut wan_ioctl_set_data_quota) -> i32 {
    let mut wifi_quota: ipa_set_wifi_quota = core::mem::zeroed::<ipa_set_wifi_quota>();
    let mut rc: i32 = (0 as i32);
    memset((((((&raw mut (wifi_quota))) as *mut ipa_set_wifi_quota)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    (wifi_quota).set_quota = (*(data)).set_quota;
    (wifi_quota).quota_bytes = (*(data)).quota_mbytes;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d iface name %s, quota %lu\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_data_quota_wifi\0".as_ptr()) as *const u8), (4471 as i32), (((&raw mut (*(data)).interface_name)) as *mut u8), (*(data)).quota_mbytes);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d iface name %s, quota %lu\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_data_quota_wifi\0".as_ptr()) as *const u8), (4471 as i32), (((&raw mut (*(data)).interface_name)) as *mut u8), (*(data)).quota_mbytes);
            }
        }
    }
    if ((((((ipa3_ctx_get_type((0 as u32))) >= ((17 as i32)))) && (((ipa3_ctx_get_type((0 as u32))) != ((20 as i32)))))) && (((ipa3_ctx_get_type((0 as u32))) != ((23 as i32))))) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d use ipa-uc for quota\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_data_quota_wifi\0".as_ptr()) as *const u8), (4476 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d use ipa-uc for quota\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_data_quota_wifi\0".as_ptr()) as *const u8), (4476 as i32));
                    }
                }
            }
        }
        rc = ipa3_uc_quota_monitor((((*(data)).set_quota) as u64));
    } else {
        rc = ipa3_set_wlan_quota((((&raw mut (wifi_quota))) as *mut ipa_set_wifi_quota));
        if (!(((wifi_quota).set_valid) != 0)) {
            rc = ((14 as i32)).wrapping_neg();
        }
    }
    return rc;
}

// source line 4500
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_ipa3_set_data_quota(mut data: *mut wan_ioctl_set_data_quota) -> i32 {
    let mut upstream_type: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    (*((((&raw mut (*(data)).interface_name)) as *mut u8)).wrapping_offset(((15 as i32)) as isize)) = (0 as u8);
    upstream_type = find_upstream_type((((((&raw mut (*(data)).interface_name)) as *mut u8)) as *const u8));
    if ((upstream_type) == ((((3 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Wrong interface_name name %s\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_data_quota\0".as_ptr()) as *const u8), (4513 as i32), (((&raw mut (*(data)).interface_name)) as *mut u8)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Wrong interface_name name %s\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_data_quota\0".as_ptr()) as *const u8), (4513 as i32), (((&raw mut (*(data)).interface_name)) as *mut u8));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Wrong interface_name name %s\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_data_quota\0".as_ptr()) as *const u8), (4513 as i32), (((&raw mut (*(data)).interface_name)) as *mut u8));
                }
            }
        }
    } else {
        if ((upstream_type) == ((((2 as i32)) as u32))) {
            rc = rmnet_ipa3_set_data_quota_wifi(data);
            if (rc) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d set quota on wifi failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_data_quota\0".as_ptr()) as *const u8), (4517 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d set quota on wifi failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_data_quota\0".as_ptr()) as *const u8), (4517 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d set quota on wifi failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_data_quota\0".as_ptr()) as *const u8), (4517 as i32));
                        }
                    }
                }
                return rc;
            }
        } else {
            rc = rmnet_ipa3_set_data_quota_modem(data);
            if (rc) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d set quota on modem failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_data_quota\0".as_ptr()) as *const u8), (4523 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d set quota on modem failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_data_quota\0".as_ptr()) as *const u8), (4523 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d set quota on modem failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_data_quota\0".as_ptr()) as *const u8), (4523 as i32));
                        }
                    }
                }
                return rc;
            }
        }
    }
    return rc;
}

// source line 4544
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_ipa3_set_data_quota_warning(mut data: *mut wan_ioctl_set_data_quota_warning) -> i32 {
    let mut upstream_type: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    (*((((&raw mut (*(data)).interface_name)) as *mut u8)).wrapping_offset(((15 as i32)) as isize)) = (0 as u8);
    upstream_type = find_upstream_type((((((&raw mut (*(data)).interface_name)) as *mut u8)) as *const u8));
    if ((upstream_type) == ((((3 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Wrong interface_name name %s\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_data_quota_warning\0".as_ptr()) as *const u8), (4560 as i32), (((&raw mut (*(data)).interface_name)) as *mut u8)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Wrong interface_name name %s\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_data_quota_warning\0".as_ptr()) as *const u8), (4560 as i32), (((&raw mut (*(data)).interface_name)) as *mut u8));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Wrong interface_name name %s\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_data_quota_warning\0".as_ptr()) as *const u8), (4560 as i32), (((&raw mut (*(data)).interface_name)) as *mut u8));
                }
            }
        }
    } else {
        if ((upstream_type) == ((((2 as i32)) as u32))) {
            rc = rmnet_ipa3_set_data_quota_wifi(((data) as *mut wan_ioctl_set_data_quota));
            if (rc) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d set quota and warning on wifi failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_data_quota_warning\0".as_ptr()) as *const u8), (4568 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d set quota and warning on wifi failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_data_quota_warning\0".as_ptr()) as *const u8), (4568 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d set quota and warning on wifi failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_data_quota_warning\0".as_ptr()) as *const u8), (4568 as i32));
                        }
                    }
                }
                return rc;
            }
        } else {
            rc = rmnet_ipa3_set_data_quota_warning_modem(data);
            if (rc) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d set quota and warning on modem failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_data_quota_warning\0".as_ptr()) as *const u8), (4574 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d set quota and warning on modem failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_data_quota_warning\0".as_ptr()) as *const u8), (4574 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d set quota and warning on modem failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_data_quota_warning\0".as_ptr()) as *const u8), (4574 as i32));
                        }
                    }
                }
                return rc;
            }
        }
    }
    return rc;
}

// source line 4594
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_ipa3_set_tether_client_pipe(mut data: *mut wan_ioctl_set_tether_client_pipe) -> i32 {
    let mut number: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    if (((((*(data)).ul_src_pipe_len) > ((((20 as i32)) as u32)))) || ((((*(data)).ul_src_pipe_len) < ((0 as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d UL src pipes %d exceeding max %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_tether_client_pipe\0".as_ptr()) as *const u8), (4604 as i32), (*(data)).ul_src_pipe_len, (20 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d UL src pipes %d exceeding max %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_tether_client_pipe\0".as_ptr()) as *const u8), (4604 as i32), (*(data)).ul_src_pipe_len, (20 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d UL src pipes %d exceeding max %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_tether_client_pipe\0".as_ptr()) as *const u8), (4604 as i32), (*(data)).ul_src_pipe_len, (20 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (((((*(data)).dl_dst_pipe_len) > ((((20 as i32)) as u32)))) || ((((*(data)).dl_dst_pipe_len) < ((0 as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d DL dst pipes %d exceeding max %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_tether_client_pipe\0".as_ptr()) as *const u8), (4612 as i32), (*(data)).dl_dst_pipe_len, (20 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d DL dst pipes %d exceeding max %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_tether_client_pipe\0".as_ptr()) as *const u8), (4612 as i32), (*(data)).dl_dst_pipe_len, (20 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d DL dst pipes %d exceeding max %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_tether_client_pipe\0".as_ptr()) as *const u8), (4612 as i32), (*(data)).dl_dst_pipe_len, (20 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d client %d, UL %d, DL %d, reset %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_tether_client_pipe\0".as_ptr()) as *const u8), (4620 as i32), (*(data)).ipa_client, (*(data)).ul_src_pipe_len, (*(data)).dl_dst_pipe_len, (((*(data)).reset_client) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d client %d, UL %d, DL %d, reset %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_tether_client_pipe\0".as_ptr()) as *const u8), (4620 as i32), (*(data)).ipa_client, (*(data)).ul_src_pipe_len, (*(data)).dl_dst_pipe_len, (((*(data)).reset_client) as i32));
            }
        }
    }
    number = (((*(data)).ul_src_pipe_len) as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (number))) { break '__kf_loop_1; }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d UL index-%d pipe %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_tether_client_pipe\0".as_ptr()) as *const u8), (4624 as i32), i, (*((((&raw mut (*(data)).ul_src_pipe_list)) as *mut u32)).wrapping_offset((i) as isize)));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d UL index-%d pipe %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_tether_client_pipe\0".as_ptr()) as *const u8), (4624 as i32), i, (*((((&raw mut (*(data)).ul_src_pipe_list)) as *mut u32)).wrapping_offset((i) as isize)));
                    }
                }
            }
            if ((*(data)).reset_client) != 0 {
                ipa3_set_client((((*((((&raw mut (*(data)).ul_src_pipe_list)) as *mut u32)).wrapping_offset((i) as isize))) as i32), (0 as u32), ((0 as i32)) != 0);
            } else {
                ipa3_set_client((((*((((&raw mut (*(data)).ul_src_pipe_list)) as *mut u32)).wrapping_offset((i) as isize))) as i32), (*(data)).ipa_client, ((1 as i32)) != 0);
            }
        }
    }
    number = (((*(data)).dl_dst_pipe_len) as i32);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (number))) { break '__kf_loop_2; }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d DL index-%d pipe %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_tether_client_pipe\0".as_ptr()) as *const u8), (4635 as i32), i, (*((((&raw mut (*(data)).dl_dst_pipe_list)) as *mut u32)).wrapping_offset((i) as isize)));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d DL index-%d pipe %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_tether_client_pipe\0".as_ptr()) as *const u8), (4635 as i32), i, (*((((&raw mut (*(data)).dl_dst_pipe_list)) as *mut u32)).wrapping_offset((i) as isize)));
                    }
                }
            }
            if ((*(data)).reset_client) != 0 {
                ipa3_set_client((((*((((&raw mut (*(data)).dl_dst_pipe_list)) as *mut u32)).wrapping_offset((i) as isize))) as i32), (0 as u32), ((0 as i32)) != 0);
            } else {
                ipa3_set_client((((*((((&raw mut (*(data)).dl_dst_pipe_list)) as *mut u32)).wrapping_offset((i) as isize))) as i32), (*(data)).ipa_client, ((0 as i32)) != 0);
            }
        }
    }
    return (0 as i32);
}

// source line 4646
unsafe extern "C" fn rmnet_ipa3_query_tethering_stats_wifi(mut data: *mut wan_ioctl_query_tether_stats, mut reset: bool) -> i32 {
    let mut sap_stats: *mut ipa_get_wdi_sap_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_get_wdi_sap_stats);
    let mut rc: i32 = 0 as i32;
    sap_stats = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((72u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((72u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_get_wdi_sap_stats);
    if (!(!(sap_stats).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    memset(((sap_stats) as *mut core::ffi::c_void), (0 as i32), (72u64));
    (*(sap_stats)).reset_stats = ((reset) as u8);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d reset the pipe stats %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_wifi\0".as_ptr()) as *const u8), (4660 as i32), (((*(sap_stats)).reset_stats) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d reset the pipe stats %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_wifi\0".as_ptr()) as *const u8), (4660 as i32), (((*(sap_stats)).reset_stats) as i32));
            }
        }
    }
    rc = ipa3_get_wlan_stats(sap_stats);
    if (rc) != 0 {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"rmnet_ipa3_query_tethering_stats_wifi\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d can't get ipa3_get_wlan_stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_wifi\0".as_ptr()) as *const u8), (4664 as i32)) };
}
 };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d can't get ipa3_get_wlan_stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_wifi\0".as_ptr()) as *const u8), (4664 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d can't get ipa3_get_wlan_stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_wifi\0".as_ptr()) as *const u8), (4664 as i32));
                }
            }
        }
        kfree(((sap_stats) as *const core::ffi::c_void));
        return rc;
    } else {
        if ((data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wan_ioctl_query_tether_stats))) {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d only reset wlan stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_wifi\0".as_ptr()) as *const u8), (4668 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d only reset wlan stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_wifi\0".as_ptr()) as *const u8), (4668 as i32));
                    }
                }
            }
            kfree(((sap_stats) as *const core::ffi::c_void));
            return (0 as i32);
        }
    }
    if ((*(sap_stats)).stats_valid) != 0 {
        (*(data)).ipv4_tx_packets = (*(sap_stats)).ipv4_tx_packets;
        (*(data)).ipv4_tx_bytes = (*(sap_stats)).ipv4_tx_bytes;
        (*(data)).ipv4_rx_packets = (*(sap_stats)).ipv4_rx_packets;
        (*(data)).ipv4_rx_bytes = (*(sap_stats)).ipv4_rx_bytes;
        (*(data)).ipv6_tx_packets = (*(sap_stats)).ipv6_tx_packets;
        (*(data)).ipv6_tx_bytes = (*(sap_stats)).ipv6_tx_bytes;
        (*(data)).ipv6_rx_packets = (*(sap_stats)).ipv6_rx_packets;
        (*(data)).ipv6_rx_bytes = (*(sap_stats)).ipv6_rx_bytes;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d v4_rx_p(%lu) v6_rx_p(%lu) v4_rx_b(%lu) v6_rx_b(%lu)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_wifi\0".as_ptr()) as *const u8), (4688 as i32), (*(data)).ipv4_rx_packets, (*(data)).ipv6_rx_packets, (*(data)).ipv4_rx_bytes, (*(data)).ipv6_rx_bytes);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d v4_rx_p(%lu) v6_rx_p(%lu) v4_rx_b(%lu) v6_rx_b(%lu)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_wifi\0".as_ptr()) as *const u8), (4688 as i32), (*(data)).ipv4_rx_packets, (*(data)).ipv6_rx_packets, (*(data)).ipv4_rx_bytes, (*(data)).ipv6_rx_bytes);
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d tx_p_v4(%lu)v6(%lu)tx_b_v4(%lu) v6(%lu)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_wifi\0".as_ptr()) as *const u8), (4693 as i32), (*(data)).ipv4_tx_packets, (*(data)).ipv6_tx_packets, (*(data)).ipv4_tx_bytes, (*(data)).ipv6_tx_bytes);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d tx_p_v4(%lu)v6(%lu)tx_b_v4(%lu) v6(%lu)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_wifi\0".as_ptr()) as *const u8), (4693 as i32), (*(data)).ipv4_tx_packets, (*(data)).ipv6_tx_packets, (*(data)).ipv4_tx_bytes, (*(data)).ipv6_tx_bytes);
            }
        }
    }
    kfree(((sap_stats) as *const core::ffi::c_void));
    return rc;
}

// source line 4699
unsafe extern "C" fn rmnet_ipa3_query_tethering_stats_modem(mut data: *mut wan_ioctl_query_tether_stats, mut reset: bool) -> i32 {
    let mut req: *mut ipa_get_data_stats_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_get_data_stats_req_msg_v01);
    let mut resp: *mut ipa_get_data_stats_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_get_data_stats_resp_msg_v01);
    let mut pipe_len: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut stat_ptr: *mut ipa_pipe_stats_info_type_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pipe_stats_info_type_v01);
    req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((8u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((8u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_get_data_stats_req_msg_v01);
    if (!(!(req).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    resp = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((2664u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((2664u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_get_data_stats_resp_msg_v01);
    if (!(!(resp).is_null())) {
        kfree(((req) as *const core::ffi::c_void));
        return ((12 as i32)).wrapping_neg();
    }
    memset(((req) as *mut core::ffi::c_void), (0 as i32), (8u64));
    memset(((resp) as *mut core::ffi::c_void), (0 as i32), (2664u64));
    (*(req)).ipa_stats_type = (1 as i32);
    if reset {
        (*(req)).reset_stats_valid = (((1 as i32)) as u8);
        (*(req)).reset_stats = (((1 as i32)) as u8);
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d reset the pipe stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_modem\0".as_ptr()) as *const u8), (4725 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d reset the pipe stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_modem\0".as_ptr()) as *const u8), (4725 as i32));
                }
            }
        }
    }
    rc = ipa3_qmi_get_data_stats(req, resp);
    if (rc) != 0 {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d can't get ipa_qmi_get_data_stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_modem\0".as_ptr()) as *const u8), (4730 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d can't get ipa_qmi_get_data_stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_modem\0".as_ptr()) as *const u8), (4730 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d can't get ipa_qmi_get_data_stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_modem\0".as_ptr()) as *const u8), (4730 as i32));
                }
            }
        }
        kfree(((req) as *const core::ffi::c_void));
        kfree(((resp) as *const core::ffi::c_void));
        return rc;
    } else {
        if ((data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wan_ioctl_query_tether_stats))) {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d only reset modem stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_modem\0".as_ptr()) as *const u8), (4735 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d only reset modem stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_modem\0".as_ptr()) as *const u8), (4735 as i32));
                    }
                }
            }
            kfree(((req) as *const core::ffi::c_void));
            kfree(((resp) as *const core::ffi::c_void));
            return (0 as i32);
        }
    }
    if ((*(resp)).dl_dst_pipe_stats_list_valid) != 0 {
        {
            pipe_len = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pipe_len; let __nv = (__old).wrapping_add(1); pipe_len = __nv; __old }; }
                if !(((((pipe_len) as u32)) < ((*(resp)).dl_dst_pipe_stats_list_len))) { break '__kf_loop_1; }
                stat_ptr = (((((((&raw mut (*(resp)).dl_dst_pipe_stats_list)) as *mut ipa_pipe_stats_info_type_v01)).wrapping_offset((pipe_len) as isize))) as *mut ipa_pipe_stats_info_type_v01);
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Check entry(%d) dl_dst_pipe(%d)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_modem\0".as_ptr()) as *const u8), (4749 as i32), pipe_len, (*(stat_ptr)).pipe_index);
                        }
                    }
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d dl_p_v4(%lu)v6(%lu)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_modem\0".as_ptr()) as *const u8), (4753 as i32), (*(stat_ptr)).num_ipv4_packets, (*(stat_ptr)).num_ipv6_packets);
                        }
                    }
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d dl_b_v4(%lu)v6(%lu)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_modem\0".as_ptr()) as *const u8), (4756 as i32), (*(stat_ptr)).num_ipv4_bytes, (*(stat_ptr)).num_ipv6_bytes);
                        }
                    }
                }
                if ((((ipa3_get_client_uplink((((*(stat_ptr)).pipe_index) as i32))) as i32)) == ((0 as i32))) {
                    if (((*(data)).ipa_client) == (ipa3_get_client((((*(stat_ptr)).pipe_index) as i32)))) {
                        { let __lp = ((&raw mut (*(data)).ipv4_rx_packets)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*(stat_ptr)).num_ipv4_packets); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (*(data)).ipv6_rx_packets)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*(stat_ptr)).num_ipv6_packets); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (*(data)).ipv4_rx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*(stat_ptr)).num_ipv4_bytes); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (*(data)).ipv6_rx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*(stat_ptr)).num_ipv6_bytes); *__lp = __nv; __nv };
                    }
                }
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d v4_rx_p(%lu) v6_rx_p(%lu) v4_rx_b(%lu) v6_rx_b(%lu)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_modem\0".as_ptr()) as *const u8), (4778 as i32), (*(data)).ipv4_rx_packets, (*(data)).ipv6_rx_packets, (*(data)).ipv4_rx_bytes, (*(data)).ipv6_rx_bytes);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d v4_rx_p(%lu) v6_rx_p(%lu) v4_rx_b(%lu) v6_rx_b(%lu)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_modem\0".as_ptr()) as *const u8), (4778 as i32), (*(data)).ipv4_rx_packets, (*(data)).ipv6_rx_packets, (*(data)).ipv4_rx_bytes, (*(data)).ipv6_rx_bytes);
            }
        }
    }
    if ((*(resp)).ul_src_pipe_stats_list_valid) != 0 {
        {
            pipe_len = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = pipe_len; let __nv = (__old).wrapping_add(1); pipe_len = __nv; __old }; }
                if !(((((pipe_len) as u32)) < ((*(resp)).ul_src_pipe_stats_list_len))) { break '__kf_loop_2; }
                stat_ptr = (((((((&raw mut (*(resp)).ul_src_pipe_stats_list)) as *mut ipa_pipe_stats_info_type_v01)).wrapping_offset((pipe_len) as isize))) as *mut ipa_pipe_stats_info_type_v01);
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Check entry(%d) ul_dst_pipe(%d)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_modem\0".as_ptr()) as *const u8), (4787 as i32), pipe_len, (*(stat_ptr)).pipe_index);
                        }
                    }
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ul_p_v4(%lu)v6(%lu)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_modem\0".as_ptr()) as *const u8), (4791 as i32), (*(stat_ptr)).num_ipv4_packets, (*(stat_ptr)).num_ipv6_packets);
                        }
                    }
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ul_b_v4(%lu)v6(%lu)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_modem\0".as_ptr()) as *const u8), (4794 as i32), (*(stat_ptr)).num_ipv4_bytes, (*(stat_ptr)).num_ipv6_bytes);
                        }
                    }
                }
                if ((((ipa3_get_client_uplink((((*(stat_ptr)).pipe_index) as i32))) as i32)) == ((1 as i32))) {
                    if (((*(data)).ipa_client) == (ipa3_get_client((((*(stat_ptr)).pipe_index) as i32)))) {
                        { let __lp = ((&raw mut (*(data)).ipv4_tx_packets)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*(stat_ptr)).num_ipv4_packets); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (*(data)).ipv6_tx_packets)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*(stat_ptr)).num_ipv6_packets); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (*(data)).ipv4_tx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*(stat_ptr)).num_ipv4_bytes); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (*(data)).ipv6_tx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*(stat_ptr)).num_ipv6_bytes); *__lp = __nv; __nv };
                    }
                }
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d tx_p_v4(%lu)v6(%lu)tx_b_v4(%lu) v6(%lu)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_modem\0".as_ptr()) as *const u8), (4816 as i32), (*(data)).ipv4_tx_packets, (*(data)).ipv6_tx_packets, (*(data)).ipv4_tx_bytes, (*(data)).ipv6_tx_bytes);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d tx_p_v4(%lu)v6(%lu)tx_b_v4(%lu) v6(%lu)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_modem\0".as_ptr()) as *const u8), (4816 as i32), (*(data)).ipv4_tx_packets, (*(data)).ipv6_tx_packets, (*(data)).ipv4_tx_bytes, (*(data)).ipv6_tx_bytes);
            }
        }
    }
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return (0 as i32);
}

// source line 4822
#[inline(always)]
unsafe extern "C" fn rmnet_ipa3_get_wigig_cons(mut idx: i32) -> u32 {
    match ((idx) as i128) {
        0 => '__kf_sw_1: {
            return (((87 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            return (((89 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((91 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((93 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa-wan %s:%d invalid index %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_get_wigig_cons\0".as_ptr()) as *const u8), (4834 as i32), idx) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d invalid index %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_get_wigig_cons\0".as_ptr()) as *const u8), (4834 as i32), idx);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d invalid index %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_get_wigig_cons\0".as_ptr()) as *const u8), (4834 as i32), idx);
                    }
                }
            }
            return (((134 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 4839
#[inline(always)]
unsafe extern "C" fn rmnet_ipa3_get_max_wigig_clnt() -> i32 {
    match (((*(ipa3_ctx)).ipa_hw_type) as i128) {
        24 => '__kf_sw_1: {
            return (3 as i32);
        },
        20 | 23 => '__kf_sw_1: {
            return (0 as i32);
        },
        _ => '__kf_sw_1: {
            return (4 as i32);
        },
    }
    0 as i32
}

// source line 4852
unsafe extern "C" fn rmnet_ipa3_query_tethering_stats_hw(mut data: *mut wan_ioctl_query_tether_stats, mut reset: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut index: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut con_stats: *mut ipa_quota_stats_all = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_quota_stats_all);
    let mut wlan_client: u32 = 0 as u32;
    let mut ep_idx: i32 = 0 as i32;
    let mut wlan_ep_idx: i32 = 0 as i32;
    let mut usb_ep_idx: i32 = 0 as i32;
    let mut max_wigig_clnts: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut wigig_client: u32 = 0 as u32;
    let mut wigig_client__1: u32 = 0 as u32;
    let mut wigig_client__2: u32 = 0 as u32;
    let mut wigig_client__3: u32 = 0 as u32;
    let mut wigig_client__4: u32 = 0 as u32;
    let mut wigig_client__5: u32 = 0 as u32;
    '__lbl_skip_nlo_stats: {
        rc = (0 as i32);
        index = (0 as i32);
        i = (0 as i32);
        max_wigig_clnts = rmnet_ipa3_get_max_wigig_clnt();
        rc = ipa_get_teth_stats();
        if (rc) != 0 {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ipa_get_teth_stats failed %d,\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (4866 as i32), rc);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ipa_get_teth_stats failed %d,\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (4866 as i32), rc);
                    }
                }
            }
            return rc;
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d reset the pipe stats? (%d)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (4871 as i32), ((reset) as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d reset the pipe stats? (%d)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (4871 as i32), ((reset) as i32));
                }
            }
        }
        con_stats = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((864u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((864u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_quota_stats_all);
        if (!(!(con_stats).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa-wan %s:%d no memory\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (4874 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d no memory\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (4874 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d no memory\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (4874 as i32));
                    }
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        if (*(rmnet_ipa3_ctx)).ipa_config_is_apq {
            rc = ipa_query_teth_stats((((96 as i32)) as u32), con_stats, reset);
            if (rc) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d MHI_PRIME_TETH_PROD query failed %d,\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (4882 as i32), rc) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d MHI_PRIME_TETH_PROD query failed %d,\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (4882 as i32), rc);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d MHI_PRIME_TETH_PROD query failed %d,\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (4882 as i32), rc);
                            }
                        }
                    }
                }
                kfree(((con_stats) as *const core::ffi::c_void));
                return rc;
            }
        } else {
            rc = ipa_query_teth_stats((((52 as i32)) as u32), con_stats, reset);
            if (rc) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d IPA_CLIENT_Q6_WAN_PROD query failed %d,\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (4890 as i32), rc) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPA_CLIENT_Q6_WAN_PROD query failed %d,\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (4890 as i32), rc);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPA_CLIENT_Q6_WAN_PROD query failed %d,\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (4890 as i32), rc);
                            }
                        }
                    }
                }
                kfree(((con_stats) as *const core::ffi::c_void));
                return rc;
            }
        }
        if (*(ipa3_ctx)).ipa_wdi3_over_gsi {
            wlan_client = (((13 as i32)) as u32);
        } else {
            wlan_client = (((11 as i32)) as u32);
        }
        wlan_ep_idx = ipa_get_ep_mapping(wlan_client);
        if ((((wlan_ep_idx) == (((1 as i32)).wrapping_neg()))) || (((((wlan_ep_idx) as u32)) >= (ipa3_get_max_num_pipes())))) {
            return wlan_ep_idx;
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d wlan: v4_rx_p-b(%d,%lld) v6_rx_p-b(%d,%lld),client(%d)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (4911 as i32), ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((wlan_ep_idx) as isize))).num_ipv4_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((wlan_ep_idx) as isize))).num_ipv4_bytes, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((wlan_ep_idx) as isize))).num_ipv6_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((wlan_ep_idx) as isize))).num_ipv6_bytes, wlan_client);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d wlan: v4_rx_p-b(%d,%lld) v6_rx_p-b(%d,%lld),client(%d)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (4911 as i32), ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((wlan_ep_idx) as isize))).num_ipv4_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((wlan_ep_idx) as isize))).num_ipv4_bytes, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((wlan_ep_idx) as isize))).num_ipv6_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((wlan_ep_idx) as isize))).num_ipv6_bytes, wlan_client);
                }
            }
        }
        usb_ep_idx = ipa_get_ep_mapping((((19 as i32)) as u32));
        if ((((usb_ep_idx) == (((1 as i32)).wrapping_neg()))) || (((((usb_ep_idx) as u32)) >= (ipa3_get_max_num_pipes())))) {
            return usb_ep_idx;
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d usb: v4_rx_p(%d) b(%lld) v6_rx_p(%d) b(%lld)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (4923 as i32), ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((usb_ep_idx) as isize))).num_ipv4_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((usb_ep_idx) as isize))).num_ipv4_bytes, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((usb_ep_idx) as isize))).num_ipv6_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((usb_ep_idx) as isize))).num_ipv6_bytes);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d usb: v4_rx_p(%d) b(%lld) v6_rx_p(%d) b(%lld)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (4923 as i32), ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((usb_ep_idx) as isize))).num_ipv4_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((usb_ep_idx) as isize))).num_ipv4_bytes, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((usb_ep_idx) as isize))).num_ipv6_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((usb_ep_idx) as isize))).num_ipv6_bytes);
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (max_wigig_clnts))) { break '__kf_loop_1; }
                wigig_client = rmnet_ipa3_get_wigig_cons(i);
                ep_idx = ipa_get_ep_mapping(wigig_client);
                if ((((ep_idx) == (((1 as i32)).wrapping_neg()))) || (((((ep_idx) as u32)) >= (ipa3_get_max_num_pipes())))) {
                    return ep_idx;
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d wigig%d: v4_rx_p(%d) b(%lld) v6_rx_p(%d) b(%lld)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (4940 as i32), ((i).wrapping_add((1 as i32))), ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_bytes, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_bytes);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d wigig%d: v4_rx_p(%d) b(%lld) v6_rx_p(%d) b(%lld)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (4940 as i32), ((i).wrapping_add((1 as i32))), ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_bytes, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_bytes);
                        }
                    }
                }
            }
        }
        (*(data)).ipv4_rx_packets = ((((((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((wlan_ep_idx) as isize))).num_ipv4_pkts).wrapping_add(((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((usb_ep_idx) as isize))).num_ipv4_pkts))) as u64);
        (*(data)).ipv6_rx_packets = ((((((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((wlan_ep_idx) as isize))).num_ipv6_pkts).wrapping_add(((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((usb_ep_idx) as isize))).num_ipv6_pkts))) as u64);
        (*(data)).ipv4_rx_bytes = ((((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((wlan_ep_idx) as isize))).num_ipv4_bytes).wrapping_add(((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((usb_ep_idx) as isize))).num_ipv4_bytes));
        (*(data)).ipv6_rx_bytes = ((((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((wlan_ep_idx) as isize))).num_ipv6_bytes).wrapping_add(((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((usb_ep_idx) as isize))).num_ipv6_bytes));
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (max_wigig_clnts))) { break '__kf_loop_2; }
                wigig_client__1 = rmnet_ipa3_get_wigig_cons(i);
                ep_idx = ipa_get_ep_mapping(wigig_client__1);
                if ((((ep_idx) == (((1 as i32)).wrapping_neg()))) || (((((ep_idx) as u32)) >= (ipa3_get_max_num_pipes())))) {
                    return ep_idx;
                }
                { let __lp = ((&raw mut (*(data)).ipv4_rx_packets)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_pkts) as u64)); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(data)).ipv6_rx_packets)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_pkts) as u64)); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(data)).ipv4_rx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(data)).ipv6_rx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_bytes); *__lp = __nv; __nv };
            }
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d v4_rx_p(%lu) v6_rx_p(%lu) v4_rx_b(%lu) v6_rx_b(%lu)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (4980 as i32), (*(data)).ipv4_rx_packets, (*(data)).ipv6_rx_packets, (*(data)).ipv4_rx_bytes, (*(data)).ipv6_rx_bytes);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d v4_rx_p(%lu) v6_rx_p(%lu) v4_rx_b(%lu) v6_rx_b(%lu)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (4980 as i32), (*(data)).ipv4_rx_packets, (*(data)).ipv6_rx_packets, (*(data)).ipv4_rx_bytes, (*(data)).ipv6_rx_bytes);
                }
            }
        }
        if (((((*(ipa3_ctx)).ipa_hw_type) < ((((17 as i32)) as u32)))) || ((((*(ipa3_ctx)).platform_type) == ((((2 as i32)) as u32))))) {
            break '__lbl_skip_nlo_stats;
        }
        memset(((con_stats) as *mut core::ffi::c_void), (0 as i32), (864u64));
        rc = ipa_query_teth_stats((((74 as i32)) as u32), con_stats, reset);
        if (rc) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d IPA_CLIENT_Q6_DL_NLO_DATA_PROD query failed %d,\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (4990 as i32), rc) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPA_CLIENT_Q6_DL_NLO_DATA_PROD query failed %d,\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (4990 as i32), rc);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPA_CLIENT_Q6_DL_NLO_DATA_PROD query failed %d,\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (4990 as i32), rc);
                        }
                    }
                }
            }
            kfree(((con_stats) as *const core::ffi::c_void));
            return rc;
        }
        if (*(ipa3_ctx)).ipa_wdi3_over_gsi {
            wlan_client = (((13 as i32)) as u32);
        } else {
            wlan_client = (((11 as i32)) as u32);
        }
        wlan_ep_idx = ipa_get_ep_mapping(wlan_client);
        if ((((wlan_ep_idx) == (((1 as i32)).wrapping_neg()))) || (((((wlan_ep_idx) as u32)) >= (ipa3_get_max_num_pipes())))) {
            return wlan_ep_idx;
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d wlan: v4_rx_p-b(%d,%lld) v6_rx_p-b(%d,%lld),client(%d)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5010 as i32), ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((wlan_ep_idx) as isize))).num_ipv4_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((wlan_ep_idx) as isize))).num_ipv4_bytes, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((wlan_ep_idx) as isize))).num_ipv6_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((wlan_ep_idx) as isize))).num_ipv6_bytes, wlan_client);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d wlan: v4_rx_p-b(%d,%lld) v6_rx_p-b(%d,%lld),client(%d)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5010 as i32), ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((wlan_ep_idx) as isize))).num_ipv4_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((wlan_ep_idx) as isize))).num_ipv4_bytes, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((wlan_ep_idx) as isize))).num_ipv6_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((wlan_ep_idx) as isize))).num_ipv6_bytes, wlan_client);
                }
            }
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d usb: v4_rx_p(%d) b(%lld) v6_rx_p(%d) b(%lld)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5016 as i32), ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((usb_ep_idx) as isize))).num_ipv4_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((usb_ep_idx) as isize))).num_ipv4_bytes, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((usb_ep_idx) as isize))).num_ipv6_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((usb_ep_idx) as isize))).num_ipv6_bytes);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d usb: v4_rx_p(%d) b(%lld) v6_rx_p(%d) b(%lld)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5016 as i32), ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((usb_ep_idx) as isize))).num_ipv4_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((usb_ep_idx) as isize))).num_ipv4_bytes, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((usb_ep_idx) as isize))).num_ipv6_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((usb_ep_idx) as isize))).num_ipv6_bytes);
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (max_wigig_clnts))) { break '__kf_loop_3; }
                wigig_client__2 = rmnet_ipa3_get_wigig_cons(i);
                ep_idx = ipa_get_ep_mapping(wigig_client__2);
                if ((((ep_idx) == (((1 as i32)).wrapping_neg()))) || (((((ep_idx) as u32)) >= (ipa3_get_max_num_pipes())))) {
                    return ep_idx;
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d wigig%d: v4_rx_p(%d) b(%lld) v6_rx_p(%d) b(%lld)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5032 as i32), ((i).wrapping_add((1 as i32))), ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_bytes, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_bytes);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d wigig%d: v4_rx_p(%d) b(%lld) v6_rx_p(%d) b(%lld)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5032 as i32), ((i).wrapping_add((1 as i32))), ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_bytes, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_bytes);
                        }
                    }
                }
            }
        }
        { let __lp = ((&raw mut (*(data)).ipv4_rx_packets)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((wlan_ep_idx) as isize))).num_ipv4_pkts).wrapping_add(((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((usb_ep_idx) as isize))).num_ipv4_pkts))) as u64)); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(data)).ipv6_rx_packets)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((wlan_ep_idx) as isize))).num_ipv6_pkts).wrapping_add(((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((usb_ep_idx) as isize))).num_ipv6_pkts))) as u64)); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(data)).ipv4_rx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((wlan_ep_idx) as isize))).num_ipv4_bytes).wrapping_add(((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((usb_ep_idx) as isize))).num_ipv4_bytes))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(data)).ipv6_rx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((wlan_ep_idx) as isize))).num_ipv6_bytes).wrapping_add(((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((usb_ep_idx) as isize))).num_ipv6_bytes))); *__lp = __nv; __nv };
        {
            i = (0 as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (max_wigig_clnts))) { break '__kf_loop_4; }
                wigig_client__3 = rmnet_ipa3_get_wigig_cons(i);
                ep_idx = ipa_get_ep_mapping(wigig_client__3);
                if ((((ep_idx) == (((1 as i32)).wrapping_neg()))) || (((((ep_idx) as u32)) >= (ipa3_get_max_num_pipes())))) {
                    return ep_idx;
                }
                { let __lp = ((&raw mut (*(data)).ipv4_rx_packets)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_pkts) as u64)); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(data)).ipv6_rx_packets)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_pkts) as u64)); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(data)).ipv4_rx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(data)).ipv6_rx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_bytes); *__lp = __nv; __nv };
            }
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d v4_rx_p(%lu) v6_rx_p(%lu) v4_rx_b(%lu) v6_rx_b(%lu)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5072 as i32), (*(data)).ipv4_rx_packets, (*(data)).ipv6_rx_packets, (*(data)).ipv4_rx_bytes, (*(data)).ipv6_rx_bytes);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d v4_rx_p(%lu) v6_rx_p(%lu) v4_rx_b(%lu) v6_rx_b(%lu)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5072 as i32), (*(data)).ipv4_rx_packets, (*(data)).ipv6_rx_packets, (*(data)).ipv4_rx_bytes, (*(data)).ipv6_rx_bytes);
                }
            }
        }
        if (((*(ipa3_ctx)).ipa_hw_type) < ((((21 as i32)) as u32))) {
            break '__lbl_skip_nlo_stats;
        }
        memset(((con_stats) as *mut core::ffi::c_void), (0 as i32), (864u64));
        rc = ipa_query_teth_stats((((122 as i32)) as u32), con_stats, reset);
        if (rc) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d IPA_CLIENT_Q6_DL_NLO_DATA_PROD query failed %d,\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5081 as i32), rc) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPA_CLIENT_Q6_DL_NLO_DATA_PROD query failed %d,\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5081 as i32), rc);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPA_CLIENT_Q6_DL_NLO_DATA_PROD query failed %d,\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5081 as i32), rc);
                        }
                    }
                }
            }
            kfree(((con_stats) as *const core::ffi::c_void));
            return rc;
        }
        if (*(ipa3_ctx)).ipa_wdi3_over_gsi {
            wlan_client = (((13 as i32)) as u32);
        } else {
            wlan_client = (((11 as i32)) as u32);
        }
        wlan_ep_idx = ipa_get_ep_mapping(wlan_client);
        if ((((wlan_ep_idx) == (((1 as i32)).wrapping_neg()))) || (((((wlan_ep_idx) as u32)) >= (ipa3_get_max_num_pipes())))) {
            return wlan_ep_idx;
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d wlan: v4_rx_p-b(%d,%lld) v6_rx_p-b(%d,%lld),client(%d)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5101 as i32), ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((wlan_ep_idx) as isize))).num_ipv4_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((wlan_ep_idx) as isize))).num_ipv4_bytes, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((wlan_ep_idx) as isize))).num_ipv6_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((wlan_ep_idx) as isize))).num_ipv6_bytes, wlan_client);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d wlan: v4_rx_p-b(%d,%lld) v6_rx_p-b(%d,%lld),client(%d)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5101 as i32), ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((wlan_ep_idx) as isize))).num_ipv4_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((wlan_ep_idx) as isize))).num_ipv4_bytes, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((wlan_ep_idx) as isize))).num_ipv6_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((wlan_ep_idx) as isize))).num_ipv6_bytes, wlan_client);
                }
            }
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d usb: v4_rx_p(%d) b(%lld) v6_rx_p(%d) b(%lld)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5107 as i32), ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((usb_ep_idx) as isize))).num_ipv4_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((usb_ep_idx) as isize))).num_ipv4_bytes, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((usb_ep_idx) as isize))).num_ipv6_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((usb_ep_idx) as isize))).num_ipv6_bytes);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d usb: v4_rx_p(%d) b(%lld) v6_rx_p(%d) b(%lld)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5107 as i32), ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((usb_ep_idx) as isize))).num_ipv4_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((usb_ep_idx) as isize))).num_ipv4_bytes, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((usb_ep_idx) as isize))).num_ipv6_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((usb_ep_idx) as isize))).num_ipv6_bytes);
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_5: bool = true;
            '__kf_loop_5: loop {
                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (max_wigig_clnts))) { break '__kf_loop_5; }
                wigig_client__4 = rmnet_ipa3_get_wigig_cons(i);
                ep_idx = ipa_get_ep_mapping(wigig_client__4);
                if ((((ep_idx) == (((1 as i32)).wrapping_neg()))) || (((((ep_idx) as u32)) >= (ipa3_get_max_num_pipes())))) {
                    return ep_idx;
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d wigig%d: v4_rx_p(%d) b(%lld) v6_rx_p(%d) b(%lld)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5123 as i32), ((i).wrapping_add((1 as i32))), ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_bytes, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_bytes);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d wigig%d: v4_rx_p(%d) b(%lld) v6_rx_p(%d) b(%lld)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5123 as i32), ((i).wrapping_add((1 as i32))), ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_bytes, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_bytes);
                        }
                    }
                }
            }
        }
        { let __lp = ((&raw mut (*(data)).ipv4_rx_packets)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((wlan_ep_idx) as isize))).num_ipv4_pkts).wrapping_add(((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset(((19 as i32)) as isize))).num_ipv4_pkts))) as u64)); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(data)).ipv6_rx_packets)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((wlan_ep_idx) as isize))).num_ipv6_pkts).wrapping_add(((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset(((19 as i32)) as isize))).num_ipv6_pkts))) as u64)); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(data)).ipv4_rx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((wlan_ep_idx) as isize))).num_ipv4_bytes).wrapping_add(((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset(((19 as i32)) as isize))).num_ipv4_bytes))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(data)).ipv6_rx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((wlan_ep_idx) as isize))).num_ipv6_bytes).wrapping_add(((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset(((19 as i32)) as isize))).num_ipv6_bytes))); *__lp = __nv; __nv };
        {
            i = (0 as i32);
            let mut __kf_first_6: bool = true;
            '__kf_loop_6: loop {
                if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (max_wigig_clnts))) { break '__kf_loop_6; }
                wigig_client__5 = rmnet_ipa3_get_wigig_cons(i);
                ep_idx = ipa_get_ep_mapping(wigig_client__5);
                if ((((ep_idx) == (((1 as i32)).wrapping_neg()))) || (((((ep_idx) as u32)) >= (ipa3_get_max_num_pipes())))) {
                    return ep_idx;
                }
                { let __lp = ((&raw mut (*(data)).ipv4_rx_packets)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_pkts) as u64)); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(data)).ipv6_rx_packets)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_pkts) as u64)); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(data)).ipv4_rx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(data)).ipv6_rx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_bytes); *__lp = __nv; __nv };
            }
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d v4_rx_p(%lu) v6_rx_p(%lu) v4_rx_b(%lu) v6_rx_b(%lu)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5162 as i32), (*(data)).ipv4_rx_packets, (*(data)).ipv6_rx_packets, (*(data)).ipv4_rx_bytes, (*(data)).ipv6_rx_bytes);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d v4_rx_p(%lu) v6_rx_p(%lu) v4_rx_b(%lu) v6_rx_b(%lu)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5162 as i32), (*(data)).ipv4_rx_packets, (*(data)).ipv6_rx_packets, (*(data)).ipv4_rx_bytes, (*(data)).ipv6_rx_bytes);
                }
            }
        }
    } // label: skip_nlo_stats
    memset(((con_stats) as *mut core::ffi::c_void), (0 as i32), (864u64));
    rc = ipa_query_teth_stats((((18 as i32)) as u32), con_stats, reset);
    if (rc) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d IPA_CLIENT_USB_PROD query failed %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5169 as i32), rc) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPA_CLIENT_USB_PROD query failed %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5169 as i32), rc);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPA_CLIENT_USB_PROD query failed %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5169 as i32), rc);
                    }
                }
            }
        }
        kfree(((con_stats) as *const core::ffi::c_void));
        return rc;
    }
    if (*(rmnet_ipa3_ctx)).ipa_config_is_apq {
        index = (97 as i32);
    } else {
        index = (53 as i32);
    }
    ep_idx = ipa_get_ep_mapping(((index) as u32));
    if ((((ep_idx) == (((1 as i32)).wrapping_neg()))) || (((((ep_idx) as u32)) >= (ipa3_get_max_num_pipes())))) {
        return ep_idx;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d usb: v4_tx_p(%d) b(%lld) v6_tx_p(%d) b(%lld)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5187 as i32), ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_bytes, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_bytes);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d usb: v4_tx_p(%d) b(%lld) v6_tx_p(%d) b(%lld)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5187 as i32), ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_bytes, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_bytes);
            }
        }
    }
    (*(data)).ipv4_tx_packets = ((((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_pkts) as u64);
    (*(data)).ipv6_tx_packets = ((((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_pkts) as u64);
    (*(data)).ipv4_tx_bytes = ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_bytes;
    (*(data)).ipv6_tx_bytes = ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_bytes;
    if (((((*(ipa3_ctx)).ipa_hw_type) >= ((((17 as i32)) as u32)))) && ((((*(ipa3_ctx)).platform_type) == ((((1 as i32)) as u32))))) {
        index = (75 as i32);
        ep_idx = ipa_get_ep_mapping(((index) as u32));
        if ((((ep_idx) == (((1 as i32)).wrapping_neg()))) || (((((ep_idx) as u32)) >= (ipa3_get_max_num_pipes())))) {
            return ep_idx;
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d usb: v4_tx_p(%d) b(%lld) v6_tx_p(%d) b(%lld)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5213 as i32), ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_bytes, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_bytes);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d usb: v4_tx_p(%d) b(%lld) v6_tx_p(%d) b(%lld)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5213 as i32), ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_bytes, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_bytes);
                }
            }
        }
        { let __lp = ((&raw mut (*(data)).ipv4_tx_packets)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_pkts) as u64)); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(data)).ipv6_tx_packets)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_pkts) as u64)); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(data)).ipv4_tx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_bytes); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(data)).ipv6_tx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_bytes); *__lp = __nv; __nv };
    }
    memset(((con_stats) as *mut core::ffi::c_void), (0 as i32), (864u64));
    if (*(ipa3_ctx)).ipa_wdi3_over_gsi {
        rc = ipa_query_teth_stats((((12 as i32)) as u32), con_stats, reset);
    } else {
        rc = ipa_query_teth_stats((((10 as i32)) as u32), con_stats, reset);
    }
    if (rc) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d IPA_CLIENT_WLAN_PROD query failed %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5236 as i32), rc) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPA_CLIENT_WLAN_PROD query failed %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5236 as i32), rc);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPA_CLIENT_WLAN_PROD query failed %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5236 as i32), rc);
                    }
                }
            }
        }
        kfree(((con_stats) as *const core::ffi::c_void));
        return rc;
    }
    if (*(rmnet_ipa3_ctx)).ipa_config_is_apq {
        index = (97 as i32);
    } else {
        index = (53 as i32);
    }
    ep_idx = ipa_get_ep_mapping(((index) as u32));
    if ((((ep_idx) == (((1 as i32)).wrapping_neg()))) || (((((ep_idx) as u32)) >= (ipa3_get_max_num_pipes())))) {
        return ep_idx;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d wlan1: v4_tx_p(%d) b(%lld) v6_tx_p(%d) b(%lld)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5255 as i32), ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_bytes, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_bytes);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d wlan1: v4_tx_p(%d) b(%lld) v6_tx_p(%d) b(%lld)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5255 as i32), ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_bytes, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_bytes);
            }
        }
    }
    { let __lp = ((&raw mut (*(data)).ipv4_tx_packets)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_pkts) as u64)); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(data)).ipv6_tx_packets)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_pkts) as u64)); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(data)).ipv4_tx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_bytes); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(data)).ipv6_tx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_bytes); *__lp = __nv; __nv };
    if (((((*(ipa3_ctx)).ipa_hw_type) >= ((((17 as i32)) as u32)))) && ((((*(ipa3_ctx)).platform_type) == ((((1 as i32)) as u32))))) {
        index = (75 as i32);
        ep_idx = ipa_get_ep_mapping(((index) as u32));
        if ((((ep_idx) == (((1 as i32)).wrapping_neg()))) || (((((ep_idx) as u32)) >= (ipa3_get_max_num_pipes())))) {
            return ep_idx;
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d wlan1: v4_tx_p(%d) b(%lld) v6_tx_p(%d) b(%lld)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5278 as i32), ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_bytes, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_bytes);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d wlan1: v4_tx_p(%d) b(%lld) v6_tx_p(%d) b(%lld)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5278 as i32), ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_bytes, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_bytes);
                }
            }
        }
        { let __lp = ((&raw mut (*(data)).ipv4_tx_packets)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_pkts) as u64)); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(data)).ipv6_tx_packets)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_pkts) as u64)); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(data)).ipv4_tx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_bytes); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(data)).ipv6_tx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_bytes); *__lp = __nv; __nv };
    }
    if ((ipa_get_ep_mapping((((86 as i32)) as u32))) != (((1 as i32)).wrapping_neg())) {
        memset(((con_stats) as *mut core::ffi::c_void), (0 as i32), (864u64));
        rc = ipa_query_teth_stats((((86 as i32)) as u32), con_stats, reset);
        if (rc) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d IPA_CLIENT_WIGIG_PROD query failed %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5298 as i32), rc) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPA_CLIENT_WIGIG_PROD query failed %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5298 as i32), rc);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPA_CLIENT_WIGIG_PROD query failed %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5298 as i32), rc);
                        }
                    }
                }
            }
            kfree(((con_stats) as *const core::ffi::c_void));
            return rc;
        }
        if (*(rmnet_ipa3_ctx)).ipa_config_is_apq {
            index = (97 as i32);
        } else {
            index = (53 as i32);
        }
        ep_idx = ipa_get_ep_mapping(((index) as u32));
        if ((((ep_idx) == (((1 as i32)).wrapping_neg()))) || (((((ep_idx) as u32)) >= (ipa3_get_max_num_pipes())))) {
            return ep_idx;
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d wigig: v4_tx_p(%d) b(%lld) v6_tx_p(%d) b(%lld)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5317 as i32), ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_bytes, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_bytes);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d wigig: v4_tx_p(%d) b(%lld) v6_tx_p(%d) b(%lld)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5317 as i32), ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_bytes, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_pkts, ((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_bytes);
                }
            }
        }
        { let __lp = ((&raw mut (*(data)).ipv4_tx_packets)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_pkts) as u64)); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(data)).ipv6_tx_packets)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_pkts) as u64)); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(data)).ipv4_tx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_bytes); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(data)).ipv6_tx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_bytes); *__lp = __nv; __nv };
        if (((((*(ipa3_ctx)).ipa_hw_type) >= ((((17 as i32)) as u32)))) && ((((*(ipa3_ctx)).platform_type) == ((((1 as i32)) as u32))))) {
            index = (75 as i32);
            ep_idx = ipa_get_ep_mapping(((index) as u32));
            if ((((ep_idx) == (((1 as i32)).wrapping_neg()))) || (((((ep_idx) as u32)) >= (ipa3_get_max_num_pipes())))) {
                return ep_idx;
            }
            { let __lp = ((&raw mut (*(data)).ipv4_tx_packets)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_pkts) as u64)); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(data)).ipv6_tx_packets)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_pkts) as u64)); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(data)).ipv4_tx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_bytes); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(data)).ipv6_tx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut (*(con_stats)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_bytes); *__lp = __nv; __nv };
        }
    } else {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPA_CLIENT_WIGIG_PROD client not supported\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5349 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPA_CLIENT_WIGIG_PROD client not supported\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5349 as i32));
                }
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d v4_tx_p(%lu) v6_tx_p(%lu) v4_tx_b(%lu) v6_tx_b(%lu)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5356 as i32), (*(data)).ipv4_tx_packets, (*(data)).ipv6_tx_packets, (*(data)).ipv4_tx_bytes, (*(data)).ipv6_tx_bytes);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d v4_tx_p(%lu) v6_tx_p(%lu) v4_tx_b(%lu) v6_tx_b(%lu)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_hw\0".as_ptr()) as *const u8), (5356 as i32), (*(data)).ipv4_tx_packets, (*(data)).ipv6_tx_packets, (*(data)).ipv4_tx_bytes, (*(data)).ipv6_tx_bytes);
            }
        }
    }
    kfree(((con_stats) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 5361
unsafe extern "C" fn rmnet_ipa3_query_tethering_stats_fnr(mut data: *mut wan_ioctl_query_tether_stats_all) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut num_counters: i32 = 0 as i32;
    let mut fnr_stats: ipa_ioc_flt_rt_query = core::mem::zeroed::<ipa_ioc_flt_rt_query>();
    let mut fnr_stats_sw: ipa_ioc_flt_rt_query = core::mem::zeroed::<ipa_ioc_flt_rt_query>();
    let mut fnr_info: ipacm_fnr_info = core::mem::zeroed::<ipacm_fnr_info>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_free_stats: {
        '__lbl_free_stats2: {
            rc = (0 as i32);
            memset((((((&raw mut (fnr_stats))) as *mut ipa_ioc_flt_rt_query)) as *mut core::ffi::c_void), (0 as i32), (24u64));
            memset((((((&raw mut (fnr_stats_sw))) as *mut ipa_ioc_flt_rt_query)) as *mut core::ffi::c_void), (0 as i32), (24u64));
            memset((((((&raw mut (fnr_info))) as *mut ipacm_fnr_info)) as *mut core::ffi::c_void), (0 as i32), (3u64));
            if (!(ipa_get_fnr_info((((&raw mut (fnr_info))) as *mut ipacm_fnr_info)))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d FNR counter haven't configured\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5374 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d FNR counter haven't configured\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5374 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d FNR counter haven't configured\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5374 as i32));
                            }
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            (fnr_stats).start_id = (((((fnr_info).hw_counter_offset) as i32)) as u8);
            (fnr_stats).end_id = (((((((fnr_info).hw_counter_offset) as i32)).wrapping_add((1 as i32)))) as u8);
            (fnr_stats).reset = (*(data)).reset_stats;
            num_counters = (((((((fnr_stats).end_id) as i32)).wrapping_sub((((fnr_stats).start_id) as i32)))).wrapping_add((1 as i32)));
            if ((num_counters) != ((2 as i32))) {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d Only query 2 counters\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5384 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Only query 2 counters\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5384 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Only query 2 counters\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5384 as i32));
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            (fnr_stats).stats = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((num_counters) as u64), (16u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((num_counters) as u64), (16u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as u64);
            if (!(((fnr_stats).stats) != 0)) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Failed to allocate memory for query hw-stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5393 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to allocate memory for query hw-stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5393 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to allocate memory for query hw-stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5393 as i32));
                            }
                        }
                    }
                }
                return ((12 as i32)).wrapping_neg();
            }
            if (ipa_get_flt_rt_stats((((&raw mut (fnr_stats))) as *mut ipa_ioc_flt_rt_query))) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Failed to request stats from h/w\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5398 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to request stats from h/w\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5398 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to request stats from h/w\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5398 as i32));
                            }
                        }
                    }
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_free_stats;
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ul: bytes = %llu, pkts = %u, pkts_hash = %u\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5406 as i32), ((*((((fnr_stats).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((0 as i32)) as isize))).num_bytes, ((*((((fnr_stats).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((0 as i32)) as isize))).num_pkts, ((*((((fnr_stats).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((0 as i32)) as isize))).num_pkts_hash);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ul: bytes = %llu, pkts = %u, pkts_hash = %u\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5406 as i32), ((*((((fnr_stats).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((0 as i32)) as isize))).num_bytes, ((*((((fnr_stats).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((0 as i32)) as isize))).num_pkts, ((*((((fnr_stats).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((0 as i32)) as isize))).num_pkts_hash);
                    }
                }
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d dl: bytes = %llu, pkts = %u, pkts_hash = %u\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5410 as i32), ((*((((fnr_stats).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((1 as i32)) as isize))).num_bytes, ((*((((fnr_stats).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((1 as i32)) as isize))).num_pkts, ((*((((fnr_stats).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((1 as i32)) as isize))).num_pkts_hash);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d dl: bytes = %llu, pkts = %u, pkts_hash = %u\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5410 as i32), ((*((((fnr_stats).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((1 as i32)) as isize))).num_bytes, ((*((((fnr_stats).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((1 as i32)) as isize))).num_pkts, ((*((((fnr_stats).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((1 as i32)) as isize))).num_pkts_hash);
                    }
                }
            }
            (*(data)).tx_bytes = ((*((((fnr_stats).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((0 as i32)) as isize))).num_bytes;
            (*(data)).rx_bytes = ((*((((fnr_stats).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((1 as i32)) as isize))).num_bytes;
            (fnr_stats_sw).start_id = (((((fnr_info).sw_counter_offset) as i32)) as u8);
            (fnr_stats_sw).end_id = (((((((fnr_info).sw_counter_offset) as i32)).wrapping_add((1 as i32)))) as u8);
            (fnr_stats_sw).reset = (*(data)).reset_stats;
            num_counters = (((((((fnr_stats_sw).end_id) as i32)).wrapping_sub((((fnr_stats_sw).start_id) as i32)))).wrapping_add((1 as i32)));
            if ((num_counters) != ((2 as i32))) {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d Only query 2 counters\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5424 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Only query 2 counters\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5424 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Only query 2 counters\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5424 as i32));
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            (fnr_stats_sw).stats = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kmalloc_array_noprof(((num_counters) as u64), (16u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kmalloc_array_noprof(((num_counters) as u64), (16u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as u64);
            if (!(((fnr_stats_sw).stats) != 0)) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Failed to allocate memory for query sw-stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5433 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to allocate memory for query sw-stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5433 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to allocate memory for query sw-stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5433 as i32));
                            }
                        }
                    }
                }
                return ((12 as i32)).wrapping_neg();
            }
            if (ipa_get_flt_rt_stats((((&raw mut (fnr_stats_sw))) as *mut ipa_ioc_flt_rt_query))) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Failed to request stats from h/w\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5438 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to request stats from h/w\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5438 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to request stats from h/w\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5438 as i32));
                            }
                        }
                    }
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_free_stats2;
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ul sw: bytes = %llu, pkts = %u, pkts_hash = %u\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5446 as i32), ((*((((fnr_stats_sw).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((0 as i32)) as isize))).num_bytes, ((*((((fnr_stats_sw).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((0 as i32)) as isize))).num_pkts, ((*((((fnr_stats_sw).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((0 as i32)) as isize))).num_pkts_hash);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ul sw: bytes = %llu, pkts = %u, pkts_hash = %u\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5446 as i32), ((*((((fnr_stats_sw).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((0 as i32)) as isize))).num_bytes, ((*((((fnr_stats_sw).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((0 as i32)) as isize))).num_pkts, ((*((((fnr_stats_sw).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((0 as i32)) as isize))).num_pkts_hash);
                    }
                }
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d dl sw: bytes = %llu, pkts = %u, pkts_hash = %u\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5450 as i32), ((*((((fnr_stats_sw).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((1 as i32)) as isize))).num_bytes, ((*((((fnr_stats_sw).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((1 as i32)) as isize))).num_pkts, ((*((((fnr_stats_sw).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((1 as i32)) as isize))).num_pkts_hash);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d dl sw: bytes = %llu, pkts = %u, pkts_hash = %u\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5450 as i32), ((*((((fnr_stats_sw).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((1 as i32)) as isize))).num_bytes, ((*((((fnr_stats_sw).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((1 as i32)) as isize))).num_pkts, ((*((((fnr_stats_sw).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((1 as i32)) as isize))).num_pkts_hash);
                    }
                }
            }
            { let __lp = ((&raw mut ((*((((fnr_stats_sw).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((0 as i32)) as isize))).num_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((fnr_stats).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((0 as i32)) as isize))).num_bytes); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*((((fnr_stats_sw).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((0 as i32)) as isize))).num_pkts)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((fnr_stats).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((0 as i32)) as isize))).num_pkts); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*((((fnr_stats_sw).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((0 as i32)) as isize))).num_pkts_hash)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((fnr_stats).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((0 as i32)) as isize))).num_pkts_hash); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*((((fnr_stats_sw).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((1 as i32)) as isize))).num_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((fnr_stats).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((1 as i32)) as isize))).num_bytes); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*((((fnr_stats_sw).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((1 as i32)) as isize))).num_pkts)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((fnr_stats).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((1 as i32)) as isize))).num_pkts); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*((((fnr_stats_sw).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((1 as i32)) as isize))).num_pkts_hash)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((fnr_stats).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((1 as i32)) as isize))).num_pkts_hash); *__lp = __nv; __nv };
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ul sw: bytes = %llu, pkts = %u, pkts_hash = %u\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5469 as i32), ((*((((fnr_stats_sw).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((0 as i32)) as isize))).num_bytes, ((*((((fnr_stats_sw).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((0 as i32)) as isize))).num_pkts, ((*((((fnr_stats_sw).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((0 as i32)) as isize))).num_pkts_hash);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ul sw: bytes = %llu, pkts = %u, pkts_hash = %u\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5469 as i32), ((*((((fnr_stats_sw).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((0 as i32)) as isize))).num_bytes, ((*((((fnr_stats_sw).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((0 as i32)) as isize))).num_pkts, ((*((((fnr_stats_sw).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((0 as i32)) as isize))).num_pkts_hash);
                    }
                }
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d dl sw: bytes = %llu, pkts = %u, pkts_hash = %u\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5473 as i32), ((*((((fnr_stats_sw).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((1 as i32)) as isize))).num_bytes, ((*((((fnr_stats_sw).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((1 as i32)) as isize))).num_pkts, ((*((((fnr_stats_sw).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((1 as i32)) as isize))).num_pkts_hash);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d dl sw: bytes = %llu, pkts = %u, pkts_hash = %u\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5473 as i32), ((*((((fnr_stats_sw).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((1 as i32)) as isize))).num_bytes, ((*((((fnr_stats_sw).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((1 as i32)) as isize))).num_pkts, ((*((((fnr_stats_sw).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((1 as i32)) as isize))).num_pkts_hash);
                    }
                }
            }
            if (ipa_set_flt_rt_stats((((fnr_info).sw_counter_offset) as i32), (*((((fnr_stats_sw).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((0 as i32)) as isize)))) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Failed to set stats to sw-cache %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5479 as i32), (((fnr_info).sw_counter_offset) as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to set stats to sw-cache %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5479 as i32), (((fnr_info).sw_counter_offset) as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to set stats to sw-cache %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5479 as i32), (((fnr_info).sw_counter_offset) as i32));
                            }
                        }
                    }
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_free_stats2;
            }
            if (ipa_set_flt_rt_stats((((((fnr_info).sw_counter_offset) as i32)).wrapping_add((1 as i32))), (*((((fnr_stats_sw).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((1 as i32)) as isize)))) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Failed to set stats to sw-cache %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5488 as i32), (((((fnr_info).sw_counter_offset) as i32)).wrapping_add((1 as i32)))) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to set stats to sw-cache %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5488 as i32), (((((fnr_info).sw_counter_offset) as i32)).wrapping_add((1 as i32))));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to set stats to sw-cache %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_fnr\0".as_ptr()) as *const u8), (5488 as i32), (((((fnr_info).sw_counter_offset) as i32)).wrapping_add((1 as i32))));
                            }
                        }
                    }
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_free_stats2;
            }
        } // label: free_stats2
        kfree((((((fnr_stats_sw).stats) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    } // label: free_stats
    kfree((((((fnr_stats).stats) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 5500
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_ipa3_query_tethering_stats(mut data: *mut wan_ioctl_query_tether_stats, mut reset: bool) -> i32 {
    let mut upstream_type: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    (*((((&raw mut (*(data)).upstreamIface)) as *mut u8)).wrapping_offset(((15 as i32)) as isize)) = (0 as u8);
    (*((((&raw mut (*(data)).tetherIface)) as *mut u8)).wrapping_offset(((15 as i32)) as isize)) = (0 as u8);
    upstream_type = find_upstream_type((((((&raw mut (*(data)).upstreamIface)) as *mut u8)) as *const u8));
    if ((upstream_type) == ((((3 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d  Wrong upstreamIface name %s\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats\0".as_ptr()) as *const u8), (5515 as i32), (((&raw mut (*(data)).upstreamIface)) as *mut u8)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d  Wrong upstreamIface name %s\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats\0".as_ptr()) as *const u8), (5515 as i32), (((&raw mut (*(data)).upstreamIface)) as *mut u8));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d  Wrong upstreamIface name %s\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats\0".as_ptr()) as *const u8), (5515 as i32), (((&raw mut (*(data)).upstreamIface)) as *mut u8));
                }
            }
        }
    } else {
        if ((upstream_type) == ((((2 as i32)) as u32))) {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d  query wifi-backhaul stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats\0".as_ptr()) as *const u8), (5517 as i32));
                    }
                }
            }
            rc = rmnet_ipa3_query_tethering_stats_wifi(data, ((0 as i32)) != 0);
            if (rc) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d wlan WAN_IOC_QUERY_TETHER_STATS failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats\0".as_ptr()) as *const u8), (5521 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d wlan WAN_IOC_QUERY_TETHER_STATS failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats\0".as_ptr()) as *const u8), (5521 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d wlan WAN_IOC_QUERY_TETHER_STATS failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats\0".as_ptr()) as *const u8), (5521 as i32));
                        }
                    }
                }
                return rc;
            }
        } else {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d  query modem-backhaul stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats\0".as_ptr()) as *const u8), (5525 as i32));
                    }
                }
            }
            rc = rmnet_ipa3_query_tethering_stats_modem(data, ((0 as i32)) != 0);
            if (rc) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d modem WAN_IOC_QUERY_TETHER_STATS failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats\0".as_ptr()) as *const u8), (5529 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d modem WAN_IOC_QUERY_TETHER_STATS failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats\0".as_ptr()) as *const u8), (5529 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d modem WAN_IOC_QUERY_TETHER_STATS failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats\0".as_ptr()) as *const u8), (5529 as i32));
                        }
                    }
                }
                return rc;
            }
        }
    }
    return rc;
}

// source line 5536
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_ipa3_query_tethering_stats_all(mut data: *mut wan_ioctl_query_tether_stats_all) -> i32 {
    let mut tether_stats: wan_ioctl_query_tether_stats = core::mem::zeroed::<wan_ioctl_query_tether_stats>();
    let mut upstream_type: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    memset((((((&raw mut (tether_stats))) as *mut wan_ioctl_query_tether_stats)) as *mut core::ffi::c_void), (0 as i32), (104u64));
    (*((((&raw mut (*(data)).upstreamIface)) as *mut u8)).wrapping_offset(((15 as i32)) as isize)) = (0 as u8);
    upstream_type = find_upstream_type((((((&raw mut (*(data)).upstreamIface)) as *mut u8)) as *const u8));
    if ((upstream_type) == ((((3 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d  Wrong upstreamIface name %s\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_all\0".as_ptr()) as *const u8), (5553 as i32), (((&raw mut (*(data)).upstreamIface)) as *mut u8)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d  Wrong upstreamIface name %s\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_all\0".as_ptr()) as *const u8), (5553 as i32), (((&raw mut (*(data)).upstreamIface)) as *mut u8));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d  Wrong upstreamIface name %s\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_all\0".as_ptr()) as *const u8), (5553 as i32), (((&raw mut (*(data)).upstreamIface)) as *mut u8));
                }
            }
        }
    } else {
        if ((upstream_type) == ((((2 as i32)) as u32))) {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d  query wifi-backhaul stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_all\0".as_ptr()) as *const u8), (5555 as i32));
                    }
                }
            }
            if ((((ipa3_ctx_get_type((0 as u32))) < ((17 as i32)))) || ((!(ipa3_ctx_get_flag((((1 as i32)) as u32)))))) {
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d hw version %d,hw_stats.enabled %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_all\0".as_ptr()) as *const u8), (5560 as i32), ipa3_ctx_get_type((0 as u32)), ((ipa3_ctx_get_flag((((1 as i32)) as u32))) as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d hw version %d,hw_stats.enabled %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_all\0".as_ptr()) as *const u8), (5560 as i32), ipa3_ctx_get_type((0 as u32)), ((ipa3_ctx_get_flag((((1 as i32)) as u32))) as i32));
                        }
                    }
                }
                rc = rmnet_ipa3_query_tethering_stats_wifi((((&raw mut (tether_stats))) as *mut wan_ioctl_query_tether_stats), ((*(data)).reset_stats) != 0);
                if (rc) != 0 {
                    {
                        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"rmnet_ipa3_query_tethering_stats_all\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d wlan WAN_IOC_QUERY_TETHER_STATS failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_all\0".as_ptr()) as *const u8), (5565 as i32)) };
}
 };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d wlan WAN_IOC_QUERY_TETHER_STATS failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_all\0".as_ptr()) as *const u8), (5565 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d wlan WAN_IOC_QUERY_TETHER_STATS failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_all\0".as_ptr()) as *const u8), (5565 as i32));
                            }
                        }
                    }
                    return rc;
                }
                (*(data)).tx_bytes = (((tether_stats).ipv4_tx_bytes).wrapping_add((tether_stats).ipv6_tx_bytes));
                (*(data)).rx_bytes = (((tether_stats).ipv4_rx_bytes).wrapping_add((tether_stats).ipv6_rx_bytes));
            } else {
                rc = rmnet_ipa3_query_tethering_stats_fnr(data);
                if (rc) != 0 {
                    {
                        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"rmnet_ipa3_query_tethering_stats_all\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d wlan WAN_IOC_QUERY_TETHER_STATS failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_all\0".as_ptr()) as *const u8), (5576 as i32)) };
}
 };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d wlan WAN_IOC_QUERY_TETHER_STATS failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_all\0".as_ptr()) as *const u8), (5576 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d wlan WAN_IOC_QUERY_TETHER_STATS failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_all\0".as_ptr()) as *const u8), (5576 as i32));
                            }
                        }
                    }
                    return rc;
                }
            }
        } else {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d  query modem-backhaul stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_all\0".as_ptr()) as *const u8), (5581 as i32));
                    }
                }
            }
            (tether_stats).ipa_client = (*(data)).ipa_client;
            if ((((ipa3_ctx_get_type((0 as u32))) < ((14 as i32)))) || ((!(ipa3_ctx_get_flag((((1 as i32)) as u32)))))) {
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d hw version %d,hw_stats.enabled %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_all\0".as_ptr()) as *const u8), (5587 as i32), ipa3_ctx_get_type((0 as u32)), ((ipa3_ctx_get_flag((((1 as i32)) as u32))) as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d hw version %d,hw_stats.enabled %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_all\0".as_ptr()) as *const u8), (5587 as i32), ipa3_ctx_get_type((0 as u32)), ((ipa3_ctx_get_flag((((1 as i32)) as u32))) as i32));
                        }
                    }
                }
                rc = rmnet_ipa3_query_tethering_stats_modem((((&raw mut (tether_stats))) as *mut wan_ioctl_query_tether_stats), ((*(data)).reset_stats) != 0);
                if (rc) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa-wan %s:%d modem QUERY_TETHER_STATS failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_all\0".as_ptr()) as *const u8), (5592 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d modem QUERY_TETHER_STATS failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_all\0".as_ptr()) as *const u8), (5592 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d modem QUERY_TETHER_STATS failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_all\0".as_ptr()) as *const u8), (5592 as i32));
                            }
                        }
                    }
                    return rc;
                }
            } else {
                rc = rmnet_ipa3_query_tethering_stats_hw((((&raw mut (tether_stats))) as *mut wan_ioctl_query_tether_stats), ((*(data)).reset_stats) != 0);
                if (rc) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa-wan %s:%d modem QUERY_TETHER_STATS failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_all\0".as_ptr()) as *const u8), (5600 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d modem QUERY_TETHER_STATS failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_all\0".as_ptr()) as *const u8), (5600 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d modem QUERY_TETHER_STATS failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_tethering_stats_all\0".as_ptr()) as *const u8), (5600 as i32));
                            }
                        }
                    }
                    return rc;
                }
            }
            (*(data)).tx_bytes = (((tether_stats).ipv4_tx_bytes).wrapping_add((tether_stats).ipv6_tx_bytes));
            (*(data)).rx_bytes = (((tether_stats).ipv4_rx_bytes).wrapping_add((tether_stats).ipv6_rx_bytes));
        }
    }
    return rc;
}

// source line 5612
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_ipa3_reset_tethering_stats(mut data: *mut wan_ioctl_reset_tether_stats) -> i32 {
    let mut upstream_type: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    (*((((&raw mut (*(data)).upstreamIface)) as *mut u8)).wrapping_offset(((15 as i32)) as isize)) = (0 as u8);
    upstream_type = find_upstream_type((((((&raw mut (*(data)).upstreamIface)) as *mut u8)) as *const u8));
    if ((upstream_type) == ((((3 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d  Wrong upstreamIface name %s\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_reset_tethering_stats\0".as_ptr()) as *const u8), (5625 as i32), (((&raw mut (*(data)).upstreamIface)) as *mut u8)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d  Wrong upstreamIface name %s\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_reset_tethering_stats\0".as_ptr()) as *const u8), (5625 as i32), (((&raw mut (*(data)).upstreamIface)) as *mut u8));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d  Wrong upstreamIface name %s\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_reset_tethering_stats\0".as_ptr()) as *const u8), (5625 as i32), (((&raw mut (*(data)).upstreamIface)) as *mut u8));
                }
            }
        }
    } else {
        if ((upstream_type) == ((((2 as i32)) as u32))) {
            {
                { {
}
_printk(((b"\x013ipa-wan %s:%d  reset wifi-backhaul stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_reset_tethering_stats\0".as_ptr()) as *const u8), (5627 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d  reset wifi-backhaul stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_reset_tethering_stats\0".as_ptr()) as *const u8), (5627 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d  reset wifi-backhaul stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_reset_tethering_stats\0".as_ptr()) as *const u8), (5627 as i32));
                    }
                }
            }
            rc = rmnet_ipa3_query_tethering_stats_wifi((core::ptr::null_mut::<core::ffi::c_void>() as *mut wan_ioctl_query_tether_stats), ((1 as i32)) != 0);
            if (rc) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d reset WLAN stats failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_reset_tethering_stats\0".as_ptr()) as *const u8), (5631 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d reset WLAN stats failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_reset_tethering_stats\0".as_ptr()) as *const u8), (5631 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d reset WLAN stats failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_reset_tethering_stats\0".as_ptr()) as *const u8), (5631 as i32));
                        }
                    }
                }
                return rc;
            }
        } else {
            {
                { {
}
_printk(((b"\x013ipa-wan %s:%d  reset modem-backhaul stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_reset_tethering_stats\0".as_ptr()) as *const u8), (5635 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d  reset modem-backhaul stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_reset_tethering_stats\0".as_ptr()) as *const u8), (5635 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d  reset modem-backhaul stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_reset_tethering_stats\0".as_ptr()) as *const u8), (5635 as i32));
                    }
                }
            }
            rc = rmnet_ipa3_query_tethering_stats_modem((core::ptr::null_mut::<core::ffi::c_void>() as *mut wan_ioctl_query_tether_stats), ((1 as i32)) != 0);
            if (rc) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d reset MODEM stats failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_reset_tethering_stats\0".as_ptr()) as *const u8), (5639 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d reset MODEM stats failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_reset_tethering_stats\0".as_ptr()) as *const u8), (5639 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d reset MODEM stats failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_reset_tethering_stats\0".as_ptr()) as *const u8), (5639 as i32));
                        }
                    }
                }
                return rc;
            }
        }
    }
    return rc;
}

// source line 5655
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_broadcast_quota_reach_ind(mut mux_id: u32, mut upstream_type: u32, mut is_warning_limit: bool) {
    let mut alert_msg: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    let mut iface_name_m: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    let mut iface_name_l: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    let mut envp: [*mut u8; 4] = { let mut __init: [*mut u8; 4] = core::mem::zeroed();
__init[0] = (((&raw mut (alert_msg))) as *mut u8);
__init[1] = (((&raw mut (iface_name_l))) as *mut u8);
__init[2] = (((&raw mut (iface_name_m))) as *mut u8);
__init[3] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
__init };
    let mut res: i32 = 0 as i32;
    let mut index: i32 = 0 as i32;
    if ((upstream_type) == ((((3 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d  Wrong upstreamIface type %d\n\0".as_ptr()) as *const u8), ((b"ipa3_broadcast_quota_reach_ind\0".as_ptr()) as *const u8), (5668 as i32), upstream_type) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d  Wrong upstreamIface type %d\n\0".as_ptr()) as *const u8), ((b"ipa3_broadcast_quota_reach_ind\0".as_ptr()) as *const u8), (5668 as i32), upstream_type);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d  Wrong upstreamIface type %d\n\0".as_ptr()) as *const u8), ((b"ipa3_broadcast_quota_reach_ind\0".as_ptr()) as *const u8), (5668 as i32), upstream_type);
                }
            }
        }
        return;
    } else {
        if ((upstream_type) == ((((2 as i32)) as u32))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_broadcast_quota_reach_ind\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d Quota indication is not supported for WLAN\n\0".as_ptr()) as *const u8), ((b"ipa3_broadcast_quota_reach_ind\0".as_ptr()) as *const u8), (5672 as i32)) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Quota indication is not supported for WLAN\n\0".as_ptr()) as *const u8), ((b"ipa3_broadcast_quota_reach_ind\0".as_ptr()) as *const u8), (5672 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Quota indication is not supported for WLAN\n\0".as_ptr()) as *const u8), ((b"ipa3_broadcast_quota_reach_ind\0".as_ptr()) as *const u8), (5672 as i32));
                    }
                }
            }
            return;
        } else {
            if ((upstream_type) == ((((1 as i32)) as u32))) {
                index = ipa3_find_mux_channel_index(mux_id);
                if ((index) == ((15 as i32))) {
                    {
                        { {
}
_printk(((b"\x013ipa-wan %s:%d %u is an mux ID\n\0".as_ptr()) as *const u8), ((b"ipa3_broadcast_quota_reach_ind\0".as_ptr()) as *const u8), (5677 as i32), mux_id) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d %u is an mux ID\n\0".as_ptr()) as *const u8), ((b"ipa3_broadcast_quota_reach_ind\0".as_ptr()) as *const u8), (5677 as i32), mux_id);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d %u is an mux ID\n\0".as_ptr()) as *const u8), ((b"ipa3_broadcast_quota_reach_ind\0".as_ptr()) as *const u8), (5677 as i32), mux_id);
                            }
                        }
                    }
                    return;
                }
            }
        }
    }
    if (!(is_warning_limit)) {
        res = snprintf((((&raw mut (alert_msg))) as *mut u8), (((64 as i32)) as u64), ((b"ALERT_NAME=%s\0".as_ptr()) as *const u8), ((b"quotaReachedAlert\0".as_ptr()) as *mut u8));
    } else {
        res = snprintf((((&raw mut (alert_msg))) as *mut u8), (((64 as i32)) as u64), ((b"ALERT_NAME=%s\0".as_ptr()) as *const u8), ((b"warningReachedAlert\0".as_ptr()) as *mut u8));
    }
    if ((res) >= ((64 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d message too long (%d)\0".as_ptr()) as *const u8), ((b"ipa3_broadcast_quota_reach_ind\0".as_ptr()) as *const u8), (5688 as i32), res) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d message too long (%d)\0".as_ptr()) as *const u8), ((b"ipa3_broadcast_quota_reach_ind\0".as_ptr()) as *const u8), (5688 as i32), res);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d message too long (%d)\0".as_ptr()) as *const u8), ((b"ipa3_broadcast_quota_reach_ind\0".as_ptr()) as *const u8), (5688 as i32), res);
                }
            }
        }
        return;
    }
    if ((upstream_type) == ((((1 as i32)) as u32))) {
        res = snprintf((((&raw mut (iface_name_l))) as *mut u8), (((64 as i32)) as u64), ((b"UPSTREAM=%s\0".as_ptr()) as *const u8), (((&raw mut ((*((((&raw mut (*(rmnet_ipa3_ctx)).mux_channel)) as *mut ipa3_rmnet_mux_val)).wrapping_offset((index) as isize))).vchannel_name)) as *mut i8));
    } else {
        res = snprintf((((&raw mut (iface_name_l))) as *mut u8), (((64 as i32)) as u64), ((b"UPSTREAM=%s\0".as_ptr()) as *const u8), ((b"wlan0\0".as_ptr()) as *mut u8));
    }
    if ((res) >= ((64 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d message too long (%d)\0".as_ptr()) as *const u8), ((b"ipa3_broadcast_quota_reach_ind\0".as_ptr()) as *const u8), (5702 as i32), res) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d message too long (%d)\0".as_ptr()) as *const u8), ((b"ipa3_broadcast_quota_reach_ind\0".as_ptr()) as *const u8), (5702 as i32), res);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d message too long (%d)\0".as_ptr()) as *const u8), ((b"ipa3_broadcast_quota_reach_ind\0".as_ptr()) as *const u8), (5702 as i32), res);
                }
            }
        }
        return;
    }
    if ((upstream_type) == ((((1 as i32)) as u32))) {
        res = snprintf((((&raw mut (iface_name_m))) as *mut u8), (((64 as i32)) as u64), ((b"INTERFACE=%s\0".as_ptr()) as *const u8), (((&raw mut ((*((((&raw mut (*(rmnet_ipa3_ctx)).mux_channel)) as *mut ipa3_rmnet_mux_val)).wrapping_offset((index) as isize))).vchannel_name)) as *mut i8));
    } else {
        res = snprintf((((&raw mut (iface_name_m))) as *mut u8), (((64 as i32)) as u64), ((b"INTERFACE=%s\0".as_ptr()) as *const u8), ((b"wlan0\0".as_ptr()) as *mut u8));
    }
    if ((res) >= ((64 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d message too long (%d)\0".as_ptr()) as *const u8), ((b"ipa3_broadcast_quota_reach_ind\0".as_ptr()) as *const u8), (5718 as i32), res) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d message too long (%d)\0".as_ptr()) as *const u8), ((b"ipa3_broadcast_quota_reach_ind\0".as_ptr()) as *const u8), (5718 as i32), res);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d message too long (%d)\0".as_ptr()) as *const u8), ((b"ipa3_broadcast_quota_reach_ind\0".as_ptr()) as *const u8), (5718 as i32), res);
                }
            }
        }
        return;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d putting nlmsg: <%s> <%s> <%s>\n\0".as_ptr()) as *const u8), ((b"ipa3_broadcast_quota_reach_ind\0".as_ptr()) as *const u8), (5723 as i32), (((&raw mut (alert_msg))) as *mut u8), (((&raw mut (iface_name_l))) as *mut u8), (((&raw mut (iface_name_m))) as *mut u8));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d putting nlmsg: <%s> <%s> <%s>\n\0".as_ptr()) as *const u8), ((b"ipa3_broadcast_quota_reach_ind\0".as_ptr()) as *const u8), (5723 as i32), (((&raw mut (alert_msg))) as *mut u8), (((&raw mut (iface_name_l))) as *mut u8), (((&raw mut (iface_name_m))) as *mut u8));
            }
        }
    }
    kobject_uevent_env((((&raw mut ((*((if ((!(rmnet_ipa3_ctx).is_null()) && (!((*(rmnet_ipa3_ctx)).wwan_priv).is_null())) { (*((*(rmnet_ipa3_ctx)).wwan_priv)).net } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device) }))).dev).kobj)) as *mut kobject), (((2 as i32)) as u32), (((&raw mut (envp))) as *mut *mut u8));
    rmnet_ipa_send_quota_reach_ind(is_warning_limit);
}

// source line 5739
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_q6_handshake_complete(mut ssr_bootup: bool) {
    if ssr_bootup {
        ipa3_proxy_clk_unvote();
        rmnet_ipa_send_ssr_notification(((1 as i32)) != 0);
        rmnet_ipa_get_network_stats_and_update();
    }
    if (*(ipa3_ctx)).ipa_mhi_proxy {
        imp_handle_modem_ready();
    }
    ipa3_set_modem_up(((1 as i32)) != 0);
    if (*(ipa3_ctx)).ipa_config_is_mhi {
        ipa_send_mhi_endp_ind_to_modem();
    }
    if ((((((*(ipa3_ctx)).ipa_wdi_opt_dpath) as i32)) != 0) && ((((ipa_wdi_opt_dpath_ctrl_enabled((0 as u32))) as i32)) != 0)) {
        ipa3_setup_wlan_ctrl_ready_req();
    }
}

// source line 5773
#[inline(always)]
unsafe extern "C" fn rmnet_ipa3_check_any_client_inited(mut device_type: u32) -> bool {
    let mut i: i32 = (0 as i32);
    let mut teth_ptr: *mut ipa_tether_device_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_tether_device_info);
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((16 as i32)))) { break '__kf_loop_1; }
            teth_ptr = (((((((&raw mut (*(rmnet_ipa3_ctx)).tether_device)) as *mut ipa_tether_device_info)).wrapping_offset((device_type) as isize))) as *mut ipa_tether_device_info);
            if ((((((((*((((&raw mut (*(teth_ptr)).lan_client)) as *mut ipa_lan_client)).wrapping_offset((i) as isize))).client_idx) as i32)) != (((1 as i32)).wrapping_neg()))) && ((((((*((((&raw mut (*(teth_ptr)).lan_client)) as *mut ipa_lan_client)).wrapping_offset((i) as isize))).inited) as i32)) != 0)) {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d Found client index: %d which is inited\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_check_any_client_inited\0".as_ptr()) as *const u8), (5787 as i32), i) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Found client index: %d which is inited\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_check_any_client_inited\0".as_ptr()) as *const u8), (5787 as i32), i);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Found client index: %d which is inited\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_check_any_client_inited\0".as_ptr()) as *const u8), (5787 as i32), i);
                        }
                    }
                }
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 5795
#[inline(always)]
unsafe extern "C" fn rmnet_ipa3_get_lan_client_info(mut device_type: u32, mut mac: *mut u8) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut teth_ptr: *mut ipa_tether_device_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_tether_device_info);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Client MAC %02x:%02x:%02x:%02x:%02x:%02x\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_get_lan_client_info\0".as_ptr()) as *const u8), (5806 as i32), (((*(mac).wrapping_offset(((0 as i32)) as isize))) as i32), (((*(mac).wrapping_offset(((1 as i32)) as isize))) as i32), (((*(mac).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(mac).wrapping_offset(((3 as i32)) as isize))) as i32), (((*(mac).wrapping_offset(((4 as i32)) as isize))) as i32), (((*(mac).wrapping_offset(((5 as i32)) as isize))) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Client MAC %02x:%02x:%02x:%02x:%02x:%02x\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_get_lan_client_info\0".as_ptr()) as *const u8), (5806 as i32), (((*(mac).wrapping_offset(((0 as i32)) as isize))) as i32), (((*(mac).wrapping_offset(((1 as i32)) as isize))) as i32), (((*(mac).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(mac).wrapping_offset(((3 as i32)) as isize))) as i32), (((*(mac).wrapping_offset(((4 as i32)) as isize))) as i32), (((*(mac).wrapping_offset(((5 as i32)) as isize))) as i32));
            }
        }
    }
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((16 as i32)))) { break '__kf_loop_1; }
            teth_ptr = (((((((&raw mut (*(rmnet_ipa3_ctx)).tether_device)) as *mut ipa_tether_device_info)).wrapping_offset((device_type) as isize))) as *mut ipa_tether_device_info);
            if ((memcmp((((((&raw mut ((*((((&raw mut (*(teth_ptr)).lan_client)) as *mut ipa_lan_client)).wrapping_offset((i) as isize))).mac)) as *mut u8)) as *const core::ffi::c_void), ((mac) as *const core::ffi::c_void), (((6 as i32)) as u64))) == ((0 as i32))) {
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Matched client index: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_get_lan_client_info\0".as_ptr()) as *const u8), (5815 as i32), i);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Matched client index: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_get_lan_client_info\0".as_ptr()) as *const u8), (5815 as i32), i);
                        }
                    }
                }
                return i;
            }
        }
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 5823
#[inline(always)]
unsafe extern "C" fn rmnet_ipa3_delete_lan_client_info(mut device_type: u32, mut lan_clnt_idx: i32) -> i32 {
    let mut lan_client: *mut ipa_lan_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lan_client);
    let mut i: i32 = 0 as i32;
    let mut teth_ptr: *mut ipa_tether_device_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_tether_device_info);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Delete lan client info: %d, %d, %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_delete_lan_client_info\0".as_ptr()) as *const u8), (5835 as i32), ((*((((&raw mut (*(rmnet_ipa3_ctx)).tether_device)) as *mut ipa_tether_device_info)).wrapping_offset((device_type) as isize))).num_clients, lan_clnt_idx, device_type);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Delete lan client info: %d, %d, %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_delete_lan_client_info\0".as_ptr()) as *const u8), (5835 as i32), ((*((((&raw mut (*(rmnet_ipa3_ctx)).tether_device)) as *mut ipa_tether_device_info)).wrapping_offset((device_type) as isize))).num_clients, lan_clnt_idx, device_type);
            }
        }
    }
    if ((((device_type) >= ((((4 as i32)) as u32)))) || (((device_type) < ((0 as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Invalid Device type: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_delete_lan_client_info\0".as_ptr()) as *const u8), (5840 as i32), device_type) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Invalid Device type: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_delete_lan_client_info\0".as_ptr()) as *const u8), (5840 as i32), device_type);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Invalid Device type: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_delete_lan_client_info\0".as_ptr()) as *const u8), (5840 as i32), device_type);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    teth_ptr = (((((((&raw mut (*(rmnet_ipa3_ctx)).tether_device)) as *mut ipa_tether_device_info)).wrapping_offset((device_type) as isize))) as *mut ipa_tether_device_info);
    if ((((lan_clnt_idx) as u32)) == ((4294967295 as u32))) {
        memset(((teth_ptr) as *mut core::ffi::c_void), (0 as i32), (172u64));
        (*(teth_ptr)).ul_src_pipe = ((1 as i32)).wrapping_neg();
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((16 as i32)))) { break '__kf_loop_1; }
                ((*((((&raw mut (*(teth_ptr)).lan_client)) as *mut ipa_lan_client)).wrapping_offset((i) as isize))).client_idx = ((((1 as i32)).wrapping_neg()) as i8);
            }
        }
    } else {
        lan_client = (((((((&raw mut (*(teth_ptr)).lan_client)) as *mut ipa_lan_client)).wrapping_offset((lan_clnt_idx) as isize))) as *mut ipa_lan_client);
        memset(((lan_client) as *mut core::ffi::c_void), (0 as i32), (8u64));
        (*(lan_client)).client_idx = ((((1 as i32)).wrapping_neg()) as i8);
        { let __lp = ((&raw mut ((*((((&raw mut (*(rmnet_ipa3_ctx)).tether_device)) as *mut ipa_tether_device_info)).wrapping_offset((device_type) as isize))).num_clients)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    }
    return (0 as i32);
}

// source line 5868
unsafe extern "C" fn rmnet_ipa_get_hw_fnr_stats_v2(mut client: *mut ipa_lan_client_cntr_index, mut data: *mut wan_ioctl_query_per_client_stats, mut query: *mut ipa_ioc_flt_rt_query) -> i32 {
    let mut num_counters: i32 = 0 as i32;
    (*(query)).start_id = (*(client)).ul_cnt_idx;
    (*(query)).end_id = (*(client)).dl_cnt_idx;
    (*(query)).reset = (*(data)).reset_stats;
    num_counters = (((((((*(query)).end_id) as i32)).wrapping_sub((((*(query)).start_id) as i32)))).wrapping_add((1 as i32)));
    if ((num_counters) != ((2 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Dont support more than 2 counter\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_get_hw_fnr_stats_v2\0".as_ptr()) as *const u8), (5882 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Dont support more than 2 counter\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_get_hw_fnr_stats_v2\0".as_ptr()) as *const u8), (5882 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Dont support more than 2 counter\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_get_hw_fnr_stats_v2\0".as_ptr()) as *const u8), (5882 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d  Start/End %u/%u, num counters = %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_get_hw_fnr_stats_v2\0".as_ptr()) as *const u8), (5887 as i32), (((*(query)).start_id) as i32), (((*(query)).end_id) as i32), num_counters);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d  Start/End %u/%u, num counters = %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_get_hw_fnr_stats_v2\0".as_ptr()) as *const u8), (5887 as i32), (((*(query)).start_id) as i32), (((*(query)).end_id) as i32), num_counters);
            }
        }
    }
    (*(query)).stats = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((num_counters) as u64), (16u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((num_counters) as u64), (16u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as u64);
    if (!(((*(query)).stats) != 0)) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Failed to allocate memory for query stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_get_hw_fnr_stats_v2\0".as_ptr()) as *const u8), (5894 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to allocate memory for query stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_get_hw_fnr_stats_v2\0".as_ptr()) as *const u8), (5894 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to allocate memory for query stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_get_hw_fnr_stats_v2\0".as_ptr()) as *const u8), (5894 as i32));
                    }
                }
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    if (ipa_get_flt_rt_stats(query)) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Failed to request stats from h/w\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_get_hw_fnr_stats_v2\0".as_ptr()) as *const u8), (5899 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to request stats from h/w\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_get_hw_fnr_stats_v2\0".as_ptr()) as *const u8), (5899 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to request stats from h/w\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_get_hw_fnr_stats_v2\0".as_ptr()) as *const u8), (5899 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ul: bytes = %llu, pkts = %u, pkts_hash = %u\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_get_hw_fnr_stats_v2\0".as_ptr()) as *const u8), (5906 as i32), ((*((((*(query)).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((0 as i32)) as isize))).num_bytes, ((*((((*(query)).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((0 as i32)) as isize))).num_pkts, ((*((((*(query)).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((0 as i32)) as isize))).num_pkts_hash);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ul: bytes = %llu, pkts = %u, pkts_hash = %u\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_get_hw_fnr_stats_v2\0".as_ptr()) as *const u8), (5906 as i32), ((*((((*(query)).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((0 as i32)) as isize))).num_bytes, ((*((((*(query)).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((0 as i32)) as isize))).num_pkts, ((*((((*(query)).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((0 as i32)) as isize))).num_pkts_hash);
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d dl: bytes = %llu, pkts = %u, pkts_hash = %u\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_get_hw_fnr_stats_v2\0".as_ptr()) as *const u8), (5910 as i32), ((*((((*(query)).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((1 as i32)) as isize))).num_bytes, ((*((((*(query)).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((1 as i32)) as isize))).num_pkts, ((*((((*(query)).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((1 as i32)) as isize))).num_pkts_hash);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d dl: bytes = %llu, pkts = %u, pkts_hash = %u\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_get_hw_fnr_stats_v2\0".as_ptr()) as *const u8), (5910 as i32), ((*((((*(query)).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((1 as i32)) as isize))).num_bytes, ((*((((*(query)).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((1 as i32)) as isize))).num_pkts, ((*((((*(query)).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((1 as i32)) as isize))).num_pkts_hash);
            }
        }
    }
    return (0 as i32);
}

// source line 5926
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_ipa3_set_lan_client_info(mut data: *mut wan_ioctl_lan_client_info) -> i32 {
    let mut lan_client: *mut ipa_lan_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lan_client);
    let mut client_index: *mut ipa_lan_client_cntr_index = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lan_client_cntr_index);
    let mut teth_ptr: *mut ipa_tether_device_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_tether_device_info);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Client MAC %02x:%02x:%02x:%02x:%02x:%02x\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_lan_client_info\0".as_ptr()) as *const u8), (5937 as i32), (((*((((&raw mut (*(data)).mac)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (*(data)).mac)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (*(data)).mac)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (*(data)).mac)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut (*(data)).mac)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut (*(data)).mac)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Client MAC %02x:%02x:%02x:%02x:%02x:%02x\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_lan_client_info\0".as_ptr()) as *const u8), (5937 as i32), (((*((((&raw mut (*(data)).mac)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (*(data)).mac)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (*(data)).mac)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (*(data)).mac)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut (*(data)).mac)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut (*(data)).mac)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32));
            }
        }
    }
    if (((((*(data)).device_type) >= ((((4 as i32)) as u32)))) || ((((*(data)).device_type) < ((0 as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Invalid Device type: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_lan_client_info\0".as_ptr()) as *const u8), (5942 as i32), (*(data)).device_type) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Invalid Device type: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_lan_client_info\0".as_ptr()) as *const u8), (5942 as i32), (*(data)).device_type);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Invalid Device type: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_lan_client_info\0".as_ptr()) as *const u8), (5942 as i32), (*(data)).device_type);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((*(data)).client_idx) as i32)) >= ((16 as i32)))) || ((((((*(data)).client_idx) as i32)) < ((0 as i32))))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Invalid Client Index: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_lan_client_info\0".as_ptr()) as *const u8), (5949 as i32), (((*(data)).client_idx) as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Invalid Client Index: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_lan_client_info\0".as_ptr()) as *const u8), (5949 as i32), (((*(data)).client_idx) as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Invalid Client Index: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_lan_client_info\0".as_ptr()) as *const u8), (5949 as i32), (((*(data)).client_idx) as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (!((((((((*(data)).ul_cnt_idx) as i32)) > ((0 as i32)))) && ((((((*(data)).dl_cnt_idx) as i32)) == ((((((*(data)).ul_cnt_idx) as i32)).wrapping_add((1 as i32))))))))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Invalid counter indices %u, %u\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_lan_client_info\0".as_ptr()) as *const u8), (5957 as i32), (((*(data)).ul_cnt_idx) as i32), (((*(data)).dl_cnt_idx) as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Invalid counter indices %u, %u\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_lan_client_info\0".as_ptr()) as *const u8), (5957 as i32), (((*(data)).ul_cnt_idx) as i32), (((*(data)).dl_cnt_idx) as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Invalid counter indices %u, %u\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_lan_client_info\0".as_ptr()) as *const u8), (5957 as i32), (((*(data)).ul_cnt_idx) as i32), (((*(data)).dl_cnt_idx) as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(rmnet_ipa3_ctx)).per_client_stats_guard)) as *mut mutex));
    if ((*(data)).client_init) != 0 {
        if (((*((((&raw mut ((*((((&raw mut (*(rmnet_ipa3_ctx)).tether_device)) as *mut ipa_tether_device_info)).wrapping_offset(((*(data)).device_type) as isize))).lan_client)) as *mut ipa_lan_client)).wrapping_offset(((*(data)).client_idx) as isize))).inited) != 0 {
            {
                { {
}
_printk(((b"\x013ipa-wan %s:%d Client already inited: %d:%d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_lan_client_info\0".as_ptr()) as *const u8), (5967 as i32), (*(data)).device_type, (((*(data)).client_idx) as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Client already inited: %d:%d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_lan_client_info\0".as_ptr()) as *const u8), (5967 as i32), (*(data)).device_type, (((*(data)).client_idx) as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Client already inited: %d:%d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_lan_client_info\0".as_ptr()) as *const u8), (5967 as i32), (*(data)).device_type, (((*(data)).client_idx) as i32));
                    }
                }
            }
            mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).per_client_stats_guard)) as *mut mutex));
            return ((22 as i32)).wrapping_neg();
        }
    }
    teth_ptr = (((((((&raw mut (*(rmnet_ipa3_ctx)).tether_device)) as *mut ipa_tether_device_info)).wrapping_offset(((*(data)).device_type) as isize))) as *mut ipa_tether_device_info);
    lan_client = (((((((&raw mut (*(teth_ptr)).lan_client)) as *mut ipa_lan_client)).wrapping_offset(((*(data)).client_idx) as isize))) as *mut ipa_lan_client);
    client_index = (((((((&raw mut (*(teth_ptr)).lan_client_indices)) as *mut ipa_lan_client_cntr_index)).wrapping_offset(((*(data)).client_idx) as isize))) as *mut ipa_lan_client_cntr_index);
    memcpy((((((&raw mut (*(lan_client)).mac)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(data)).mac)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64));
    (*(lan_client)).client_idx = (*(data)).client_idx;
    ((*((((&raw mut (*(rmnet_ipa3_ctx)).tether_device)) as *mut ipa_tether_device_info)).wrapping_offset(((*(data)).device_type) as isize))).ul_src_pipe = ipa_get_ep_mapping((*(data)).ul_src_pipe);
    if (!((((*((((&raw mut (*(rmnet_ipa3_ctx)).tether_device)) as *mut ipa_tether_device_info)).wrapping_offset(((*(data)).device_type) as isize))).hdr_len) != 0)) {
        ((*((((&raw mut (*(rmnet_ipa3_ctx)).tether_device)) as *mut ipa_tether_device_info)).wrapping_offset(((*(data)).device_type) as isize))).hdr_len = (*(data)).hdr_len;
    }
    (*(client_index)).ul_cnt_idx = (*(data)).ul_cnt_idx;
    (*(client_index)).dl_cnt_idx = (*(data)).dl_cnt_idx;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Device type %d, ul/dl = %d/%d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_lan_client_info\0".as_ptr()) as *const u8), (5995 as i32), (*(data)).device_type, (((*(data)).ul_cnt_idx) as i32), (((*(data)).dl_cnt_idx) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Device type %d, ul/dl = %d/%d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_lan_client_info\0".as_ptr()) as *const u8), (5995 as i32), (*(data)).device_type, (((*(data)).ul_cnt_idx) as i32), (((*(data)).dl_cnt_idx) as i32));
            }
        }
    }
    (*(lan_client)).inited = (((1 as i32)) as u8);
    { let __lp = ((&raw mut ((*((((&raw mut (*(rmnet_ipa3_ctx)).tether_device)) as *mut ipa_tether_device_info)).wrapping_offset(((*(data)).device_type) as isize))).num_clients)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Set the lan client info: %d, %d, %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_lan_client_info\0".as_ptr()) as *const u8), (6004 as i32), (((*(lan_client)).client_idx) as i32), ((*((((&raw mut (*(rmnet_ipa3_ctx)).tether_device)) as *mut ipa_tether_device_info)).wrapping_offset(((*(data)).device_type) as isize))).ul_src_pipe, ((*((((&raw mut (*(rmnet_ipa3_ctx)).tether_device)) as *mut ipa_tether_device_info)).wrapping_offset(((*(data)).device_type) as isize))).num_clients);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Set the lan client info: %d, %d, %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_set_lan_client_info\0".as_ptr()) as *const u8), (6004 as i32), (((*(lan_client)).client_idx) as i32), ((*((((&raw mut (*(rmnet_ipa3_ctx)).tether_device)) as *mut ipa_tether_device_info)).wrapping_offset(((*(data)).device_type) as isize))).ul_src_pipe, ((*((((&raw mut (*(rmnet_ipa3_ctx)).tether_device)) as *mut ipa_tether_device_info)).wrapping_offset(((*(data)).device_type) as isize))).num_clients);
            }
        }
    }
    mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).per_client_stats_guard)) as *mut mutex));
    return (0 as i32);
}

// source line 6022
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_ipa3_clear_lan_client_info(mut data: *mut wan_ioctl_lan_client_info) -> i32 {
    let mut lan_client: *mut ipa_lan_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lan_client);
    let mut teth_ptr: *mut ipa_tether_device_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_tether_device_info);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Client MAC %02x:%02x:%02x:%02x:%02x:%02x\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_clear_lan_client_info\0".as_ptr()) as *const u8), (6030 as i32), (((*((((&raw mut (*(data)).mac)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (*(data)).mac)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (*(data)).mac)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (*(data)).mac)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut (*(data)).mac)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut (*(data)).mac)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Client MAC %02x:%02x:%02x:%02x:%02x:%02x\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_clear_lan_client_info\0".as_ptr()) as *const u8), (6030 as i32), (((*((((&raw mut (*(data)).mac)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (*(data)).mac)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (*(data)).mac)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (*(data)).mac)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut (*(data)).mac)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut (*(data)).mac)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32));
            }
        }
    }
    if (((((*(data)).device_type) >= ((((4 as i32)) as u32)))) || ((((*(data)).device_type) < ((0 as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Invalid Device type: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_clear_lan_client_info\0".as_ptr()) as *const u8), (6035 as i32), (*(data)).device_type) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Invalid Device type: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_clear_lan_client_info\0".as_ptr()) as *const u8), (6035 as i32), (*(data)).device_type);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Invalid Device type: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_clear_lan_client_info\0".as_ptr()) as *const u8), (6035 as i32), (*(data)).device_type);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((*(data)).client_idx) as i32)) >= ((16 as i32)))) || ((((((*(data)).client_idx) as i32)) < ((0 as i32))))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Invalid Client Index: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_clear_lan_client_info\0".as_ptr()) as *const u8), (6042 as i32), (((*(data)).client_idx) as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Invalid Client Index: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_clear_lan_client_info\0".as_ptr()) as *const u8), (6042 as i32), (((*(data)).client_idx) as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Invalid Client Index: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_clear_lan_client_info\0".as_ptr()) as *const u8), (6042 as i32), (((*(data)).client_idx) as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Client : %d:%d:%d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_clear_lan_client_info\0".as_ptr()) as *const u8), (6048 as i32), (*(data)).device_type, (((*(data)).client_idx) as i32), ((*((((&raw mut (*(rmnet_ipa3_ctx)).tether_device)) as *mut ipa_tether_device_info)).wrapping_offset(((*(data)).device_type) as isize))).num_clients);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Client : %d:%d:%d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_clear_lan_client_info\0".as_ptr()) as *const u8), (6048 as i32), (*(data)).device_type, (((*(data)).client_idx) as i32), ((*((((&raw mut (*(rmnet_ipa3_ctx)).tether_device)) as *mut ipa_tether_device_info)).wrapping_offset(((*(data)).device_type) as isize))).num_clients);
            }
        }
    }
    teth_ptr = (((((((&raw mut (*(rmnet_ipa3_ctx)).tether_device)) as *mut ipa_tether_device_info)).wrapping_offset(((*(data)).device_type) as isize))) as *mut ipa_tether_device_info);
    mutex_lock((((&raw mut (*(rmnet_ipa3_ctx)).per_client_stats_guard)) as *mut mutex));
    lan_client = (((((((&raw mut (*(teth_ptr)).lan_client)) as *mut ipa_lan_client)).wrapping_offset(((*(data)).client_idx) as isize))) as *mut ipa_lan_client);
    if (!(((*(data)).client_init) != 0)) {
        if (!(((*(lan_client)).inited) != 0)) {
            {
                { {
}
_printk(((b"\x013ipa-wan %s:%d Client already de-inited: %d:%d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_clear_lan_client_info\0".as_ptr()) as *const u8), (6058 as i32), (*(data)).device_type, (((*(data)).client_idx) as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Client already de-inited: %d:%d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_clear_lan_client_info\0".as_ptr()) as *const u8), (6058 as i32), (*(data)).device_type, (((*(data)).client_idx) as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Client already de-inited: %d:%d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_clear_lan_client_info\0".as_ptr()) as *const u8), (6058 as i32), (*(data)).device_type, (((*(data)).client_idx) as i32));
                    }
                }
            }
            mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).per_client_stats_guard)) as *mut mutex));
            return ((22 as i32)).wrapping_neg();
        }
    }
    (*(lan_client)).inited = (0 as u8);
    mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).per_client_stats_guard)) as *mut mutex));
    return (0 as i32);
}

// source line 6081
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_ipa3_send_lan_client_msg(mut data: *mut wan_ioctl_send_lan_client_msg) -> i32 {
    let mut msg_meta: ipa_msg_meta = core::mem::zeroed::<ipa_msg_meta>();
    let mut rc: i32 = 0 as i32;
    let mut lan_client: *mut ipa_lan_client_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lan_client_msg);
    lan_client = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((38u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((38u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_lan_client_msg);
    if (!(!(lan_client).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Can't allocate memory for tether_info\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_send_lan_client_msg\0".as_ptr()) as *const u8), (6092 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Can't allocate memory for tether_info\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_send_lan_client_msg\0".as_ptr()) as *const u8), (6092 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Can't allocate memory for tether_info\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_send_lan_client_msg\0".as_ptr()) as *const u8), (6092 as i32));
                }
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    if (((((*(data)).client_event) != ((((30 as i32)) as u32)))) && ((((*(data)).client_event) != ((((31 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Wrong event given. Event:- %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_send_lan_client_msg\0".as_ptr()) as *const u8), (6099 as i32), (*(data)).client_event) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Wrong event given. Event:- %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_send_lan_client_msg\0".as_ptr()) as *const u8), (6099 as i32), (*(data)).client_event);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Wrong event given. Event:- %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_send_lan_client_msg\0".as_ptr()) as *const u8), (6099 as i32), (*(data)).client_event);
                }
            }
        }
        kfree(((lan_client) as *const core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut ((*(data)).lan_client).lanIface)) as *mut u8)).wrapping_offset(((31 as i32)) as isize)) = (0 as u8);
    memset((((((&raw mut (msg_meta))) as *mut ipa_msg_meta)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    memcpy(((lan_client) as *mut core::ffi::c_void), (((((&raw mut (*(data)).lan_client)) as *mut ipa_lan_client_msg)) as *const core::ffi::c_void), (38u64));
    (msg_meta).msg_type = (((*(data)).client_event) as u8);
    (msg_meta).msg_len = (((38u64)) as u16);
    rc = ipa_send_msg((((&raw mut (msg_meta))) as *mut ipa_msg_meta), ((lan_client) as *mut core::ffi::c_void), Some(rmnet_ipa_free_msg));
    if (rc) != 0 {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d ipa_send_msg failed: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_send_lan_client_msg\0".as_ptr()) as *const u8), (6112 as i32), rc) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ipa_send_msg failed: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_send_lan_client_msg\0".as_ptr()) as *const u8), (6112 as i32), rc);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ipa_send_msg failed: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_send_lan_client_msg\0".as_ptr()) as *const u8), (6112 as i32), rc);
                }
            }
        }
        kfree(((lan_client) as *const core::ffi::c_void));
        return rc;
    }
    return (0 as i32);
}

// source line 6129
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_ipa3_enable_per_client_stats(mut data: *mut bool) -> i32 {
    let mut req: *mut ipa_enable_per_client_stats_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_enable_per_client_stats_req_msg_v01);
    let mut resp: *mut ipa_enable_per_client_stats_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_enable_per_client_stats_resp_msg_v01);
    let mut rc: i32 = 0 as i32;
    req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_enable_per_client_stats_req_msg_v01);
    if (!(!(req).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Can't allocate memory for stats message\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_enable_per_client_stats\0".as_ptr()) as *const u8), (6140 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Can't allocate memory for stats message\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_enable_per_client_stats\0".as_ptr()) as *const u8), (6140 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Can't allocate memory for stats message\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_enable_per_client_stats\0".as_ptr()) as *const u8), (6140 as i32));
                }
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    resp = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_enable_per_client_stats_resp_msg_v01);
    if (!(!(resp).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Can't allocate memory for stats message\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_enable_per_client_stats\0".as_ptr()) as *const u8), (6147 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Can't allocate memory for stats message\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_enable_per_client_stats\0".as_ptr()) as *const u8), (6147 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Can't allocate memory for stats message\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_enable_per_client_stats\0".as_ptr()) as *const u8), (6147 as i32));
                }
            }
        }
        kfree(((req) as *const core::ffi::c_void));
        return ((12 as i32)).wrapping_neg();
    }
    memset(((req) as *mut core::ffi::c_void), (0 as i32), (1u64));
    memset(((resp) as *mut core::ffi::c_void), (0 as i32), (4u64));
    if (*(data)) {
        (*(req)).enable_per_client_stats = (((1 as i32)) as u8);
    } else {
        (*(req)).enable_per_client_stats = (0 as u8);
    }
    rc = ipa3_qmi_enable_per_client_stats(req, resp);
    if (rc) != 0 {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d can't enable per client stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_enable_per_client_stats\0".as_ptr()) as *const u8), (6163 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d can't enable per client stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_enable_per_client_stats\0".as_ptr()) as *const u8), (6163 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d can't enable per client stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_enable_per_client_stats\0".as_ptr()) as *const u8), (6163 as i32));
                }
            }
        }
        kfree(((req) as *const core::ffi::c_void));
        kfree(((resp) as *const core::ffi::c_void));
        return rc;
    }
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return (0 as i32);
}

// source line 6174
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_ipa3_query_per_client_stats(mut data: *mut wan_ioctl_query_per_client_stats) -> i32 {
    let mut req: *mut ipa_get_stats_per_client_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_get_stats_per_client_req_msg_v01);
    let mut resp: *mut ipa_get_stats_per_client_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_get_stats_per_client_resp_msg_v01);
    let mut rc: i32 = 0 as i32;
    let mut lan_clnt_idx: i32 = 0 as i32;
    let mut lan_clnt_idx1: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut lan_client: *mut ipa_lan_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lan_client);
    let mut teth_ptr: *mut ipa_tether_device_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_tether_device_info);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Client MAC %02x:%02x:%02x:%02x:%02x:%02x\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6189 as i32), (((*((((&raw mut ((*((((&raw mut (*(data)).client_info)) as *mut wan_ioctl_per_client_info)).wrapping_offset(((0 as i32)) as isize))).mac)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut ((*((((&raw mut (*(data)).client_info)) as *mut wan_ioctl_per_client_info)).wrapping_offset(((0 as i32)) as isize))).mac)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut ((*((((&raw mut (*(data)).client_info)) as *mut wan_ioctl_per_client_info)).wrapping_offset(((0 as i32)) as isize))).mac)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut ((*((((&raw mut (*(data)).client_info)) as *mut wan_ioctl_per_client_info)).wrapping_offset(((0 as i32)) as isize))).mac)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut ((*((((&raw mut (*(data)).client_info)) as *mut wan_ioctl_per_client_info)).wrapping_offset(((0 as i32)) as isize))).mac)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut ((*((((&raw mut (*(data)).client_info)) as *mut wan_ioctl_per_client_info)).wrapping_offset(((0 as i32)) as isize))).mac)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Client MAC %02x:%02x:%02x:%02x:%02x:%02x\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6189 as i32), (((*((((&raw mut ((*((((&raw mut (*(data)).client_info)) as *mut wan_ioctl_per_client_info)).wrapping_offset(((0 as i32)) as isize))).mac)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut ((*((((&raw mut (*(data)).client_info)) as *mut wan_ioctl_per_client_info)).wrapping_offset(((0 as i32)) as isize))).mac)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut ((*((((&raw mut (*(data)).client_info)) as *mut wan_ioctl_per_client_info)).wrapping_offset(((0 as i32)) as isize))).mac)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut ((*((((&raw mut (*(data)).client_info)) as *mut wan_ioctl_per_client_info)).wrapping_offset(((0 as i32)) as isize))).mac)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut ((*((((&raw mut (*(data)).client_info)) as *mut wan_ioctl_per_client_info)).wrapping_offset(((0 as i32)) as isize))).mac)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut ((*((((&raw mut (*(data)).client_info)) as *mut wan_ioctl_per_client_info)).wrapping_offset(((0 as i32)) as isize))).mac)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32));
            }
        }
    }
    if (((((*(data)).device_type) >= ((((4 as i32)) as u32)))) || ((((*(data)).device_type) < ((0 as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Invalid Device type: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6194 as i32), (*(data)).device_type) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Invalid Device type: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6194 as i32), (*(data)).device_type);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Invalid Device type: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6194 as i32), (*(data)).device_type);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((*(data)).num_clients) as i32)) != ((16 as i32)))) && ((((((*(data)).num_clients) as i32)) != ((1 as i32))))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Invalid number of clients: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6201 as i32), (((*(data)).num_clients) as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Invalid number of clients: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6201 as i32), (((*(data)).num_clients) as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Invalid number of clients: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6201 as i32), (((*(data)).num_clients) as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(rmnet_ipa3_ctx)).per_client_stats_guard)) as *mut mutex));
    if ((((*((((&raw mut (*(rmnet_ipa3_ctx)).tether_device)) as *mut ipa_tether_device_info)).wrapping_offset(((*(data)).device_type) as isize))).ul_src_pipe) == (((1 as i32)).wrapping_neg())) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d Device not initialized: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6210 as i32), (*(data)).device_type) };
}
 };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Device not initialized: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6210 as i32), (*(data)).device_type);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Device not initialized: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6210 as i32), (*(data)).device_type);
                }
            }
        }
        mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).per_client_stats_guard)) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    if ((((*((((&raw mut (*(rmnet_ipa3_ctx)).tether_device)) as *mut ipa_tether_device_info)).wrapping_offset(((*(data)).device_type) as isize))).num_clients) == ((0 as u32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d No clients connected: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6217 as i32), (*(data)).device_type) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d No clients connected: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6217 as i32), (*(data)).device_type);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d No clients connected: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6217 as i32), (*(data)).device_type);
                }
            }
        }
        mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).per_client_stats_guard)) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    teth_ptr = (((((((&raw mut (*(rmnet_ipa3_ctx)).tether_device)) as *mut ipa_tether_device_info)).wrapping_offset(((*(data)).device_type) as isize))) as *mut ipa_tether_device_info);
    if (((((*(data)).num_clients) as i32)) == ((1 as i32))) {
        lan_clnt_idx1 = rmnet_ipa3_get_lan_client_info((*(data)).device_type, (((&raw mut ((*((((&raw mut (*(data)).client_info)) as *mut wan_ioctl_per_client_info)).wrapping_offset(((0 as i32)) as isize))).mac)) as *mut u8));
        if ((lan_clnt_idx1) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013ipa-wan %s:%d Client info not available return.\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6229 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Client info not available return.\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6229 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Client info not available return.\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6229 as i32));
                    }
                }
            }
            mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).per_client_stats_guard)) as *mut mutex));
            return ((22 as i32)).wrapping_neg();
        }
        lan_client = (((((((&raw mut (*(teth_ptr)).lan_client)) as *mut ipa_lan_client)).wrapping_offset((lan_clnt_idx1) as isize))) as *mut ipa_lan_client);
        if ((((((*(data)).disconnect_clnt) as i32)) != 0) && (((((*(lan_client)).inited) as i32)) != 0)) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d Client not inited. Try again.\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6242 as i32)) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Client not inited. Try again.\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6242 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Client not inited. Try again.\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6242 as i32));
                    }
                }
            }
            mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).per_client_stats_guard)) as *mut mutex));
            return ((11 as i32)).wrapping_neg();
        }
    } else {
        if ((((((*(data)).disconnect_clnt) as i32)) != 0) && ((((rmnet_ipa3_check_any_client_inited((*(data)).device_type)) as i32)) != 0)) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d CLient not inited. Try again.\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6254 as i32)) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d CLient not inited. Try again.\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6254 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d CLient not inited. Try again.\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6254 as i32));
                    }
                }
            }
            mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).per_client_stats_guard)) as *mut mutex));
            return ((11 as i32)).wrapping_neg();
        }
        lan_clnt_idx1 = (((4294967295 as u32)) as i32);
    }
    req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((12u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((12u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_get_stats_per_client_req_msg_v01);
    if (!(!(req).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Can't allocate memory for stats message\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6264 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Can't allocate memory for stats message\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6264 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Can't allocate memory for stats message\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6264 as i32));
                }
            }
        }
        mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).per_client_stats_guard)) as *mut mutex));
        return ((12 as i32)).wrapping_neg();
    }
    resp = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((3600u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((3600u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_get_stats_per_client_resp_msg_v01);
    if (!(!(resp).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Can't allocate memory for stats message\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6271 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Can't allocate memory for stats message\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6271 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Can't allocate memory for stats message\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6271 as i32));
                }
            }
        }
        mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).per_client_stats_guard)) as *mut mutex));
        kfree(((req) as *const core::ffi::c_void));
        return ((12 as i32)).wrapping_neg();
    }
    memset(((req) as *mut core::ffi::c_void), (0 as i32), (12u64));
    memset(((resp) as *mut core::ffi::c_void), (0 as i32), (3600u64));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Reset stats: %s\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6280 as i32), (if ((((*(data)).reset_stats) as i32)) != 0 { ((b"Yes\0".as_ptr()) as *mut u8) } else { ((b"No\0".as_ptr()) as *mut u8) }));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Reset stats: %s\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6280 as i32), (if ((((*(data)).reset_stats) as i32)) != 0 { ((b"Yes\0".as_ptr()) as *mut u8) } else { ((b"No\0".as_ptr()) as *mut u8) }));
            }
        }
    }
    if ((*(data)).reset_stats) != 0 {
        (*(req)).reset_stats_valid = (((1 as i32)) as u8);
        (*(req)).reset_stats = (((1 as i32)) as u8);
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d fetch and reset the client stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6285 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d fetch and reset the client stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6285 as i32));
                }
            }
        }
    }
    (*(req)).client_id = ((lan_clnt_idx1) as u32);
    (*(req)).src_pipe_id = ((((*((((&raw mut (*(rmnet_ipa3_ctx)).tether_device)) as *mut ipa_tether_device_info)).wrapping_offset(((*(data)).device_type) as isize))).ul_src_pipe) as u32);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d fetch the client stats for %d, %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6293 as i32), (*(req)).client_id, (*(req)).src_pipe_id);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d fetch the client stats for %d, %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6293 as i32), (*(req)).client_id, (*(req)).src_pipe_id);
            }
        }
    }
    rc = ipa3_qmi_get_per_client_packet_stats(req, resp);
    if (rc) != 0 {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d can't get per client stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6297 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d can't get per client stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6297 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d can't get per client stats\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6297 as i32));
                }
            }
        }
        mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).per_client_stats_guard)) as *mut mutex));
        kfree(((req) as *const core::ffi::c_void));
        kfree(((resp) as *const core::ffi::c_void));
        return rc;
    }
    if ((((((*(resp)).per_client_stats_list_valid) as i32)) != 0) && (!(teth_ptr).is_null())) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(resp)).per_client_stats_list_len))) && (((i) < ((16 as i32)))))) { break '__kf_loop_1; }
                ((*((((&raw mut (*(data)).client_info)) as *mut wan_ioctl_per_client_info)).wrapping_offset((i) as isize))).ipv4_rx_bytes = ((((*((((&raw mut (*(resp)).per_client_stats_list)) as *mut ipa_per_client_stats_info_type_v01)).wrapping_offset((i) as isize))).num_dl_ipv4_bytes).wrapping_sub((((((((*(teth_ptr)).hdr_len) as u32)).wrapping_mul(((*((((&raw mut (*(resp)).per_client_stats_list)) as *mut ipa_per_client_stats_info_type_v01)).wrapping_offset((i) as isize))).num_dl_ipv4_pkts))) as u64)));
                ((*((((&raw mut (*(data)).client_info)) as *mut wan_ioctl_per_client_info)).wrapping_offset((i) as isize))).ipv4_tx_bytes = ((*((((&raw mut (*(resp)).per_client_stats_list)) as *mut ipa_per_client_stats_info_type_v01)).wrapping_offset((i) as isize))).num_ul_ipv4_bytes;
                ((*((((&raw mut (*(data)).client_info)) as *mut wan_ioctl_per_client_info)).wrapping_offset((i) as isize))).ipv6_rx_bytes = ((((*((((&raw mut (*(resp)).per_client_stats_list)) as *mut ipa_per_client_stats_info_type_v01)).wrapping_offset((i) as isize))).num_dl_ipv6_bytes).wrapping_sub((((((((*(teth_ptr)).hdr_len) as u32)).wrapping_mul(((*((((&raw mut (*(resp)).per_client_stats_list)) as *mut ipa_per_client_stats_info_type_v01)).wrapping_offset((i) as isize))).num_dl_ipv6_pkts))) as u64)));
                ((*((((&raw mut (*(data)).client_info)) as *mut wan_ioctl_per_client_info)).wrapping_offset((i) as isize))).ipv6_tx_bytes = ((*((((&raw mut (*(resp)).per_client_stats_list)) as *mut ipa_per_client_stats_info_type_v01)).wrapping_offset((i) as isize))).num_ul_ipv6_bytes;
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d tx_b_v4(%lu)v6(%lu)rx_b_v4(%lu) v6(%lu)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6328 as i32), ((*((((&raw mut (*(data)).client_info)) as *mut wan_ioctl_per_client_info)).wrapping_offset((i) as isize))).ipv4_tx_bytes, ((*((((&raw mut (*(data)).client_info)) as *mut wan_ioctl_per_client_info)).wrapping_offset((i) as isize))).ipv6_tx_bytes, ((*((((&raw mut (*(data)).client_info)) as *mut wan_ioctl_per_client_info)).wrapping_offset((i) as isize))).ipv4_rx_bytes, ((*((((&raw mut (*(data)).client_info)) as *mut wan_ioctl_per_client_info)).wrapping_offset((i) as isize))).ipv6_rx_bytes);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d tx_b_v4(%lu)v6(%lu)rx_b_v4(%lu) v6(%lu)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6328 as i32), ((*((((&raw mut (*(data)).client_info)) as *mut wan_ioctl_per_client_info)).wrapping_offset((i) as isize))).ipv4_tx_bytes, ((*((((&raw mut (*(data)).client_info)) as *mut wan_ioctl_per_client_info)).wrapping_offset((i) as isize))).ipv6_tx_bytes, ((*((((&raw mut (*(data)).client_info)) as *mut wan_ioctl_per_client_info)).wrapping_offset((i) as isize))).ipv4_rx_bytes, ((*((((&raw mut (*(data)).client_info)) as *mut wan_ioctl_per_client_info)).wrapping_offset((i) as isize))).ipv6_rx_bytes);
                        }
                    }
                }
                lan_clnt_idx = ((((*((((&raw mut (*(resp)).per_client_stats_list)) as *mut ipa_per_client_stats_info_type_v01)).wrapping_offset((i) as isize))).client_id) as i32);
                if ((((lan_clnt_idx) < ((0 as i32)))) || (((lan_clnt_idx) >= ((16 as i32))))) {
                    {
                        { {
}
_printk(((b"\x013ipa-wan %s:%d Lan client index not valid.\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6335 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Lan client index not valid.\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6335 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Lan client index not valid.\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6335 as i32));
                            }
                        }
                    }
                    mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).per_client_stats_guard)) as *mut mutex));
                    kfree(((req) as *const core::ffi::c_void));
                    kfree(((resp) as *const core::ffi::c_void));
                    ipa_assert();
                    return ((22 as i32)).wrapping_neg();
                }
                memcpy((((((&raw mut ((*((((&raw mut (*(data)).client_info)) as *mut wan_ioctl_per_client_info)).wrapping_offset((i) as isize))).mac)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*((((&raw mut (*(teth_ptr)).lan_client)) as *mut ipa_lan_client)).wrapping_offset((lan_clnt_idx) as isize))).mac)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Disconnect clnt: %s\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6350 as i32), (if ((((*(data)).disconnect_clnt) as i32)) != 0 { ((b"Yes\0".as_ptr()) as *mut u8) } else { ((b"No\0".as_ptr()) as *mut u8) }));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Disconnect clnt: %s\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats\0".as_ptr()) as *const u8), (6350 as i32), (if ((((*(data)).disconnect_clnt) as i32)) != 0 { ((b"Yes\0".as_ptr()) as *mut u8) } else { ((b"No\0".as_ptr()) as *mut u8) }));
            }
        }
    }
    if ((*(data)).disconnect_clnt) != 0 {
        rmnet_ipa3_delete_lan_client_info((*(data)).device_type, lan_clnt_idx1);
    }
    mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).per_client_stats_guard)) as *mut mutex));
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return (0 as i32);
}

// source line 6373
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_ipa3_get_wan_mtu(mut data: *mut ipa_mtu_info) -> i32 {
    let mut mux_channel: *mut ipa3_rmnet_mux_val = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rmnet_mux_val);
    let mut rmnet_index: i32 = 0 as i32;
    mux_channel = (((&raw mut (*(rmnet_ipa3_ctx)).mux_channel)) as *mut ipa3_rmnet_mux_val);
    (*((((&raw mut (*(data)).if_name)) as *mut u8)).wrapping_offset(((31 as i32)) as isize)) = (0 as u8);
    rmnet_index = find_vchannel_name_index((((((&raw mut (*(data)).if_name)) as *mut u8)) as *const u8));
    if ((rmnet_index) == ((15 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d %s is an invalid iface name\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_get_wan_mtu\0".as_ptr()) as *const u8), (6389 as i32), (((&raw mut (*(data)).if_name)) as *mut u8)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d %s is an invalid iface name\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_get_wan_mtu\0".as_ptr()) as *const u8), (6389 as i32), (((&raw mut (*(data)).if_name)) as *mut u8));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d %s is an invalid iface name\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_get_wan_mtu\0".as_ptr()) as *const u8), (6389 as i32), (((&raw mut (*(data)).if_name)) as *mut u8));
                }
            }
        }
        return ((19 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d getting v4 MTU = %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_get_wan_mtu\0".as_ptr()) as *const u8), (6393 as i32), ((((*(mux_channel).wrapping_offset((rmnet_index) as isize))).mtu_v4) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d getting v4 MTU = %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_get_wan_mtu\0".as_ptr()) as *const u8), (6393 as i32), ((((*(mux_channel).wrapping_offset((rmnet_index) as isize))).mtu_v4) as i32));
            }
        }
    }
    (*(data)).mtu_v4 = ((*(mux_channel).wrapping_offset((rmnet_index) as isize))).mtu_v4;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d getting v6 MTU = %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_get_wan_mtu\0".as_ptr()) as *const u8), (6397 as i32), ((((*(mux_channel).wrapping_offset((rmnet_index) as isize))).mtu_v6) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d getting v6 MTU = %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_get_wan_mtu\0".as_ptr()) as *const u8), (6397 as i32), ((((*(mux_channel).wrapping_offset((rmnet_index) as isize))).mtu_v6) as i32));
            }
        }
    }
    (*(data)).mtu_v6 = ((*(mux_channel).wrapping_offset((rmnet_index) as isize))).mtu_v6;
    return (0 as i32);
}

// source line 6406
unsafe extern "C" fn rmnet_ipa_set_mtu(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut if_name: [i8; 16] = core::mem::zeroed::<[i8; 16]>();
    let mut mtu_v4: u16 = (0 as u16);
    let mut mtu_v6: u16 = (0 as u16);
    let mut missing: u64 = 0 as u64;
    let mut sptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if ((count) >= ((4096u64))) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    missing = copy_from_user((((((&raw mut (dbg_buff))) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count);
    if (missing) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    (*((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((count) as isize)) = (0 as u8);
    sptr = (((&raw mut (dbg_buff))) as *mut u8);
    memset((((((&raw mut (if_name))) as *mut i8)) as *mut core::ffi::c_void), (0 as i32), (((16 as i32)) as u64));
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    sized_strscpy((((((&raw mut (if_name))) as *mut i8)) as *mut u8), ((token) as *const u8), (((16 as i32)) as u64));
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou16(((token) as *const u8), (0 as u32), (((&raw mut (mtu_v4))) as *mut u16))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou16(((token) as *const u8), (0 as u32), (((&raw mut (mtu_v6))) as *mut u16))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    rmnet_ipa_send_set_mtu_notification((((((&raw mut (if_name))) as *mut i8)) as *mut u8), mtu_v4, mtu_v6, (((2 as i32)) as u32));
    return ((count) as i64);
}

// source line 6469
unsafe extern "C" fn rmnet_ipa_debugfs_init() {
    let mut read_write_mode: u32 = (((436 as i32)) as u32);
    let mut i: i32 = (0 as i32);
    let mut file: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut dbgfs: *mut rmnet_ipa_debugfs = (((&raw mut (*(rmnet_ipa3_ctx)).dbgfs)) as *mut rmnet_ipa_debugfs);
    let mut debugfs_files_num: u64 = (1 as u64);
    (*(dbgfs)).dent = debugfs_create_dir(((b"rmnet_ipa\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
    if __kforge_is_err((((*(dbgfs)).dent) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013fail to create folder in debug_fs\n\0".as_ptr()) as *const u8)) };
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u64)) < (debugfs_files_num))) { break '__kf_loop_1; }
            let mut curr: *const rmnet_ipa_debugfs_file = (((((((&raw const (debugfs_files))) as *const rmnet_ipa_debugfs_file)).wrapping_offset((i) as isize))) as *const rmnet_ipa_debugfs_file);
            file = debugfs_create_file_full((*(curr)).name, (*(curr)).mode, (*(dbgfs)).dent, (*(curr)).data, (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (*(curr)).fops)) as *const file_operations));
            if (((!(!(file).is_null()))) || ((((__kforge_is_err(((file) as *const core::ffi::c_void))) as i32)) != 0)) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d fail to create file for debug_fs %s\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_debugfs_init\0".as_ptr()) as *const u8), (6492 as i32), (*(curr)).name) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to create file for debug_fs %s\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_debugfs_init\0".as_ptr()) as *const u8), (6492 as i32), (*(curr)).name);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to create file for debug_fs %s\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa_debugfs_init\0".as_ptr()) as *const u8), (6492 as i32), (*(curr)).name);
                            }
                        }
                    }
                }
                debugfs_remove((*(dbgfs)).dent);
                memset(((dbgfs) as *mut core::ffi::c_void), (0 as i32), (32u64));
                return;
            }
        }
    }
    debugfs_create_u32(((b"outstanding_high\0".as_ptr()) as *const u8), ((read_write_mode) as u16), (*(dbgfs)).dent, (((&raw mut (*(rmnet_ipa3_ctx)).outstanding_high)) as *mut u32));
    debugfs_create_u32(((b"outstanding_high_ctl\0".as_ptr()) as *const u8), ((read_write_mode) as u16), (*(dbgfs)).dent, (((&raw mut (*(rmnet_ipa3_ctx)).outstanding_high_ctl)) as *mut u32));
    debugfs_create_u32(((b"outstanding_low\0".as_ptr()) as *const u8), ((read_write_mode) as u16), (*(dbgfs)).dent, (((&raw mut (*(rmnet_ipa3_ctx)).outstanding_low)) as *mut u32));
    return;
}

// source line 6514
unsafe extern "C" fn rmnet_ipa_debugfs_remove() {
    if __kforge_is_err(((((*(rmnet_ipa3_ctx)).dbgfs).dent) as *const core::ffi::c_void)) {
        return;
    }
    debugfs_remove(((*(rmnet_ipa3_ctx)).dbgfs).dent);
    memset((((((&raw mut (*(rmnet_ipa3_ctx)).dbgfs)) as *mut rmnet_ipa_debugfs)) as *mut core::ffi::c_void), (0 as i32), (32u64));
}

// source line 6527
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_wwan_platform_driver_register() -> i32 {
    let mut rc: i32 = __platform_driver_register((((&raw mut (rmnet_ipa_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"ipam\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_wwan_platform_driver_register\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d rmnet_ipa driver register fail rc=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_platform_driver_register\0".as_ptr()) as *const u8), (6531 as i32), rc) };
}
 };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d rmnet_ipa driver register fail rc=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_platform_driver_register\0".as_ptr()) as *const u8), (6531 as i32), rc);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d rmnet_ipa driver register fail rc=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_platform_driver_register\0".as_ptr()) as *const u8), (6531 as i32), rc);
            }
        }
    }
    ipa_net_initialized = ((1 as i32)) != 0;
    return rc;
}

// source line 6540
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_ipa3_query_per_client_stats_v2(mut data: *mut wan_ioctl_query_per_client_stats) -> i32 {
    let mut lan_clnt_idx: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut result: i32 = (1 as i32);
    let mut stats_idx: i32 = (0 as i32);
    let mut lan_client: *mut ipa_lan_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lan_client);
    let mut lan_client_index: *mut ipa_lan_client_cntr_index = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lan_client_cntr_index);
    let mut teth_ptr: *mut ipa_tether_device_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_tether_device_info);
    let mut query_f: ipa_ioc_flt_rt_query = core::mem::zeroed::<ipa_ioc_flt_rt_query>();
    let mut query: *mut ipa_ioc_flt_rt_query = (((&raw mut (query_f))) as *mut ipa_ioc_flt_rt_query);
    let mut fnr_stats: *mut ipa_flt_rt_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_flt_rt_stats);
    let mut ret: i32 = (1 as i32);
    if (((((*(data)).device_type) >= ((((4 as i32)) as u32)))) || ((((*(data)).device_type) < ((0 as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Invalid Device type: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats_v2\0".as_ptr()) as *const u8), (6556 as i32), (*(data)).device_type) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Invalid Device type: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats_v2\0".as_ptr()) as *const u8), (6556 as i32), (*(data)).device_type);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Invalid Device type: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats_v2\0".as_ptr()) as *const u8), (6556 as i32), (*(data)).device_type);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((*(data)).num_clients) as i32)) != ((16 as i32)))) && ((((((*(data)).num_clients) as i32)) != ((1 as i32))))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Invalid number of clients: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats_v2\0".as_ptr()) as *const u8), (6563 as i32), (((*(data)).num_clients) as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Invalid number of clients: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats_v2\0".as_ptr()) as *const u8), (6563 as i32), (((*(data)).num_clients) as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Invalid number of clients: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats_v2\0".as_ptr()) as *const u8), (6563 as i32), (((*(data)).num_clients) as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(rmnet_ipa3_ctx)).per_client_stats_guard)) as *mut mutex));
    if ((((*((((&raw mut (*(rmnet_ipa3_ctx)).tether_device)) as *mut ipa_tether_device_info)).wrapping_offset(((*(data)).device_type) as isize))).ul_src_pipe) == (((1 as i32)).wrapping_neg())) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Device not initialized: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats_v2\0".as_ptr()) as *const u8), (6572 as i32), (*(data)).device_type) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Device not initialized: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats_v2\0".as_ptr()) as *const u8), (6572 as i32), (*(data)).device_type);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Device not initialized: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats_v2\0".as_ptr()) as *const u8), (6572 as i32), (*(data)).device_type);
                }
            }
        }
        mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).per_client_stats_guard)) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    if ((((*((((&raw mut (*(rmnet_ipa3_ctx)).tether_device)) as *mut ipa_tether_device_info)).wrapping_offset(((*(data)).device_type) as isize))).num_clients) == ((0 as u32))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d No clients connected: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats_v2\0".as_ptr()) as *const u8), (6579 as i32), (*(data)).device_type) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d No clients connected: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats_v2\0".as_ptr()) as *const u8), (6579 as i32), (*(data)).device_type);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d No clients connected: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats_v2\0".as_ptr()) as *const u8), (6579 as i32), (*(data)).device_type);
                }
            }
        }
        mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).per_client_stats_guard)) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(data)).num_clients) as i32)) == ((1 as i32))) {
        lan_clnt_idx = rmnet_ipa3_get_lan_client_info((*(data)).device_type, (((&raw mut ((*((((&raw mut (*(data)).client_info)) as *mut wan_ioctl_per_client_info)).wrapping_offset(((0 as i32)) as isize))).mac)) as *mut u8));
        if ((lan_clnt_idx) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013ipa-wan %s:%d Client info not available return.\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats_v2\0".as_ptr()) as *const u8), (6590 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Client info not available return.\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats_v2\0".as_ptr()) as *const u8), (6590 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Client info not available return.\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats_v2\0".as_ptr()) as *const u8), (6590 as i32));
                    }
                }
            }
            mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).per_client_stats_guard)) as *mut mutex));
            return ((22 as i32)).wrapping_neg();
        }
    } else {
        if ((((((*(data)).disconnect_clnt) as i32)) != 0) && ((((rmnet_ipa3_check_any_client_inited((*(data)).device_type)) as i32)) != 0)) {
            {
                { {
}
_printk(((b"\x013ipa-wan %s:%d CLient not inited. Try again.\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats_v2\0".as_ptr()) as *const u8), (6602 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d CLient not inited. Try again.\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats_v2\0".as_ptr()) as *const u8), (6602 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d CLient not inited. Try again.\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats_v2\0".as_ptr()) as *const u8), (6602 as i32));
                    }
                }
            }
            mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).per_client_stats_guard)) as *mut mutex));
            return ((11 as i32)).wrapping_neg();
        }
        lan_clnt_idx = (((4294967295 as u32)) as i32);
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Query stats for client index (0x%x)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats_v2\0".as_ptr()) as *const u8), (6610 as i32), lan_clnt_idx);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Query stats for client index (0x%x)\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats_v2\0".as_ptr()) as *const u8), (6610 as i32), lan_clnt_idx);
            }
        }
    }
    teth_ptr = (((((((&raw mut (*(rmnet_ipa3_ctx)).tether_device)) as *mut ipa_tether_device_info)).wrapping_offset(((*(data)).device_type) as isize))) as *mut ipa_tether_device_info);
    lan_client = (((&raw mut (*(teth_ptr)).lan_client)) as *mut ipa_lan_client);
    lan_client_index = (((&raw mut (*(teth_ptr)).lan_client_indices)) as *mut ipa_lan_client_cntr_index);
    if ((((lan_clnt_idx) as u32)) == ((4294967295 as u32))) {
        i = (0 as i32);
        j = (16 as i32);
    } else {
        i = lan_clnt_idx;
        j = ((i).wrapping_add((1 as i32)));
    }
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (j))) { break '__kf_loop_1; }
            if (((!((((*(lan_client).wrapping_offset((i) as isize))).inited) != 0))) && ((!(((*(data)).disconnect_clnt) != 0)))) {
                continue '__kf_loop_1;
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Client MAC %02x:%02x:%02x:%02x:%02x:%02x\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats_v2\0".as_ptr()) as *const u8), (6634 as i32), (((*((((&raw mut ((*(lan_client).wrapping_offset((i) as isize))).mac)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut ((*(lan_client).wrapping_offset((i) as isize))).mac)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut ((*(lan_client).wrapping_offset((i) as isize))).mac)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut ((*(lan_client).wrapping_offset((i) as isize))).mac)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut ((*(lan_client).wrapping_offset((i) as isize))).mac)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut ((*(lan_client).wrapping_offset((i) as isize))).mac)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Client MAC %02x:%02x:%02x:%02x:%02x:%02x\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats_v2\0".as_ptr()) as *const u8), (6634 as i32), (((*((((&raw mut ((*(lan_client).wrapping_offset((i) as isize))).mac)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut ((*(lan_client).wrapping_offset((i) as isize))).mac)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut ((*(lan_client).wrapping_offset((i) as isize))).mac)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut ((*(lan_client).wrapping_offset((i) as isize))).mac)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut ((*(lan_client).wrapping_offset((i) as isize))).mac)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut ((*(lan_client).wrapping_offset((i) as isize))).mac)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32));
                    }
                }
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Lan client %d inited\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats_v2\0".as_ptr()) as *const u8), (6635 as i32), i);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Lan client %d inited\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats_v2\0".as_ptr()) as *const u8), (6635 as i32), i);
                    }
                }
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Query stats ul/dl indices = %u/%u\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats_v2\0".as_ptr()) as *const u8), (6638 as i32), ((((*(lan_client_index).wrapping_offset((i) as isize))).ul_cnt_idx) as i32), ((((*(lan_client_index).wrapping_offset((i) as isize))).dl_cnt_idx) as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Query stats ul/dl indices = %u/%u\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats_v2\0".as_ptr()) as *const u8), (6638 as i32), ((((*(lan_client_index).wrapping_offset((i) as isize))).ul_cnt_idx) as i32), ((((*(lan_client_index).wrapping_offset((i) as isize))).dl_cnt_idx) as i32));
                    }
                }
            }
            memset(((query) as *mut core::ffi::c_void), (0 as i32), (24u64));
            result = rmnet_ipa_get_hw_fnr_stats_v2(((((lan_client_index).wrapping_offset((i) as isize))) as *mut ipa_lan_client_cntr_index), data, query);
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d Failed: Client type %d, idx %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats_v2\0".as_ptr()) as *const u8), (6644 as i32), (*(data)).device_type, i) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Failed: Client type %d, idx %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats_v2\0".as_ptr()) as *const u8), (6644 as i32), (*(data)).device_type, i);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Failed: Client type %d, idx %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats_v2\0".as_ptr()) as *const u8), (6644 as i32), (*(data)).device_type, i);
                        }
                    }
                }
                kfree((((((*(query)).stats) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
                continue '__kf_loop_1;
            }
            fnr_stats = (((((((*(query)).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((0 as i32)) as isize))) as *mut ipa_flt_rt_stats);
            if (((((*(data)).num_clients) as i32)) == ((1 as i32))) {
                stats_idx = (0 as i32);
            } else {
                stats_idx = i;
            }
            ((*((((&raw mut (*(data)).client_info)) as *mut wan_ioctl_per_client_info)).wrapping_offset((stats_idx) as isize))).ipv4_tx_bytes = (*(fnr_stats)).num_bytes;
            fnr_stats = (((((((*(query)).stats) as *mut ipa_flt_rt_stats)).wrapping_offset(((1 as i32)) as isize))) as *mut ipa_flt_rt_stats);
            ((*((((&raw mut (*(data)).client_info)) as *mut wan_ioctl_per_client_info)).wrapping_offset((stats_idx) as isize))).ipv4_rx_bytes = (*(fnr_stats)).num_bytes;
            memcpy((((((&raw mut ((*((((&raw mut (*(data)).client_info)) as *mut wan_ioctl_per_client_info)).wrapping_offset((stats_idx) as isize))).mac)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(lan_client).wrapping_offset((i) as isize))).mac)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64));
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Client ipv4_tx_bytes = %llu, ipv4_rx_bytes = %llu\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats_v2\0".as_ptr()) as *const u8), (6666 as i32), ((*((((&raw mut (*(data)).client_info)) as *mut wan_ioctl_per_client_info)).wrapping_offset((stats_idx) as isize))).ipv4_tx_bytes, ((*((((&raw mut (*(data)).client_info)) as *mut wan_ioctl_per_client_info)).wrapping_offset((stats_idx) as isize))).ipv4_rx_bytes);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Client ipv4_tx_bytes = %llu, ipv4_rx_bytes = %llu\n\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats_v2\0".as_ptr()) as *const u8), (6666 as i32), ((*((((&raw mut (*(data)).client_info)) as *mut wan_ioctl_per_client_info)).wrapping_offset((stats_idx) as isize))).ipv4_tx_bytes, ((*((((&raw mut (*(data)).client_info)) as *mut wan_ioctl_per_client_info)).wrapping_offset((stats_idx) as isize))).ipv4_rx_bytes);
                    }
                }
            }
            kfree((((((*(query)).stats) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
            ret = result;
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Disconnect clnt: %s\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats_v2\0".as_ptr()) as *const u8), (6674 as i32), (if ((((*(data)).disconnect_clnt) as i32)) != 0 { ((b"Yes\0".as_ptr()) as *mut u8) } else { ((b"No\0".as_ptr()) as *mut u8) }));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Disconnect clnt: %s\0".as_ptr()) as *const u8), ((b"rmnet_ipa3_query_per_client_stats_v2\0".as_ptr()) as *const u8), (6674 as i32), (if ((((*(data)).disconnect_clnt) as i32)) != 0 { ((b"Yes\0".as_ptr()) as *mut u8) } else { ((b"No\0".as_ptr()) as *mut u8) }));
            }
        }
    }
    if ((*(data)).disconnect_clnt) != 0 {
        rmnet_ipa3_delete_lan_client_info((*(data)).device_type, lan_clnt_idx);
    }
    mutex_unlock((((&raw mut (*(rmnet_ipa3_ctx)).per_client_stats_guard)) as *mut mutex));
    return ret;
}

// source line 6685
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_wwan_init() -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut teth_ptr: *mut ipa_tether_device_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_tether_device_info);
    let mut ssr_hdl: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__2: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__3: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_fail_dbgfs_rm: {
        '__lbl_fail_unreg_lcl_mdm_ssr: {
            teth_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_tether_device_info);
            rc = (0 as i32);
            if (!(!(ipa3_ctx).is_null())) {
                {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_wwan_init\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d ipa3_ctx was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_init\0".as_ptr()) as *const u8), (6693 as i32)) };
}
 };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ipa3_ctx was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_init\0".as_ptr()) as *const u8), (6693 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ipa3_ctx was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_init\0".as_ptr()) as *const u8), (6693 as i32));
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            rmnet_ipa3_ctx = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1968u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1968u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut rmnet_ipa3_context);
            if (!(!(rmnet_ipa3_ctx).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            atomic_set((((&raw mut (*(rmnet_ipa3_ctx)).is_initialized)) as *mut atomic_t), (0 as i32));
            atomic_set((((&raw mut (*(rmnet_ipa3_ctx)).is_ssr)) as *mut atomic_t), (0 as i32));
            atomic_set((((&raw mut ((*(rmnet_ipa3_ctx)).clock_vote).cnt)) as *mut atomic_t), (0 as i32));
            {
                __mutex_init((((&raw mut (*(rmnet_ipa3_ctx)).pipe_handle_guard)) as *mut mutex), ((b"&rmnet_ipa3_ctx->pipe_handle_guard\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            {
                __mutex_init((((&raw mut (*(rmnet_ipa3_ctx)).add_mux_channel_lock)) as *mut mutex), ((b"&rmnet_ipa3_ctx->add_mux_channel_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
            }
            {
                __mutex_init((((&raw mut (*(rmnet_ipa3_ctx)).per_client_stats_guard)) as *mut mutex), ((b"&rmnet_ipa3_ctx->per_client_stats_guard\0".as_ptr()) as *const u8), (((&raw mut (__key__2))) as *mut lock_class_key));
            }
            {
                __mutex_init((((&raw mut ((*(rmnet_ipa3_ctx)).clock_vote).mutex)) as *mut mutex), ((b"&rmnet_ipa3_ctx->clock_vote.mutex\0".as_ptr()) as *const u8), (((&raw mut (__key__3))) as *mut lock_class_key));
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                    teth_ptr = (((((((&raw mut (*(rmnet_ipa3_ctx)).tether_device)) as *mut ipa_tether_device_info)).wrapping_offset((i) as isize))) as *mut ipa_tether_device_info);
                    (*(teth_ptr)).ul_src_pipe = ((1 as i32)).wrapping_neg();
                    {
                        j = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((j) < ((16 as i32)))) { break '__kf_loop_2; }
                            ((*((((&raw mut (*(teth_ptr)).lan_client)) as *mut ipa_lan_client)).wrapping_offset((j) as isize))).client_idx = ((((1 as i32)).wrapping_neg()) as i8);
                        }
                    }
                }
            }
            (*(rmnet_ipa3_ctx)).ipa3_to_apps_hdl = ((((1 as i32)).wrapping_neg()) as u32);
            (*(rmnet_ipa3_ctx)).apps_to_ipa3_hdl = ((((1 as i32)).wrapping_neg()) as u32);
            ipa3_qmi_init();
            (*(rmnet_ipa3_ctx)).outstanding_high = (((256 as i32)) as u32);
            (*(rmnet_ipa3_ctx)).outstanding_high_ctl = (((288 as i32)) as u32);
            (*(rmnet_ipa3_ctx)).outstanding_low = (((128 as i32)) as u32);
            rmnet_ipa_debugfs_init();
            ssr_hdl = qcom_register_ssr_notifier(((b"mpss\0".as_ptr()) as *const u8), (((&raw mut (ipa3_lcl_mdm_ssr_notifier))) as *mut notifier_block));
            if (!(__kforge_is_err(((ssr_hdl) as *const core::ffi::c_void)))) {
                (*(rmnet_ipa3_ctx)).lcl_mdm_subsys_notify_handle = ssr_hdl;
            } else {
                if (!((*(rmnet_ipa3_ctx)).ipa_config_is_apq)) {
                    rc = ((__kforge_ptr_err(((ssr_hdl) as *const core::ffi::c_void))) as i32);
                    {
                        { static mut _rs__4: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__4))) as *mut ratelimit_state), ((b"ipa3_wwan_init\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d local modem ssr register fail rc=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_init\0".as_ptr()) as *const u8), (6740 as i32), rc) };
}
 };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d local modem ssr register fail rc=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_init\0".as_ptr()) as *const u8), (6740 as i32), rc);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d local modem ssr register fail rc=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_init\0".as_ptr()) as *const u8), (6740 as i32), rc);
                            }
                        }
                    }
                    break '__lbl_fail_dbgfs_rm;
                }
            }
            if (*(rmnet_ipa3_ctx)).ipa_config_is_apq {
                ssr_hdl = qcom_register_ssr_notifier(((b"esoc0\0".as_ptr()) as *const u8), (((&raw mut (ipa3_rmt_mdm_ssr_notifier))) as *mut notifier_block));
                if __kforge_is_err(((ssr_hdl) as *const core::ffi::c_void)) {
                    rc = ((__kforge_ptr_err(((ssr_hdl) as *const core::ffi::c_void))) as i32);
                    {
                        { static mut _rs__5: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__5))) as *mut ratelimit_state), ((b"ipa3_wwan_init\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d remote modem ssr register fail rc=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_init\0".as_ptr()) as *const u8), (6756 as i32), rc) };
}
 };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d remote modem ssr register fail rc=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_init\0".as_ptr()) as *const u8), (6756 as i32), rc);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d remote modem ssr register fail rc=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_init\0".as_ptr()) as *const u8), (6756 as i32), rc);
                            }
                        }
                    }
                    break '__lbl_fail_unreg_lcl_mdm_ssr;
                }
                (*(rmnet_ipa3_ctx)).rmt_mdm_subsys_notify_handle = ssr_hdl;
            }
            return (0 as i32);
        } // label: fail_unreg_lcl_mdm_ssr
        if !((*(rmnet_ipa3_ctx)).lcl_mdm_subsys_notify_handle).is_null() {
            qcom_unregister_ssr_notifier((*(rmnet_ipa3_ctx)).lcl_mdm_subsys_notify_handle, (((&raw mut (ipa3_lcl_mdm_ssr_notifier))) as *mut notifier_block));
            (*(rmnet_ipa3_ctx)).lcl_mdm_subsys_notify_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        }
    } // label: fail_dbgfs_rm
    rmnet_ipa_debugfs_remove();
    return rc;
    0 as i32
}

// source line 6784
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_wwan_cleanup() {
    let mut ret: i32 = 0 as i32;
    platform_driver_unregister((((&raw mut (rmnet_ipa_driver))) as *mut platform_driver));
    if !((*(rmnet_ipa3_ctx)).lcl_mdm_subsys_notify_handle).is_null() {
        ret = qcom_unregister_ssr_notifier((*(rmnet_ipa3_ctx)).lcl_mdm_subsys_notify_handle, (((&raw mut (ipa3_lcl_mdm_ssr_notifier))) as *mut notifier_block));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Failed to unregister subsys %s notifier ret=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_cleanup\0".as_ptr()) as *const u8), (6802 as i32), ((b"mpss\0".as_ptr()) as *mut u8), ret) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Failed to unregister subsys %s notifier ret=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_cleanup\0".as_ptr()) as *const u8), (6802 as i32), ((b"mpss\0".as_ptr()) as *mut u8), ret);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Failed to unregister subsys %s notifier ret=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_cleanup\0".as_ptr()) as *const u8), (6802 as i32), ((b"mpss\0".as_ptr()) as *mut u8), ret);
                }
            }
        }
    }
    if !((*(rmnet_ipa3_ctx)).rmt_mdm_subsys_notify_handle).is_null() {
        ret = qcom_unregister_ssr_notifier((*(rmnet_ipa3_ctx)).rmt_mdm_subsys_notify_handle, (((&raw mut (ipa3_rmt_mdm_ssr_notifier))) as *mut notifier_block));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Failed to unregister subsys %s notifier ret=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_cleanup\0".as_ptr()) as *const u8), (6817 as i32), ((b"esoc0\0".as_ptr()) as *mut u8), ret) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Failed to unregister subsys %s notifier ret=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_cleanup\0".as_ptr()) as *const u8), (6817 as i32), ((b"esoc0\0".as_ptr()) as *mut u8), ret);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Failed to unregister subsys %s notifier ret=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_wwan_cleanup\0".as_ptr()) as *const u8), (6817 as i32), ((b"esoc0\0".as_ptr()) as *mut u8), ret);
                }
            }
        }
    }
    rmnet_ipa_debugfs_remove();
    ipa3_qmi_cleanup();
    mutex_destroy((((&raw mut (*(rmnet_ipa3_ctx)).per_client_stats_guard)) as *mut mutex));
    mutex_destroy((((&raw mut (*(rmnet_ipa3_ctx)).add_mux_channel_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(rmnet_ipa3_ctx)).pipe_handle_guard)) as *mut mutex));
    kfree(((rmnet_ipa3_ctx) as *const core::ffi::c_void));
    rmnet_ipa3_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_ipa3_context);
}

// source line 6829
unsafe extern "C" fn ipa3_wwan_msg_free_cb(mut buff: *mut core::ffi::c_void, mut len: u32, mut r#type: u32) {
    kfree(((buff) as *const core::ffi::c_void));
}

// source line 6834
unsafe extern "C" fn ipa3_rmnet_poll(mut napi: *mut napi_struct, mut budget: i32) -> i32 {
    let mut rcvd_pkts: i32 = (0 as i32);
    rcvd_pkts = ipa3_rx_poll((*(rmnet_ipa3_ctx)).ipa3_to_apps_hdl, (64 as i32));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d rcvd packets: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_poll\0".as_ptr()) as *const u8), (6840 as i32), rcvd_pkts);
            }
        }
    }
    return rcvd_pkts;
}

