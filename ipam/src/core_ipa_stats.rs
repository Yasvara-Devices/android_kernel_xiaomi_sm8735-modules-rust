// ===========================================================================
// LAYER 1: Module Core Logic — ipa_stats
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_stats.c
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
    pub static dev_num: u32 = (((1 as i32)) as u32);
    pub static mut ipa_lnx_stats_ioctl_cdev: cdev = unsafe { core::mem::zeroed() };
    pub static mut class: *mut class = (core::ptr::null_mut::<core::ffi::c_void>() as *mut class);
    pub static mut device: u32 = 0 as u32;
    #[unsafe(no_mangle)]
    pub static mut ipa_lnx_agent_ctx: ipa_lnx_stats_tlpd_ctx = unsafe { core::mem::zeroed() };
    pub static mut ipa_lnx_ctx_mutex: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    #[unsafe(no_mangle)]
    pub static mut poll_pack_and_cred_info: [ipa_gsi_ring_prev_poll_info; 134] = [unsafe { core::mem::zeroed() }; 134];
    #[unsafe(no_mangle)]
    pub static ipa_stats_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(ipa_stats_ioctl_open);
__init.read = (Option::<unsafe extern "C" fn(*mut file, *mut u8, u64, *mut i64) -> i64>::None);
__init.unlocked_ioctl = Some(ipa_lnx_stats_ioctl);
__init } };
}
use __globals::dev_num;
use __globals::ipa_lnx_stats_ioctl_cdev;
use __globals::class;
use __globals::device;
pub use __globals::ipa_lnx_agent_ctx;
use __globals::ipa_lnx_ctx_mutex;
pub use __globals::poll_pack_and_cred_info;
pub use __globals::ipa_stats_fops;

// source line 92
unsafe extern "C" fn ipa_get_wlan_intf_mode() -> u32 {
    let mut mode_cnt: wlan_intf_mode_cnt = core::mem::zeroed::<wlan_intf_mode_cnt>();
    (mode_cnt).ap_cnt = (((((*((((&raw mut ((*(ipa3_ctx)).stats).msg_w)) as *mut u32)).wrapping_offset(((6 as i32)) as isize))).wrapping_sub((*((((&raw mut ((*(ipa3_ctx)).stats).msg_w)) as *mut u32)).wrapping_offset(((7 as i32)) as isize))))) as u8);
    (mode_cnt).sta_cnt = (((((*((((&raw mut ((*(ipa3_ctx)).stats).msg_w)) as *mut u32)).wrapping_offset(((8 as i32)) as isize))).wrapping_sub((*((((&raw mut ((*(ipa3_ctx)).stats).msg_w)) as *mut u32)).wrapping_offset(((9 as i32)) as isize))))) as u8);
    if (((((((mode_cnt).ap_cnt) as i32)) < ((0 as i32)))) || ((((((mode_cnt).sta_cnt) as i32)) < ((0 as i32))))) {
        return (((7 as i32)) as u32);
    }
    match (((((mode_cnt).ap_cnt) as i32)) as i128) {
        1 => '__kf_sw_1: {
            if (((((mode_cnt).sta_cnt) as i32)) == ((1 as i32))) {
                return (((2 as i32)) as u32);
            }
            return (0 as u32);
        },
        2 => '__kf_sw_1: {
            if (((((mode_cnt).sta_cnt) as i32)) == ((1 as i32))) {
                return (((3 as i32)) as u32);
            }
            return (((1 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            if (((((mode_cnt).sta_cnt) as i32)) == ((1 as i32))) {
                return (((5 as i32)) as u32);
            }
            return (((4 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            if (((((mode_cnt).ap_cnt) as i32)) > ((4 as i32))) {
                return (((6 as i32)) as u32);
            }
            return (((7 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 124
unsafe extern "C" fn ipa_stats_ioctl_open(mut inode: *mut inode, mut filp: *mut file) -> i32 {
    return (0 as i32);
}

// source line 129
unsafe extern "C" fn ipa_get_generic_stats(mut arg: u64) -> i32 {
    let mut res: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut generic_stats: *mut ipa_lnx_generic_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_generic_stats);
    let mut out: *mut ipa_drop_stats_all = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_drop_stats_all);
    let mut alloc_size: i32 = 0 as i32;
    let mut reg_idx: i32 = 0 as i32;
    let mut holb_client: *mut ipa_uc_holb_client_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_uc_holb_client_info);
    let mut holb_disc_stats_ptr: *mut holb_discard_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut holb_discard_stats);
    let mut holb_mon_stats_ptr: *mut holb_monitor_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut holb_monitor_stats);
    if (!(((((ipa_lnx_agent_ctx).log_type_mask) & ((((1 as i32)) as u32)))) != 0)) {
        {
            { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d Log type GENERIC mask not set\n\0".as_ptr()) as *const u8), ((b"ipa_get_generic_stats\0".as_ptr()) as *const u8), (142 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d Log type GENERIC mask not set\n\0".as_ptr()) as *const u8), ((b"ipa_get_generic_stats\0".as_ptr()) as *const u8), (142 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d Log type GENERIC mask not set\n\0".as_ptr()) as *const u8), ((b"ipa_get_generic_stats\0".as_ptr()) as *const u8), (142 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    alloc_size = (((((((136u64)).wrapping_add((((16u64)).wrapping_mul(((((ipa_lnx_agent_ctx).alloc_info).num_holb_drop_stats_clients) as u64)))))).wrapping_add((((16u64)).wrapping_mul(((((ipa_lnx_agent_ctx).alloc_info).num_holb_mon_stats_clients) as u64)))))) as i32);
    generic_stats = ((memdup_user(((arg) as *const core::ffi::c_void), ((alloc_size) as u64))) as *mut ipa_lnx_generic_stats);
    if __kforge_is_err(((generic_stats) as *const core::ffi::c_void)) {
        {
            { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d copy from user failed\0".as_ptr()) as *const u8), ((b"ipa_get_generic_stats\0".as_ptr()) as *const u8), (155 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d copy from user failed\0".as_ptr()) as *const u8), ((b"ipa_get_generic_stats\0".as_ptr()) as *const u8), (155 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d copy from user failed\0".as_ptr()) as *const u8), ((b"ipa_get_generic_stats\0".as_ptr()) as *const u8), (155 as i32));
                }
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    (*(generic_stats)).tx_dma_pkts = ((*(ipa3_ctx)).stats).tx_sw_pkts;
    (*(generic_stats)).tx_hw_pkts = ((*(ipa3_ctx)).stats).tx_hw_pkts;
    (*(generic_stats)).tx_non_linear = ((*(ipa3_ctx)).stats).tx_non_linear;
    (*(generic_stats)).tx_pkts_compl = ((*(ipa3_ctx)).stats).tx_pkts_compl;
    (*(generic_stats)).stats_compl = ((*(ipa3_ctx)).stats).stat_compl;
    (*(generic_stats)).active_eps = ((atomic_read((((((&raw mut ((*(ipa3_ctx)).ipa3_active_clients).cnt)) as *mut atomic_t)) as *const atomic_t))) as u32);
    (*(generic_stats)).wan_rx_empty = ((*(ipa3_ctx)).stats).wan_rx_empty;
    (*(generic_stats)).wan_repl_rx_empty = ((*(ipa3_ctx)).stats).wan_repl_rx_empty;
    (*(generic_stats)).lan_rx_empty = ((*(ipa3_ctx)).stats).lan_rx_empty;
    (*(generic_stats)).lan_repl_rx_empty = ((*(ipa3_ctx)).stats).lan_repl_rx_empty;
    ((*(generic_stats)).pg_rec_stats).coal_total_repl_buff = ((*((((&raw mut ((*(ipa3_ctx)).stats).page_recycle_stats)) as *mut ipa3_page_recycle_stats)).wrapping_offset(((0 as i32)) as isize))).total_replenished;
    ((*(generic_stats)).pg_rec_stats).coal_temp_repl_buff = ((*((((&raw mut ((*(ipa3_ctx)).stats).page_recycle_stats)) as *mut ipa3_page_recycle_stats)).wrapping_offset(((0 as i32)) as isize))).tmp_alloc;
    ((*(generic_stats)).pg_rec_stats).def_total_repl_buff = ((*((((&raw mut ((*(ipa3_ctx)).stats).page_recycle_stats)) as *mut ipa3_page_recycle_stats)).wrapping_offset(((1 as i32)) as isize))).total_replenished;
    ((*(generic_stats)).pg_rec_stats).def_temp_repl_buff = ((*((((&raw mut ((*(ipa3_ctx)).stats).page_recycle_stats)) as *mut ipa3_page_recycle_stats)).wrapping_offset(((1 as i32)) as isize))).tmp_alloc;
    ((*(generic_stats)).excep_stats).excptn_type_none = (*((((&raw mut ((*(ipa3_ctx)).stats).rx_excp_pkts)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    ((*(generic_stats)).excep_stats).excptn_type_deaggr = (*((((&raw mut ((*(ipa3_ctx)).stats).rx_excp_pkts)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    ((*(generic_stats)).excep_stats).excptn_type_iptype = (*((((&raw mut ((*(ipa3_ctx)).stats).rx_excp_pkts)) as *mut u32)).wrapping_offset(((2 as i32)) as isize));
    ((*(generic_stats)).excep_stats).excptn_type_pkt_len = (*((((&raw mut ((*(ipa3_ctx)).stats).rx_excp_pkts)) as *mut u32)).wrapping_offset(((3 as i32)) as isize));
    ((*(generic_stats)).excep_stats).excptn_type_pkt_thrshld = (*((((&raw mut ((*(ipa3_ctx)).stats).rx_excp_pkts)) as *mut u32)).wrapping_offset(((4 as i32)) as isize));
    ((*(generic_stats)).excep_stats).excptn_type_frag_rule_miss = (*((((&raw mut ((*(ipa3_ctx)).stats).rx_excp_pkts)) as *mut u32)).wrapping_offset(((6 as i32)) as isize));
    ((*(generic_stats)).excep_stats).excptn_type_sw_flt = (*((((&raw mut ((*(ipa3_ctx)).stats).rx_excp_pkts)) as *mut u32)).wrapping_offset(((7 as i32)) as isize));
    ((*(generic_stats)).excep_stats).excptn_type_nat = (*((((&raw mut ((*(ipa3_ctx)).stats).rx_excp_pkts)) as *mut u32)).wrapping_offset(((8 as i32)) as isize));
    ((*(generic_stats)).excep_stats).excptn_type_ipv6_ct = (*((((&raw mut ((*(ipa3_ctx)).stats).rx_excp_pkts)) as *mut u32)).wrapping_offset(((9 as i32)) as isize));
    ((*(generic_stats)).excep_stats).excptn_type_csum = (*((((&raw mut ((*(ipa3_ctx)).stats).rx_excp_pkts)) as *mut u32)).wrapping_offset(((14 as i32)) as isize));
    if !(ipa3_odl_ctx).is_null() {
        ((*(generic_stats)).odl_stats).rx_pkt = ((*(ipa3_odl_ctx)).stats).odl_rx_pkt;
        ((*(generic_stats)).odl_stats).processed_pkt = ((*(ipa3_odl_ctx)).stats).odl_tx_diag_pkt;
        ((*(generic_stats)).odl_stats).dropped_pkt = ((*(ipa3_odl_ctx)).stats).odl_drop_pkt;
        ((*(generic_stats)).odl_stats).num_queue_pkt = ((atomic_read((((((&raw mut ((*(ipa3_odl_ctx)).stats).numer_in_queue)) as *mut atomic_t)) as *const atomic_t))) as u32);
    }
    if (!(((!((*(ipa3_ctx)).hw_stats).is_null()) && (((((*((*(ipa3_ctx)).hw_stats)).enabled) as i32)) != 0)))) {
        ((*(generic_stats)).holb_stats).num_holb_disc_pipes = (0 as u32);
        ((*(generic_stats)).holb_stats).num_holb_mon_clients = (0 as u32);
    }
    ((*(generic_stats)).holb_stats).num_holb_disc_pipes = ((ipa_lnx_agent_ctx).alloc_info).num_holb_drop_stats_clients;
    ((*(generic_stats)).holb_stats).num_holb_mon_clients = ((ipa_lnx_agent_ctx).alloc_info).num_holb_mon_stats_clients;
    out = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1072u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1072u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_drop_stats_all);
    if (!(!(out).is_null())) {
        kfree(((generic_stats) as *const core::ffi::c_void));
        return ((12 as i32)).wrapping_neg();
    }
    res = ipa_get_drop_stats(out);
    if (res) != 0 {
        kfree(((out) as *const core::ffi::c_void));
        kfree(((generic_stats) as *const core::ffi::c_void));
        return res;
    }
    if ((((ipa_lnx_agent_ctx).alloc_info).num_holb_drop_stats_clients) != ((0 as u32))) {
        holb_disc_stats_ptr = (((((((&raw mut ((*(generic_stats)).holb_stats).holb_disc_stats)) as *mut holb_discard_stats)).wrapping_offset(((0 as i32)) as isize))) as *mut holb_discard_stats);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((134 as i32)))) { break '__kf_loop_1; }
                let mut ep_idx: i32 = ipa_get_ep_mapping(((i) as u32));
                if ((((((ep_idx) == (((1 as i32)).wrapping_neg()))) || ((!(((((i) < ((134 as i32)))) && (((((i) & ((1 as i32)))) == ((1 as i32)))))))))) || (((((((((((((i) == ((62 as i32)))) || (((i) == ((64 as i32)))))) || (((i) == ((66 as i32)))))) || (((i) == ((68 as i32)))))) || (((i) == ((70 as i32)))))) || (((((((((((i) == ((63 as i32)))) || (((i) == ((65 as i32)))))) || (((i) == ((67 as i32)))))) || (((i) == ((69 as i32)))))) || (((i) == ((71 as i32))))))))) {
                    continue '__kf_loop_1;
                }
                reg_idx = ((ipahal_get_ep_reg_idx(((ep_idx) as u32))) as i32);
                if (!(((!((*(ipa3_ctx)).hw_stats).is_null()) && (((((*((((&raw mut (((*((*(ipa3_ctx)).hw_stats)).drop).init).enabled_bitmask)) as *mut u32)).wrapping_offset((reg_idx) as isize))) & (ipahal_get_ep_bit(((ep_idx) as u32))))) != 0)))) {
                    continue '__kf_loop_1;
                }
                (*(holb_disc_stats_ptr)).client_type = ((i) as u32);
                (*(holb_disc_stats_ptr)).num_drp_cnt = ((*((((&raw mut (*(out)).client)) as *mut ipa_drop_stats)).wrapping_offset((i) as isize))).drop_packet_cnt;
                (*(holb_disc_stats_ptr)).num_drp_bytes = ((*((((&raw mut (*(out)).client)) as *mut ipa_drop_stats)).wrapping_offset((i) as isize))).drop_byte_cnt;
                holb_disc_stats_ptr = ((((((holb_disc_stats_ptr) as u64)).wrapping_add((16u64)))) as *mut holb_discard_stats);
            }
        }
    }
    if ((((ipa_lnx_agent_ctx).alloc_info).num_holb_mon_stats_clients) != ((0 as u32))) {
        holb_mon_stats_ptr = (((((((((((((&raw mut ((*(generic_stats)).holb_stats).holb_disc_stats)) as *mut holb_discard_stats)).wrapping_offset(((0 as i32)) as isize))) as *mut holb_discard_stats)) as u64)).wrapping_add(((((((ipa_lnx_agent_ctx).alloc_info).num_holb_drop_stats_clients) as u64)).wrapping_mul((16u64)))))) as *mut holb_monitor_stats);
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (((*(generic_stats)).holb_stats).num_holb_mon_clients))) { break '__kf_loop_2; }
                holb_client = (((((((&raw mut (((*(ipa3_ctx)).uc_ctx).holb_monitor).client)) as *mut ipa_uc_holb_client_info)).wrapping_offset((i) as isize))) as *mut ipa_uc_holb_client_info);
                {
                    j = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((36 as i32)))) { break '__kf_loop_3; }
                        if ((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((j) as isize))).gsi_chan_hdl) == ((((*(holb_client)).gsi_chan_hdl) as u64))) {
                            (*(holb_mon_stats_ptr)).client_type = ((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((j) as isize))).client;
                            break '__kf_loop_3;
                        }
                    }
                }
                (*(holb_mon_stats_ptr)).curr_index = (*(holb_client)).current_idx;
                (*(holb_mon_stats_ptr)).num_en_cnt = (*(holb_client)).enable_cnt;
                (*(holb_mon_stats_ptr)).num_dis_cnt = (*(holb_client)).disable_cnt;
                holb_mon_stats_ptr = ((((((holb_mon_stats_ptr) as u64)).wrapping_add((16u64)))) as *mut holb_monitor_stats);
            }
        }
    }
    if (copy_to_user(((arg) as *mut core::ffi::c_void), ((((generic_stats) as *mut u8)) as *const core::ffi::c_void), ((alloc_size) as u64))) != 0 {
        kfree(((generic_stats) as *const core::ffi::c_void));
        kfree(((out) as *const core::ffi::c_void));
        {
            { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d copy to user failed\0".as_ptr()) as *const u8), ((b"ipa_get_generic_stats\0".as_ptr()) as *const u8), (289 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d copy to user failed\0".as_ptr()) as *const u8), ((b"ipa_get_generic_stats\0".as_ptr()) as *const u8), (289 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d copy to user failed\0".as_ptr()) as *const u8), ((b"ipa_get_generic_stats\0".as_ptr()) as *const u8), (289 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    kfree(((out) as *const core::ffi::c_void));
    kfree(((generic_stats) as *const core::ffi::c_void));
    return (0 as i32);
}

// source line 298
unsafe extern "C" fn ipa_get_clock_stats(mut arg: u64) -> i32 {
    let mut clock_stats: *mut ipa_lnx_clock_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_clock_stats);
    let mut i: i32 = 0 as i32;
    let mut alloc_size: i32 = 0 as i32;
    let mut pm_stats_ptr: *mut pm_client_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pm_client_stats);
    if (!(((((ipa_lnx_agent_ctx).log_type_mask) & ((((2 as i32)) as u32)))) != 0)) {
        {
            { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d Log type CLOCK mask not set\n\0".as_ptr()) as *const u8), ((b"ipa_get_clock_stats\0".as_ptr()) as *const u8), (306 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d Log type CLOCK mask not set\n\0".as_ptr()) as *const u8), ((b"ipa_get_clock_stats\0".as_ptr()) as *const u8), (306 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d Log type CLOCK mask not set\n\0".as_ptr()) as *const u8), ((b"ipa_get_clock_stats\0".as_ptr()) as *const u8), (306 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    alloc_size = (((((24u64)).wrapping_add((((24u64)).wrapping_mul(((((ipa_lnx_agent_ctx).alloc_info).num_pm_clients) as u64)))))) as i32);
    clock_stats = ((memdup_user(((arg) as *const core::ffi::c_void), ((alloc_size) as u64))) as *mut ipa_lnx_clock_stats);
    if __kforge_is_err(((clock_stats) as *const core::ffi::c_void)) {
        {
            { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d copy from user failed\n\0".as_ptr()) as *const u8), ((b"ipa_get_clock_stats\0".as_ptr()) as *const u8), (317 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d copy from user failed\n\0".as_ptr()) as *const u8), ((b"ipa_get_clock_stats\0".as_ptr()) as *const u8), (317 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d copy from user failed\n\0".as_ptr()) as *const u8), ((b"ipa_get_clock_stats\0".as_ptr()) as *const u8), (317 as i32));
                }
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    if (ipa_pm_get_scaling_bw_levels(clock_stats)) != 0 {
        { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d Couldn't get scaling bw levels\n\0".as_ptr()) as *const u8), ((b"ipa_get_clock_stats\0".as_ptr()) as *const u8), (322 as i32)) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d Couldn't get scaling bw levels\n\0".as_ptr()) as *const u8), ((b"ipa_get_clock_stats\0".as_ptr()) as *const u8), (322 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d Couldn't get scaling bw levels\n\0".as_ptr()) as *const u8), ((b"ipa_get_clock_stats\0".as_ptr()) as *const u8), (322 as i32));
            }
        }
    }
    (*(clock_stats)).aggr_bw = ((ipa_pm_get_aggregated_throughput()) as u32);
    (*(clock_stats)).curr_clk_vote = ((ipa_pm_get_current_clk_vote()) as u32);
    (*(clock_stats)).active_clients = (0 as u32);
    pm_stats_ptr = (((((((&raw mut (*(clock_stats)).pm_clnt_stats)) as *mut pm_client_stats)).wrapping_offset(((0 as i32)) as isize))) as *mut pm_client_stats);
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (((ipa_lnx_agent_ctx).alloc_info).num_pm_clients))) { break '__kf_loop_1; }
            if ipa_get_pm_client_stats_filled(pm_stats_ptr, i) {
                { let __lp = ((&raw mut (*(clock_stats)).active_clients)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                pm_stats_ptr = ((((((pm_stats_ptr) as u64)).wrapping_add((24u64)))) as *mut pm_client_stats);
            }
        }
    }
    if (copy_to_user(((arg) as *mut core::ffi::c_void), ((((clock_stats) as *mut u8)) as *const core::ffi::c_void), ((alloc_size) as u64))) != 0 {
        kfree(((clock_stats) as *const core::ffi::c_void));
        {
            { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d copy to user failed\0".as_ptr()) as *const u8), ((b"ipa_get_clock_stats\0".as_ptr()) as *const u8), (341 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d copy to user failed\0".as_ptr()) as *const u8), ((b"ipa_get_clock_stats\0".as_ptr()) as *const u8), (341 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d copy to user failed\0".as_ptr()) as *const u8), ((b"ipa_get_clock_stats\0".as_ptr()) as *const u8), (341 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    kfree(((clock_stats) as *const core::ffi::c_void));
    return (0 as i32);
}

// source line 352
unsafe extern "C" fn ipa_get_gsi_pipe_info(mut pipe_info_ptr_local: *mut ipa_lnx_pipe_info, mut ep: *mut ipa3_ep_context) {
    let mut gsi_ep_info: *const ipa_gsi_ep_config = (core::ptr::null_mut::<core::ffi::c_void>() as *const ipa_gsi_ep_config);
    (*(pipe_info_ptr_local)).client_type = (*(ep)).client;
    if !((*(ep)).sys).is_null() {
        (*(pipe_info_ptr_local)).buff_size = (*((*(ep)).sys)).buff_size;
        (*(pipe_info_ptr_local)).is_common_evt_ring = (((*((*(ep)).sys)).use_comm_evt_ring) as u32);
    }
    (*(pipe_info_ptr_local)).direction = (((((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32)))))) as u32);
    (*(pipe_info_ptr_local)).num_free_buff = (0 as u32);
    (*(pipe_info_ptr_local)).gsi_chan_num = (((*(ep)).gsi_chan_hdl) as u32);
    (*(pipe_info_ptr_local)).gsi_evt_num = (((*(ep)).gsi_evt_ring_hdl) as u32);
    (*(pipe_info_ptr_local)).gsi_prot_type = gsi_get_chan_prot_type((((*(ep)).gsi_chan_hdl) as i32));
    (*(pipe_info_ptr_local)).gsi_chan_state = gsi_get_chan_state((((*(ep)).gsi_chan_hdl) as i32));
    (*(pipe_info_ptr_local)).gsi_chan_stop_stm = gsi_get_chan_stop_stm((((*(ep)).gsi_chan_hdl) as i32), gsi_get_peripheral_ee());
    (*(pipe_info_ptr_local)).gsi_poll_mode = ((gsi_get_chan_poll_mode((((*(ep)).gsi_chan_hdl) as i32))) as u32);
    (*(pipe_info_ptr_local)).gsi_chan_ring_len = gsi_get_ring_len((((*(ep)).gsi_chan_hdl) as i32));
    (*(pipe_info_ptr_local)).gsi_db_in_bytes = ((gsi_get_chan_props_db_in_bytes((((*(ep)).gsi_chan_hdl) as i32))) as u32);
    (*(pipe_info_ptr_local)).gsi_chan_ring_bp = gsi_read_chan_ring_bp((((*(ep)).gsi_chan_hdl) as i32));
    (*(pipe_info_ptr_local)).gsi_chan_ring_rp = gsi_read_chan_ring_rp((((*(ep)).gsi_chan_hdl) as i32), gsi_get_peripheral_ee());
    (*(pipe_info_ptr_local)).gsi_chan_ring_wp = gsi_read_chan_ring_wp((((*(ep)).gsi_chan_hdl) as i32), gsi_get_peripheral_ee());
    gsi_ep_info = ipa_get_gsi_ep_info((*(ep)).client);
    (*(pipe_info_ptr_local)).gsi_ipa_if_tlv = (((if !(gsi_ep_info).is_null() { (*(gsi_ep_info)).ipa_if_tlv } else { (0 as i32) })) as u32);
    (*(pipe_info_ptr_local)).gsi_ipa_if_aos = (((if !(gsi_ep_info).is_null() { (*(gsi_ep_info)).ipa_if_aos } else { (0 as i32) })) as u32);
    (*(pipe_info_ptr_local)).gsi_desc_size = gsi_get_evt_ring_re_size((((*(ep)).gsi_evt_ring_hdl) as i32));
    (*(pipe_info_ptr_local)).gsi_evt_ring_len = gsi_get_evt_ring_len((((*(ep)).gsi_evt_ring_hdl) as i32));
    (*(pipe_info_ptr_local)).gsi_evt_ring_bp = gsi_read_event_ring_bp((((*(ep)).gsi_evt_ring_hdl) as i32));
    (*(pipe_info_ptr_local)).gsi_evt_ring_rp = gsi_get_evt_ring_rp((((*(ep)).gsi_evt_ring_hdl) as i32));
    (*(pipe_info_ptr_local)).gsi_evt_ring_wp = gsi_read_event_ring_wp((((*(ep)).gsi_evt_ring_hdl) as i32), gsi_get_peripheral_ee());
}

// source line 412
unsafe extern "C" fn ipa_lnx_calculate_gsi_ring_summay(mut tx_instance_ptr_local: *mut ipa_lnx_gsi_tx_debug_stats, mut rx_instance_ptr_local: *mut ipa_lnx_gsi_rx_debug_stats, mut client_type: i32) {
    let mut diff_100_perc_cred: u32 = 0 as u32;
    let mut diff_0_perc_cred: u32 = 0 as u32;
    let mut diff_75_perc_cred: u32 = 0 as u32;
    let mut diff_50_perc_cred: u32 = 0 as u32;
    let mut diff_25_perc_cred: u32 = 0 as u32;
    let mut diff_tx_polled: u32 = 0 as u32;
    let mut diff_100_perc_pack: u32 = 0 as u32;
    let mut diff_0_perc_pack: u32 = 0 as u32;
    let mut diff_75_perc_pack: u32 = 0 as u32;
    let mut diff_50_perc_pack: u32 = 0 as u32;
    let mut diff_25_perc_pack: u32 = 0 as u32;
    let mut diff_rx_polled: u32 = 0 as u32;
    if ((((((client_type) < ((134 as i32)))) && (((((client_type) & ((1 as i32)))) == ((1 as i32)))))) && (!(tx_instance_ptr_local).is_null())) {
        if (((*(tx_instance_ptr_local)).num_tx_ring_100_perc_with_cred) >= ((((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).tx_cred_info).num_tx_ring_100_perc_with_cred)) {
            diff_100_perc_cred = (((*(tx_instance_ptr_local)).num_tx_ring_100_perc_with_cred).wrapping_sub((((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).tx_cred_info).num_tx_ring_100_perc_with_cred));
        } else {
            diff_100_perc_cred = (((((4294967295 as u32)).wrapping_sub((((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).tx_cred_info).num_tx_ring_100_perc_with_cred))).wrapping_add((*(tx_instance_ptr_local)).num_tx_ring_100_perc_with_cred));
        }
        if (((*(tx_instance_ptr_local)).num_tx_ring_above_75_perc_cred) >= ((((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).tx_cred_info).num_tx_ring_above_75_perc_cred)) {
            diff_75_perc_cred = (((*(tx_instance_ptr_local)).num_tx_ring_above_75_perc_cred).wrapping_sub((((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).tx_cred_info).num_tx_ring_above_75_perc_cred));
        } else {
            diff_75_perc_cred = (((((4294967295 as u32)).wrapping_sub((((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).tx_cred_info).num_tx_ring_above_75_perc_cred))).wrapping_add((*(tx_instance_ptr_local)).num_tx_ring_above_75_perc_cred));
        }
        if (((*(tx_instance_ptr_local)).num_tx_ring_above_25_perc_cred) >= ((((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).tx_cred_info).num_tx_ring_above_25_perc_cred)) {
            diff_25_perc_cred = (((*(tx_instance_ptr_local)).num_tx_ring_above_25_perc_cred).wrapping_sub((((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).tx_cred_info).num_tx_ring_above_25_perc_cred));
        } else {
            diff_25_perc_cred = (((((4294967295 as u32)).wrapping_sub((((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).tx_cred_info).num_tx_ring_above_25_perc_cred))).wrapping_add((*(tx_instance_ptr_local)).num_tx_ring_above_25_perc_cred));
        }
        if (((*(tx_instance_ptr_local)).num_tx_ring_0_perc_with_cred) >= ((((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).tx_cred_info).num_tx_ring_0_perc_with_cred)) {
            diff_0_perc_cred = (((*(tx_instance_ptr_local)).num_tx_ring_0_perc_with_cred).wrapping_sub((((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).tx_cred_info).num_tx_ring_0_perc_with_cred));
        } else {
            diff_0_perc_cred = (((((4294967295 as u32)).wrapping_sub((((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).tx_cred_info).num_tx_ring_0_perc_with_cred))).wrapping_add((*(tx_instance_ptr_local)).num_tx_ring_0_perc_with_cred));
        }
        if (((*(tx_instance_ptr_local)).num_tx_ring_stats_polled) >= ((((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).tx_cred_info).num_tx_ring_stats_polled)) {
            diff_tx_polled = (((*(tx_instance_ptr_local)).num_tx_ring_stats_polled).wrapping_sub((((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).tx_cred_info).num_tx_ring_stats_polled));
        } else {
            diff_tx_polled = (((((4294967295 as u32)).wrapping_sub((((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).tx_cred_info).num_tx_ring_stats_polled))).wrapping_add((*(tx_instance_ptr_local)).num_tx_ring_stats_polled));
        }
        (((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).tx_cred_info).num_tx_ring_100_perc_with_cred = (*(tx_instance_ptr_local)).num_tx_ring_100_perc_with_cred;
        (((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).tx_cred_info).num_tx_ring_0_perc_with_cred = (*(tx_instance_ptr_local)).num_tx_ring_0_perc_with_cred;
        (((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).tx_cred_info).num_tx_ring_above_75_perc_cred = (*(tx_instance_ptr_local)).num_tx_ring_above_75_perc_cred;
        (((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).tx_cred_info).num_tx_ring_above_25_perc_cred = (*(tx_instance_ptr_local)).num_tx_ring_above_25_perc_cred;
        (((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).tx_cred_info).num_tx_ring_stats_polled = (*(tx_instance_ptr_local)).num_tx_ring_stats_polled;
        diff_50_perc_cred = ((diff_tx_polled).wrapping_sub(((((((diff_100_perc_cred).wrapping_add(diff_75_perc_cred))).wrapping_add(diff_25_perc_cred))).wrapping_add(diff_0_perc_cred))));
        (*(tx_instance_ptr_local)).tx_summary = { let __a: u32 = ((((((((((diff_100_perc_cred).wrapping_mul((((100 as i32)) as u32)))).wrapping_add(((diff_75_perc_cred).wrapping_mul((((75 as i32)) as u32)))))).wrapping_add(((diff_50_perc_cred).wrapping_mul((((50 as i32)) as u32)))))).wrapping_add(((diff_25_perc_cred).wrapping_mul((((25 as i32)) as u32)))))).wrapping_add(((diff_0_perc_cred).wrapping_mul((0 as u32))))); let __b: u32 = diff_tx_polled; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    } else {
        if (((!(((((client_type) < ((134 as i32)))) && (((((client_type) & ((1 as i32)))) == ((1 as i32)))))))) && (!(rx_instance_ptr_local).is_null())) {
            if (((*(rx_instance_ptr_local)).num_rx_ring_100_perc_with_pack) >= ((((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).rx_pack_info).num_rx_ring_100_perc_with_pack)) {
                diff_100_perc_pack = (((*(rx_instance_ptr_local)).num_rx_ring_100_perc_with_pack).wrapping_sub((((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).rx_pack_info).num_rx_ring_100_perc_with_pack));
            } else {
                diff_100_perc_pack = (((((4294967295 as u32)).wrapping_sub((((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).rx_pack_info).num_rx_ring_100_perc_with_pack))).wrapping_add((*(rx_instance_ptr_local)).num_rx_ring_100_perc_with_pack));
            }
            if (((*(rx_instance_ptr_local)).num_rx_ring_above_75_perc_pack) >= ((((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).rx_pack_info).num_rx_ring_above_75_perc_pack)) {
                diff_75_perc_pack = (((*(rx_instance_ptr_local)).num_rx_ring_above_75_perc_pack).wrapping_sub((((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).rx_pack_info).num_rx_ring_above_75_perc_pack));
            } else {
                diff_75_perc_pack = (((((4294967295 as u32)).wrapping_sub((((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).rx_pack_info).num_rx_ring_above_75_perc_pack))).wrapping_add((*(rx_instance_ptr_local)).num_rx_ring_above_75_perc_pack));
            }
            if (((*(rx_instance_ptr_local)).num_rx_ring_above_25_perc_pack) >= ((((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).rx_pack_info).num_rx_ring_above_25_perc_pack)) {
                diff_25_perc_pack = (((*(rx_instance_ptr_local)).num_rx_ring_above_25_perc_pack).wrapping_sub((((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).rx_pack_info).num_rx_ring_above_25_perc_pack));
            } else {
                diff_25_perc_pack = (((((4294967295 as u32)).wrapping_sub((((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).rx_pack_info).num_rx_ring_above_25_perc_pack))).wrapping_add((*(rx_instance_ptr_local)).num_rx_ring_above_25_perc_pack));
            }
            if (((*(rx_instance_ptr_local)).num_rx_ring_0_perc_with_pack) >= ((((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).rx_pack_info).num_rx_ring_0_perc_with_pack)) {
                diff_0_perc_pack = (((*(rx_instance_ptr_local)).num_rx_ring_0_perc_with_pack).wrapping_sub((((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).rx_pack_info).num_rx_ring_0_perc_with_pack));
            } else {
                diff_0_perc_pack = (((((4294967295 as u32)).wrapping_sub((((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).rx_pack_info).num_rx_ring_0_perc_with_pack))).wrapping_add((*(rx_instance_ptr_local)).num_rx_ring_0_perc_with_pack));
            }
            if (((*(rx_instance_ptr_local)).num_rx_ring_stats_polled) >= ((((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).rx_pack_info).num_rx_ring_stats_polled)) {
                diff_rx_polled = (((*(rx_instance_ptr_local)).num_rx_ring_stats_polled).wrapping_sub((((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).rx_pack_info).num_rx_ring_stats_polled));
            } else {
                diff_rx_polled = (((((4294967295 as u32)).wrapping_sub((((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).rx_pack_info).num_rx_ring_stats_polled))).wrapping_add((*(rx_instance_ptr_local)).num_rx_ring_stats_polled));
            }
            (((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).rx_pack_info).num_rx_ring_100_perc_with_pack = (*(rx_instance_ptr_local)).num_rx_ring_100_perc_with_pack;
            (((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).rx_pack_info).num_rx_ring_0_perc_with_pack = (*(rx_instance_ptr_local)).num_rx_ring_0_perc_with_pack;
            (((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).rx_pack_info).num_rx_ring_above_75_perc_pack = (*(rx_instance_ptr_local)).num_rx_ring_above_75_perc_pack;
            (((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).rx_pack_info).num_rx_ring_above_25_perc_pack = (*(rx_instance_ptr_local)).num_rx_ring_above_25_perc_pack;
            (((*((((&raw mut (poll_pack_and_cred_info))) as *mut ipa_gsi_ring_prev_poll_info)).wrapping_offset((client_type) as isize))).rx_pack_info).num_rx_ring_stats_polled = (*(rx_instance_ptr_local)).num_rx_ring_stats_polled;
            diff_50_perc_pack = ((diff_rx_polled).wrapping_sub(((((((diff_100_perc_pack).wrapping_add(diff_75_perc_pack))).wrapping_add(diff_25_perc_pack))).wrapping_add(diff_0_perc_pack))));
            (*(rx_instance_ptr_local)).rx_summary = { let __a: u32 = ((((((((((diff_100_perc_pack).wrapping_mul((0 as u32)))).wrapping_add(((diff_75_perc_pack).wrapping_mul((((25 as i32)) as u32)))))).wrapping_add(((diff_50_perc_pack).wrapping_mul((((50 as i32)) as u32)))))).wrapping_add(((diff_25_perc_pack).wrapping_mul((((75 as i32)) as u32)))))).wrapping_add(((diff_0_perc_pack).wrapping_mul((((100 as i32)) as u32))))); let __b: u32 = diff_rx_polled; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        }
    }
}

// source line 606
unsafe extern "C" fn ipa_get_wlan_inst_stats(mut arg: u64) -> i32 {
    let mut wlan_stats: *mut ipa_lnx_wlan_inst_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_wlan_inst_stats);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut alloc_size: i32 = 0 as i32;
    let mut ep_idx: i32 = 0 as i32;
    let mut client_type: i32 = 0 as i32;
    let mut pipe_info_ptr: *mut ipa_lnx_pipe_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_pipe_info);
    let mut tx_instance_ptr: *mut ipa_lnx_gsi_tx_debug_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_gsi_tx_debug_stats);
    let mut rx_instance_ptr: *mut ipa_lnx_gsi_rx_debug_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_gsi_rx_debug_stats);
    let mut pipe_info_ptr_local: *mut ipa_lnx_pipe_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_pipe_info);
    let mut tx_instance_ptr_local: *mut ipa_lnx_gsi_tx_debug_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_gsi_tx_debug_stats);
    let mut rx_instance_ptr_local: *mut ipa_lnx_gsi_rx_debug_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_gsi_rx_debug_stats);
    let mut instance_ptr: *mut wlan_instance_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_instance_info);
    let mut stats: ipa_uc_dbg_ring_stats = core::mem::zeroed::<ipa_uc_dbg_ring_stats>();
    '__lbl_success: {
        pipe_info_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_pipe_info);
        tx_instance_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_gsi_tx_debug_stats);
        rx_instance_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_gsi_rx_debug_stats);
        pipe_info_ptr_local = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_pipe_info);
        tx_instance_ptr_local = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_gsi_tx_debug_stats);
        rx_instance_ptr_local = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_gsi_rx_debug_stats);
        instance_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_instance_info);
        if (!(((((ipa_lnx_agent_ctx).log_type_mask) & ((((4 as i32)) as u32)))) != 0)) {
            {
                { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d Log type WLAN mask not set\n\0".as_ptr()) as *const u8), ((b"ipa_get_wlan_inst_stats\0".as_ptr()) as *const u8), (623 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d Log type WLAN mask not set\n\0".as_ptr()) as *const u8), ((b"ipa_get_wlan_inst_stats\0".as_ptr()) as *const u8), (623 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d Log type WLAN mask not set\n\0".as_ptr()) as *const u8), ((b"ipa_get_wlan_inst_stats\0".as_ptr()) as *const u8), (623 as i32));
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        alloc_size = (((((8u64)).wrapping_add(((((((ipa_lnx_agent_ctx).alloc_info).num_wlan_instances) as u64)).wrapping_mul((40u64)))))) as i32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (((ipa_lnx_agent_ctx).alloc_info).num_wlan_instances))) { break '__kf_loop_1; }
                alloc_size = ((((((((((alloc_size) as u64)).wrapping_add(((((((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).wlan_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_tx_instances) as u64)).wrapping_mul((56u64)))))).wrapping_add(((((((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).wlan_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_rx_instances) as u64)).wrapping_mul((48u64)))))).wrapping_add(((((((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).wlan_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_pipes) as u64)).wrapping_mul((120u64)))))) as i32);
            }
        }
        wlan_stats = ((memdup_user(((arg) as *const core::ffi::c_void), ((alloc_size) as u64))) as *mut ipa_lnx_wlan_inst_stats);
        if __kforge_is_err(((wlan_stats) as *const core::ffi::c_void)) {
            {
                { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d copy from user failed\0".as_ptr()) as *const u8), ((b"ipa_get_wlan_inst_stats\0".as_ptr()) as *const u8), (643 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d copy from user failed\0".as_ptr()) as *const u8), ((b"ipa_get_wlan_inst_stats\0".as_ptr()) as *const u8), (643 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d copy from user failed\0".as_ptr()) as *const u8), ((b"ipa_get_wlan_inst_stats\0".as_ptr()) as *const u8), (643 as i32));
                    }
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        if (!((((ipa_lnx_agent_ctx).alloc_info).num_wlan_instances) != 0)) {
            break '__lbl_success;
        }
        (*(wlan_stats)).num_wlan_instance = ((ipa_lnx_agent_ctx).alloc_info).num_wlan_instances;
        instance_ptr = (((((((&raw mut (*(wlan_stats)).instance_info)) as *mut wlan_instance_info)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_instance_info);
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(wlan_stats)).num_wlan_instance))) { break '__kf_loop_2; }
                (*(instance_ptr)).num_pipes = ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).wlan_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_pipes;
                ((*(instance_ptr)).gsi_debug_stats).num_tx_instances = ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).wlan_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_tx_instances;
                ((*(instance_ptr)).gsi_debug_stats).num_rx_instances = ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).wlan_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_rx_instances;
                if (ipa3_get_wdi3_gsi_stats((((&raw mut (stats))) as *mut ipa_uc_dbg_ring_stats))) != 0 {
                    instance_ptr = ((((((((((((instance_ptr) as u64)).wrapping_add((40u64)))).wrapping_add(((((((*(instance_ptr)).gsi_debug_stats).num_tx_instances) as u64)).wrapping_mul((56u64)))))).wrapping_add(((((((*(instance_ptr)).gsi_debug_stats).num_rx_instances) as u64)).wrapping_mul((48u64)))))).wrapping_add((((((*(instance_ptr)).num_pipes) as u64)).wrapping_mul((120u64)))))) as *mut wlan_instance_info);
                    continue '__kf_loop_2;
                }
                (*(instance_ptr)).instance_id = ((i) as u32);
                (*(instance_ptr)).wdi_ver = ((ipa_get_wdi_version()) as u32);
                (*(instance_ptr)).wlan_mode = ipa_get_wlan_intf_mode();
                (*(instance_ptr)).wdi_over_gsi = (((*(ipa3_ctx)).ipa_wdi3_over_gsi) as u32);
                (*(instance_ptr)).dbs_mode = ((ipa_wdi_is_tx1_used()) as u32);
                (*(instance_ptr)).pm_bandwidth = ((ipa_pm_get_pm_clnt_throughput((*((((&raw mut ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).wlan_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).tx_inst_client_type)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) as u32);
                tx_instance_ptr = ((((((instance_ptr) as u64)).wrapping_add((40u64)))) as *mut ipa_lnx_gsi_tx_debug_stats);
                {
                    j = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < (((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).wlan_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_tx_instances))) { break '__kf_loop_3; }
                        tx_instance_ptr_local = ((((((tx_instance_ptr) as u64)).wrapping_add(((((j) as u64)).wrapping_mul((56u64)))))) as *mut ipa_lnx_gsi_tx_debug_stats);
                        client_type = (((*((((&raw mut ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).wlan_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).tx_inst_client_type)) as *mut u32)).wrapping_offset((j) as isize))) as i32);
                        (*(tx_instance_ptr_local)).tx_client = ((client_type) as u32);
                        (*(tx_instance_ptr_local)).num_tx_ring_100_perc_with_cred = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((((1 as i32)).wrapping_add(j))) as isize))).ringFull)) as *const u32);
                        (*(tx_instance_ptr_local)).num_tx_ring_0_perc_with_cred = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((((1 as i32)).wrapping_add(j))) as isize))).ringEmpty)) as *const u32);
                        (*(tx_instance_ptr_local)).num_tx_ring_above_75_perc_cred = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((((1 as i32)).wrapping_add(j))) as isize))).ringUsageHigh)) as *const u32);
                        (*(tx_instance_ptr_local)).num_tx_ring_above_25_perc_cred = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((((1 as i32)).wrapping_add(j))) as isize))).ringUsageLow)) as *const u32);
                        (*(tx_instance_ptr_local)).num_tx_ring_stats_polled = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((((1 as i32)).wrapping_add(j))) as isize))).RingUtilCount)) as *const u32);
                        ipa_lnx_calculate_gsi_ring_summay(tx_instance_ptr_local, (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_gsi_rx_debug_stats), client_type);
                        (*(tx_instance_ptr_local)).num_tx_oob = (0 as u32);
                        (*(tx_instance_ptr_local)).num_tx_oob_time = (0 as u32);
                        (*(tx_instance_ptr_local)).gsi_debug1 = (0 as u32);
                        (*(tx_instance_ptr_local)).gsi_debug2 = (0 as u32);
                        (*(tx_instance_ptr_local)).gsi_debug3 = (0 as u32);
                        (*(tx_instance_ptr_local)).gsi_debug4 = (0 as u32);
                    }
                }
                rx_instance_ptr = ((((((((instance_ptr) as u64)).wrapping_add((40u64)))).wrapping_add((((56u64)).wrapping_mul(((((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).wlan_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_tx_instances) as u64)))))) as *mut ipa_lnx_gsi_rx_debug_stats);
                {
                    j = (0 as i32);
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < (((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).wlan_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_rx_instances))) { break '__kf_loop_4; }
                        rx_instance_ptr_local = ((((((rx_instance_ptr) as u64)).wrapping_add(((((j) as u64)).wrapping_mul((48u64)))))) as *mut ipa_lnx_gsi_rx_debug_stats);
                        client_type = (((*((((&raw mut ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).wlan_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).rx_inst_client_type)) as *mut u32)).wrapping_offset((j) as isize))) as i32);
                        (*(rx_instance_ptr_local)).rx_client = ((client_type) as u32);
                        (*(rx_instance_ptr_local)).num_rx_ring_100_perc_with_pack = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset((j) as isize))).ringFull)) as *const u32);
                        (*(rx_instance_ptr_local)).num_rx_ring_0_perc_with_pack = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset((j) as isize))).ringEmpty)) as *const u32);
                        (*(rx_instance_ptr_local)).num_rx_ring_above_75_perc_pack = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset((j) as isize))).ringUsageHigh)) as *const u32);
                        (*(rx_instance_ptr_local)).num_rx_ring_above_25_perc_pack = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset((j) as isize))).ringUsageLow)) as *const u32);
                        (*(rx_instance_ptr_local)).num_rx_ring_stats_polled = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset((j) as isize))).RingUtilCount)) as *const u32);
                        (*(rx_instance_ptr_local)).num_rx_drop_stats = (0 as u32);
                        ipa_lnx_calculate_gsi_ring_summay((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_gsi_tx_debug_stats), rx_instance_ptr_local, client_type);
                        (*(rx_instance_ptr_local)).gsi_debug1 = (0 as u32);
                        (*(rx_instance_ptr_local)).gsi_debug2 = (0 as u32);
                        (*(rx_instance_ptr_local)).gsi_debug3 = (0 as u32);
                        (*(rx_instance_ptr_local)).gsi_debug4 = (0 as u32);
                    }
                }
                pipe_info_ptr = ((((((((((instance_ptr) as u64)).wrapping_add((40u64)))).wrapping_add((((56u64)).wrapping_mul(((((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).wlan_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_tx_instances) as u64)))))).wrapping_add((((48u64)).wrapping_mul(((((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).wlan_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_rx_instances) as u64)))))) as *mut ipa_lnx_pipe_info);
                {
                    j = (0 as i32);
                    let mut __kf_first_5: bool = true;
                    '__kf_loop_5: loop {
                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < ((*(instance_ptr)).num_pipes))) { break '__kf_loop_5; }
                        pipe_info_ptr_local = ((((((pipe_info_ptr) as u64)).wrapping_add(((((j) as u64)).wrapping_mul((120u64)))))) as *mut ipa_lnx_pipe_info);
                        ep_idx = ipa_get_ep_mapping((*((((&raw mut ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).wlan_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).pipes_client_type)) as *mut u32)).wrapping_offset((j) as isize)));
                        if ((ep_idx) == (((1 as i32)).wrapping_neg())) {
                            kfree(((wlan_stats) as *const core::ffi::c_void));
                            return ((14 as i32)).wrapping_neg();
                        }
                        (*(pipe_info_ptr_local)).pipe_num = ((ep_idx) as u32);
                        ipa_get_gsi_pipe_info(pipe_info_ptr_local, (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ep_idx) as isize))) as *mut ipa3_ep_context));
                    }
                }
                instance_ptr = ((((((pipe_info_ptr) as u64)).wrapping_add((((120u64)).wrapping_mul((((*(instance_ptr)).num_pipes) as u64)))))) as *mut wlan_instance_info);
            }
        }
    } // label: success
    if (copy_to_user(((arg) as *mut core::ffi::c_void), ((((wlan_stats) as *mut u8)) as *const core::ffi::c_void), ((alloc_size) as u64))) != 0 {
        {
            { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d copy to user failed\0".as_ptr()) as *const u8), ((b"ipa_get_wlan_inst_stats\0".as_ptr()) as *const u8), (782 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d copy to user failed\0".as_ptr()) as *const u8), ((b"ipa_get_wlan_inst_stats\0".as_ptr()) as *const u8), (782 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d copy to user failed\0".as_ptr()) as *const u8), ((b"ipa_get_wlan_inst_stats\0".as_ptr()) as *const u8), (782 as i32));
                }
            }
        }
        kfree(((wlan_stats) as *const core::ffi::c_void));
        return ((14 as i32)).wrapping_neg();
    }
    kfree(((wlan_stats) as *const core::ffi::c_void));
    return (0 as i32);
    0 as i32
}

// source line 791
unsafe extern "C" fn ipa_get_eth_inst_stats(mut arg: u64) -> i32 {
    let mut eth_stats: *mut ipa_lnx_eth_inst_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_eth_inst_stats);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut alloc_size: i32 = 0 as i32;
    let mut ep_idx: i32 = 0 as i32;
    let mut client_type: i32 = 0 as i32;
    let mut pipe_info_ptr: *mut ipa_lnx_pipe_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_pipe_info);
    let mut tx_instance_ptr: *mut ipa_lnx_gsi_tx_debug_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_gsi_tx_debug_stats);
    let mut rx_instance_ptr: *mut ipa_lnx_gsi_rx_debug_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_gsi_rx_debug_stats);
    let mut pipe_info_ptr_local: *mut ipa_lnx_pipe_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_pipe_info);
    let mut tx_instance_ptr_local: *mut ipa_lnx_gsi_tx_debug_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_gsi_tx_debug_stats);
    let mut rx_instance_ptr_local: *mut ipa_lnx_gsi_rx_debug_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_gsi_rx_debug_stats);
    let mut instance_ptr: *mut eth_instance_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eth_instance_info);
    let mut stats: ipa_uc_dbg_ring_stats = core::mem::zeroed::<ipa_uc_dbg_ring_stats>();
    '__lbl_success: {
        pipe_info_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_pipe_info);
        tx_instance_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_gsi_tx_debug_stats);
        rx_instance_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_gsi_rx_debug_stats);
        pipe_info_ptr_local = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_pipe_info);
        tx_instance_ptr_local = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_gsi_tx_debug_stats);
        rx_instance_ptr_local = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_gsi_rx_debug_stats);
        instance_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eth_instance_info);
        if (!(((((ipa_lnx_agent_ctx).log_type_mask) & ((((8 as i32)) as u32)))) != 0)) {
            {
                { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d Log type ETH mask not set\n\0".as_ptr()) as *const u8), ((b"ipa_get_eth_inst_stats\0".as_ptr()) as *const u8), (808 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d Log type ETH mask not set\n\0".as_ptr()) as *const u8), ((b"ipa_get_eth_inst_stats\0".as_ptr()) as *const u8), (808 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d Log type ETH mask not set\n\0".as_ptr()) as *const u8), ((b"ipa_get_eth_inst_stats\0".as_ptr()) as *const u8), (808 as i32));
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        alloc_size = (((((8u64)).wrapping_add(((((((ipa_lnx_agent_ctx).alloc_info).num_eth_instances) as u64)).wrapping_mul((24u64)))))) as i32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (((ipa_lnx_agent_ctx).alloc_info).num_eth_instances))) { break '__kf_loop_1; }
                alloc_size = ((((((((((alloc_size) as u64)).wrapping_add(((((((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).eth_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_tx_instances) as u64)).wrapping_mul((56u64)))))).wrapping_add(((((((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).eth_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_rx_instances) as u64)).wrapping_mul((48u64)))))).wrapping_add(((((((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).eth_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_pipes) as u64)).wrapping_mul((120u64)))))) as i32);
            }
        }
        eth_stats = ((memdup_user(((arg) as *const core::ffi::c_void), ((alloc_size) as u64))) as *mut ipa_lnx_eth_inst_stats);
        if __kforge_is_err(((eth_stats) as *const core::ffi::c_void)) {
            {
                { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d copy from user failed\0".as_ptr()) as *const u8), ((b"ipa_get_eth_inst_stats\0".as_ptr()) as *const u8), (828 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d copy from user failed\0".as_ptr()) as *const u8), ((b"ipa_get_eth_inst_stats\0".as_ptr()) as *const u8), (828 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d copy from user failed\0".as_ptr()) as *const u8), ((b"ipa_get_eth_inst_stats\0".as_ptr()) as *const u8), (828 as i32));
                    }
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        (*(eth_stats)).num_eth_instance = ((ipa_lnx_agent_ctx).alloc_info).num_eth_instances;
        if (!((((ipa_lnx_agent_ctx).alloc_info).num_eth_instances) != 0)) {
            break '__lbl_success;
        }
        instance_ptr = (((((((&raw mut (*(eth_stats)).instance_info)) as *mut eth_instance_info)).wrapping_offset(((0 as i32)) as isize))) as *mut eth_instance_info);
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(eth_stats)).num_eth_instance))) { break '__kf_loop_2; }
                (*(instance_ptr)).instance_id = ((i) as u32);
                (*(instance_ptr)).num_pipes = ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).eth_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_pipes;
                ((*(instance_ptr)).gsi_debug_stats).num_tx_instances = ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).eth_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_tx_instances;
                ((*(instance_ptr)).gsi_debug_stats).num_rx_instances = ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).eth_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_rx_instances;
                tx_instance_ptr = ((((((instance_ptr) as u64)).wrapping_add((24u64)))) as *mut ipa_lnx_gsi_tx_debug_stats);
                {
                    j = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < (((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).eth_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_tx_instances))) { break '__kf_loop_3; }
                        tx_instance_ptr_local = ((((((tx_instance_ptr) as u64)).wrapping_add(((((j) as u64)).wrapping_mul((56u64)))))) as *mut ipa_lnx_gsi_tx_debug_stats);
                        (*(instance_ptr)).eth_mode = (*((((&raw mut ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).eth_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).tx_inst_client_type)) as *mut u32)).wrapping_offset((j) as isize));
                        if (((((((((*(instance_ptr)).eth_mode) == ((0 as u32)))) || ((((*(instance_ptr)).eth_mode) == ((((1 as i32)) as u32)))))) || ((((*(instance_ptr)).eth_mode) == ((((4 as i32)) as u32)))))) || ((((*(instance_ptr)).eth_mode) == ((((5 as i32)) as u32))))) {
                            if (((*(instance_ptr)).eth_mode) == ((((4 as i32)) as u32))) {
                                if (ipa3_get_ntn_gsi_stats((((&raw mut (stats))) as *mut ipa_uc_dbg_ring_stats))) != 0 {
                                    instance_ptr = ((((((((((((instance_ptr) as u64)).wrapping_add((24u64)))).wrapping_add(((((((*(instance_ptr)).gsi_debug_stats).num_tx_instances) as u64)).wrapping_mul((56u64)))))).wrapping_add(((((((*(instance_ptr)).gsi_debug_stats).num_rx_instances) as u64)).wrapping_mul((48u64)))))).wrapping_add((((((*(instance_ptr)).num_pipes) as u64)).wrapping_mul((120u64)))))) as *mut eth_instance_info);
                                    continue '__kf_loop_3;
                                }
                            } else {
                                if (ipa3_get_aqc_gsi_stats((((&raw mut (stats))) as *mut ipa_uc_dbg_ring_stats))) != 0 {
                                    instance_ptr = ((((((((((((instance_ptr) as u64)).wrapping_add((24u64)))).wrapping_add(((((((*(instance_ptr)).gsi_debug_stats).num_tx_instances) as u64)).wrapping_mul((56u64)))))).wrapping_add(((((((*(instance_ptr)).gsi_debug_stats).num_rx_instances) as u64)).wrapping_mul((48u64)))))).wrapping_add((((((*(instance_ptr)).num_pipes) as u64)).wrapping_mul((120u64)))))) as *mut eth_instance_info);
                                    continue '__kf_loop_3;
                                }
                            }
                            if (((((*(instance_ptr)).eth_mode) == ((((4 as i32)) as u32)))) || ((((*(instance_ptr)).eth_mode) == ((((5 as i32)) as u32))))) {
                                (*(tx_instance_ptr_local)).tx_client = (((49 as i32)) as u32);
                            } else {
                                (*(tx_instance_ptr_local)).tx_client = (((103 as i32)) as u32);
                            }
                            client_type = (((*(tx_instance_ptr_local)).tx_client) as i32);
                            (*(instance_ptr)).pm_bandwidth = ((ipa_pm_get_pm_clnt_throughput(((client_type) as u32))) as u32);
                            (*(tx_instance_ptr_local)).num_tx_ring_100_perc_with_cred = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((1 as i32)) as isize))).ringFull)) as *const u32);
                            (*(tx_instance_ptr_local)).num_tx_ring_0_perc_with_cred = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((1 as i32)) as isize))).ringEmpty)) as *const u32);
                            (*(tx_instance_ptr_local)).num_tx_ring_above_75_perc_cred = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((1 as i32)) as isize))).ringUsageHigh)) as *const u32);
                            (*(tx_instance_ptr_local)).num_tx_ring_above_25_perc_cred = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((1 as i32)) as isize))).ringUsageLow)) as *const u32);
                            (*(tx_instance_ptr_local)).num_tx_ring_stats_polled = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((1 as i32)) as isize))).RingUtilCount)) as *const u32);
                            ipa_lnx_calculate_gsi_ring_summay(tx_instance_ptr_local, (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_gsi_rx_debug_stats), client_type);
                            (*(tx_instance_ptr_local)).num_tx_oob = (0 as u32);
                            (*(tx_instance_ptr_local)).num_tx_oob_time = (0 as u32);
                            (*(tx_instance_ptr_local)).gsi_debug1 = (0 as u32);
                            (*(tx_instance_ptr_local)).gsi_debug2 = (0 as u32);
                            (*(tx_instance_ptr_local)).gsi_debug3 = (0 as u32);
                            (*(tx_instance_ptr_local)).gsi_debug4 = (0 as u32);
                        } else {
                            if (((((*(instance_ptr)).eth_mode) == ((((2 as i32)) as u32)))) || ((((*(instance_ptr)).eth_mode) == ((((3 as i32)) as u32))))) {
                                if (ipa3_get_rtk_gsi_stats((((&raw mut (stats))) as *mut ipa_uc_dbg_ring_stats))) != 0 {
                                    instance_ptr = ((((((((((((instance_ptr) as u64)).wrapping_add((24u64)))).wrapping_add(((((((*(instance_ptr)).gsi_debug_stats).num_tx_instances) as u64)).wrapping_mul((56u64)))))).wrapping_add(((((((*(instance_ptr)).gsi_debug_stats).num_rx_instances) as u64)).wrapping_mul((48u64)))))).wrapping_add((((((*(instance_ptr)).num_pipes) as u64)).wrapping_mul((120u64)))))) as *mut eth_instance_info);
                                    continue '__kf_loop_3;
                                }
                                client_type = (109 as i32);
                                (*(instance_ptr)).pm_bandwidth = ((ipa_pm_get_pm_clnt_throughput(((client_type) as u32))) as u32);
                                (*(tx_instance_ptr_local)).tx_client = ((client_type) as u32);
                                (*(tx_instance_ptr_local)).num_tx_ring_100_perc_with_cred = core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut ((stats).u).rtk)) as *mut ipa_uc_dbg_rtk_ring_stats)).wrapping_offset(((1 as i32)) as isize))).commStats)) as *mut IpaHwRingStats_t)).ringFull)) as *const u32);
                                (*(tx_instance_ptr_local)).num_tx_ring_0_perc_with_cred = core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut ((stats).u).rtk)) as *mut ipa_uc_dbg_rtk_ring_stats)).wrapping_offset(((1 as i32)) as isize))).commStats)) as *mut IpaHwRingStats_t)).ringEmpty)) as *const u32);
                                (*(tx_instance_ptr_local)).num_tx_ring_above_75_perc_cred = core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut ((stats).u).rtk)) as *mut ipa_uc_dbg_rtk_ring_stats)).wrapping_offset(((1 as i32)) as isize))).commStats)) as *mut IpaHwRingStats_t)).ringUsageHigh)) as *const u32);
                                (*(tx_instance_ptr_local)).num_tx_ring_above_25_perc_cred = core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut ((stats).u).rtk)) as *mut ipa_uc_dbg_rtk_ring_stats)).wrapping_offset(((1 as i32)) as isize))).commStats)) as *mut IpaHwRingStats_t)).ringUsageLow)) as *const u32);
                                (*(tx_instance_ptr_local)).num_tx_ring_stats_polled = core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut ((stats).u).rtk)) as *mut ipa_uc_dbg_rtk_ring_stats)).wrapping_offset(((1 as i32)) as isize))).commStats)) as *mut IpaHwRingStats_t)).RingUtilCount)) as *const u32);
                                ipa_lnx_calculate_gsi_ring_summay(tx_instance_ptr_local, (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_gsi_rx_debug_stats), client_type);
                                (*(tx_instance_ptr_local)).num_tx_oob = (0 as u32);
                                (*(tx_instance_ptr_local)).num_tx_oob_time = (0 as u32);
                                (*(tx_instance_ptr_local)).gsi_debug1 = (0 as u32);
                                (*(tx_instance_ptr_local)).gsi_debug2 = (0 as u32);
                                (*(tx_instance_ptr_local)).gsi_debug3 = (0 as u32);
                                (*(tx_instance_ptr_local)).gsi_debug4 = (0 as u32);
                            } else {
                                { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d Eth tx client type not found\0".as_ptr()) as *const u8), ((b"ipa_get_eth_inst_stats\0".as_ptr()) as *const u8), (976 as i32)) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d Eth tx client type not found\0".as_ptr()) as *const u8), ((b"ipa_get_eth_inst_stats\0".as_ptr()) as *const u8), (976 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d Eth tx client type not found\0".as_ptr()) as *const u8), ((b"ipa_get_eth_inst_stats\0".as_ptr()) as *const u8), (976 as i32));
                                    }
                                }
                            }
                        }
                    }
                }
                rx_instance_ptr = ((((((((instance_ptr) as u64)).wrapping_add((24u64)))).wrapping_add((((56u64)).wrapping_mul(((((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).eth_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_tx_instances) as u64)))))) as *mut ipa_lnx_gsi_rx_debug_stats);
                {
                    j = (0 as i32);
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < (((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).eth_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_rx_instances))) { break '__kf_loop_4; }
                        rx_instance_ptr_local = ((((((rx_instance_ptr) as u64)).wrapping_add(((((j) as u64)).wrapping_mul((48u64)))))) as *mut ipa_lnx_gsi_rx_debug_stats);
                        if (((((((((*(instance_ptr)).eth_mode) == ((0 as u32)))) || ((((*(instance_ptr)).eth_mode) == ((((1 as i32)) as u32)))))) || ((((*(instance_ptr)).eth_mode) == ((((4 as i32)) as u32)))))) || ((((*(instance_ptr)).eth_mode) == ((((5 as i32)) as u32))))) {
                            if (((((*(instance_ptr)).eth_mode) == ((((4 as i32)) as u32)))) || ((((*(instance_ptr)).eth_mode) == ((((5 as i32)) as u32))))) {
                                (*(rx_instance_ptr_local)).rx_client = (((48 as i32)) as u32);
                            } else {
                                (*(rx_instance_ptr_local)).rx_client = (((102 as i32)) as u32);
                            }
                            client_type = (((*(rx_instance_ptr_local)).rx_client) as i32);
                            (*(rx_instance_ptr_local)).num_rx_ring_100_perc_with_pack = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((0 as i32)) as isize))).ringFull)) as *const u32);
                            (*(rx_instance_ptr_local)).num_rx_ring_0_perc_with_pack = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((0 as i32)) as isize))).ringEmpty)) as *const u32);
                            (*(rx_instance_ptr_local)).num_rx_ring_above_75_perc_pack = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((0 as i32)) as isize))).ringUsageHigh)) as *const u32);
                            (*(rx_instance_ptr_local)).num_rx_ring_above_25_perc_pack = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((0 as i32)) as isize))).ringUsageLow)) as *const u32);
                            (*(rx_instance_ptr_local)).num_rx_ring_stats_polled = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((0 as i32)) as isize))).RingUtilCount)) as *const u32);
                            (*(rx_instance_ptr_local)).num_rx_drop_stats = (0 as u32);
                            ipa_lnx_calculate_gsi_ring_summay((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_gsi_tx_debug_stats), rx_instance_ptr_local, client_type);
                            (*(rx_instance_ptr_local)).gsi_debug1 = (0 as u32);
                            (*(rx_instance_ptr_local)).gsi_debug2 = (0 as u32);
                            (*(rx_instance_ptr_local)).gsi_debug3 = (0 as u32);
                            (*(rx_instance_ptr_local)).gsi_debug4 = (0 as u32);
                        } else {
                            if (((((*(instance_ptr)).eth_mode) == ((((2 as i32)) as u32)))) || ((((*(instance_ptr)).eth_mode) == ((((3 as i32)) as u32))))) {
                                client_type = (108 as i32);
                                (*(rx_instance_ptr_local)).rx_client = ((client_type) as u32);
                                (*(rx_instance_ptr_local)).num_rx_ring_100_perc_with_pack = core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut ((stats).u).rtk)) as *mut ipa_uc_dbg_rtk_ring_stats)).wrapping_offset(((0 as i32)) as isize))).commStats)) as *mut IpaHwRingStats_t)).ringFull)) as *const u32);
                                (*(rx_instance_ptr_local)).num_rx_ring_0_perc_with_pack = core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut ((stats).u).rtk)) as *mut ipa_uc_dbg_rtk_ring_stats)).wrapping_offset(((0 as i32)) as isize))).commStats)) as *mut IpaHwRingStats_t)).ringEmpty)) as *const u32);
                                (*(rx_instance_ptr_local)).num_rx_ring_above_75_perc_pack = core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut ((stats).u).rtk)) as *mut ipa_uc_dbg_rtk_ring_stats)).wrapping_offset(((0 as i32)) as isize))).commStats)) as *mut IpaHwRingStats_t)).ringUsageHigh)) as *const u32);
                                (*(rx_instance_ptr_local)).num_rx_ring_above_25_perc_pack = core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut ((stats).u).rtk)) as *mut ipa_uc_dbg_rtk_ring_stats)).wrapping_offset(((0 as i32)) as isize))).commStats)) as *mut IpaHwRingStats_t)).ringUsageLow)) as *const u32);
                                (*(rx_instance_ptr_local)).num_rx_ring_stats_polled = core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut ((stats).u).rtk)) as *mut ipa_uc_dbg_rtk_ring_stats)).wrapping_offset(((0 as i32)) as isize))).commStats)) as *mut IpaHwRingStats_t)).RingUtilCount)) as *const u32);
                                (*(rx_instance_ptr_local)).num_rx_drop_stats = (0 as u32);
                                ipa_lnx_calculate_gsi_ring_summay((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_gsi_tx_debug_stats), rx_instance_ptr_local, client_type);
                                (*(rx_instance_ptr_local)).gsi_debug1 = (0 as u32);
                                (*(rx_instance_ptr_local)).gsi_debug2 = (0 as u32);
                                (*(rx_instance_ptr_local)).gsi_debug3 = (0 as u32);
                                (*(rx_instance_ptr_local)).gsi_debug4 = (0 as u32);
                            } else {
                                { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d Eth rx client type not found\0".as_ptr()) as *const u8), ((b"ipa_get_eth_inst_stats\0".as_ptr()) as *const u8), (1057 as i32)) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d Eth rx client type not found\0".as_ptr()) as *const u8), ((b"ipa_get_eth_inst_stats\0".as_ptr()) as *const u8), (1057 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d Eth rx client type not found\0".as_ptr()) as *const u8), ((b"ipa_get_eth_inst_stats\0".as_ptr()) as *const u8), (1057 as i32));
                                    }
                                }
                            }
                        }
                    }
                }
                pipe_info_ptr = ((((((((((instance_ptr) as u64)).wrapping_add((24u64)))).wrapping_add((((56u64)).wrapping_mul(((((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).eth_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_tx_instances) as u64)))))).wrapping_add((((48u64)).wrapping_mul(((((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).eth_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_rx_instances) as u64)))))) as *mut ipa_lnx_pipe_info);
                {
                    j = (0 as i32);
                    let mut __kf_first_5: bool = true;
                    '__kf_loop_5: loop {
                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < ((*(instance_ptr)).num_pipes))) { break '__kf_loop_5; }
                        pipe_info_ptr_local = ((((((pipe_info_ptr) as u64)).wrapping_add(((((j) as u64)).wrapping_mul((120u64)))))) as *mut ipa_lnx_pipe_info);
                        ep_idx = ipa_get_ep_mapping((*((((&raw mut ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).eth_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).pipes_client_type)) as *mut u32)).wrapping_offset((j) as isize)));
                        if ((ep_idx) == (((1 as i32)).wrapping_neg())) {
                            kfree(((eth_stats) as *const core::ffi::c_void));
                            return ((14 as i32)).wrapping_neg();
                        }
                        (*(pipe_info_ptr_local)).pipe_num = ((ep_idx) as u32);
                        ipa_get_gsi_pipe_info(pipe_info_ptr_local, (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ep_idx) as isize))) as *mut ipa3_ep_context));
                    }
                }
                instance_ptr = ((((((pipe_info_ptr) as u64)).wrapping_add((((120u64)).wrapping_mul((((*(instance_ptr)).num_pipes) as u64)))))) as *mut eth_instance_info);
            }
        }
    } // label: success
    if (copy_to_user(((arg) as *mut core::ffi::c_void), ((((eth_stats) as *mut u8)) as *const core::ffi::c_void), ((alloc_size) as u64))) != 0 {
        {
            { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d copy to user failed\0".as_ptr()) as *const u8), ((b"ipa_get_eth_inst_stats\0".as_ptr()) as *const u8), (1094 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d copy to user failed\0".as_ptr()) as *const u8), ((b"ipa_get_eth_inst_stats\0".as_ptr()) as *const u8), (1094 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d copy to user failed\0".as_ptr()) as *const u8), ((b"ipa_get_eth_inst_stats\0".as_ptr()) as *const u8), (1094 as i32));
                }
            }
        }
        kfree(((eth_stats) as *const core::ffi::c_void));
        return ((14 as i32)).wrapping_neg();
    }
    kfree(((eth_stats) as *const core::ffi::c_void));
    return (0 as i32);
    0 as i32
}

// source line 1103
unsafe extern "C" fn ipa_get_usb_inst_stats(mut arg: u64) -> i32 {
    let mut usb_stats: *mut ipa_lnx_usb_inst_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_usb_inst_stats);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut alloc_size: i32 = 0 as i32;
    let mut ep_idx: i32 = 0 as i32;
    let mut client_type: i32 = 0 as i32;
    let mut pipe_info_ptr: *mut ipa_lnx_pipe_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_pipe_info);
    let mut tx_instance_ptr: *mut ipa_lnx_gsi_tx_debug_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_gsi_tx_debug_stats);
    let mut rx_instance_ptr: *mut ipa_lnx_gsi_rx_debug_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_gsi_rx_debug_stats);
    let mut pipe_info_ptr_local: *mut ipa_lnx_pipe_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_pipe_info);
    let mut tx_instance_ptr_local: *mut ipa_lnx_gsi_tx_debug_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_gsi_tx_debug_stats);
    let mut rx_instance_ptr_local: *mut ipa_lnx_gsi_rx_debug_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_gsi_rx_debug_stats);
    let mut instance_ptr: *mut usb_instance_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut usb_instance_info);
    let mut stats: ipa_uc_dbg_ring_stats = core::mem::zeroed::<ipa_uc_dbg_ring_stats>();
    '__lbl_success: {
        pipe_info_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_pipe_info);
        tx_instance_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_gsi_tx_debug_stats);
        rx_instance_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_gsi_rx_debug_stats);
        pipe_info_ptr_local = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_pipe_info);
        tx_instance_ptr_local = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_gsi_tx_debug_stats);
        rx_instance_ptr_local = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_gsi_rx_debug_stats);
        instance_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut usb_instance_info);
        if (!(((((ipa_lnx_agent_ctx).log_type_mask) & ((((16 as i32)) as u32)))) != 0)) {
            {
                { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d Log type USB mask not set\n\0".as_ptr()) as *const u8), ((b"ipa_get_usb_inst_stats\0".as_ptr()) as *const u8), (1120 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d Log type USB mask not set\n\0".as_ptr()) as *const u8), ((b"ipa_get_usb_inst_stats\0".as_ptr()) as *const u8), (1120 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d Log type USB mask not set\n\0".as_ptr()) as *const u8), ((b"ipa_get_usb_inst_stats\0".as_ptr()) as *const u8), (1120 as i32));
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        alloc_size = (((((8u64)).wrapping_add(((((((ipa_lnx_agent_ctx).alloc_info).num_usb_instances) as u64)).wrapping_mul((24u64)))))) as i32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (((ipa_lnx_agent_ctx).alloc_info).num_usb_instances))) { break '__kf_loop_1; }
                alloc_size = ((((((((((alloc_size) as u64)).wrapping_add(((((((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).usb_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_tx_instances) as u64)).wrapping_mul((56u64)))))).wrapping_add(((((((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).usb_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_rx_instances) as u64)).wrapping_mul((48u64)))))).wrapping_add(((((((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).usb_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_pipes) as u64)).wrapping_mul((120u64)))))) as i32);
            }
        }
        usb_stats = ((memdup_user(((arg) as *const core::ffi::c_void), ((alloc_size) as u64))) as *mut ipa_lnx_usb_inst_stats);
        if __kforge_is_err(((usb_stats) as *const core::ffi::c_void)) {
            {
                { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d copy from user failed\0".as_ptr()) as *const u8), ((b"ipa_get_usb_inst_stats\0".as_ptr()) as *const u8), (1140 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d copy from user failed\0".as_ptr()) as *const u8), ((b"ipa_get_usb_inst_stats\0".as_ptr()) as *const u8), (1140 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d copy from user failed\0".as_ptr()) as *const u8), ((b"ipa_get_usb_inst_stats\0".as_ptr()) as *const u8), (1140 as i32));
                    }
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        (*(usb_stats)).num_usb_instance = ((ipa_lnx_agent_ctx).alloc_info).num_usb_instances;
        if (!((((ipa_lnx_agent_ctx).alloc_info).num_usb_instances) != 0)) {
            break '__lbl_success;
        }
        instance_ptr = (((((((&raw mut (*(usb_stats)).instance_info)) as *mut usb_instance_info)).wrapping_offset(((0 as i32)) as isize))) as *mut usb_instance_info);
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(usb_stats)).num_usb_instance))) { break '__kf_loop_2; }
                (*(instance_ptr)).instance_id = ((i) as u32);
                (*(instance_ptr)).usb_mode = (*((((&raw mut (ipa_lnx_agent_ctx).usb_teth_prot)) as *mut u32)).wrapping_offset((i) as isize));
                (*(instance_ptr)).pm_bandwidth = ((ipa_pm_get_pm_clnt_throughput((*((((&raw mut ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).usb_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).tx_inst_client_type)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) as u32);
                (*(instance_ptr)).num_pipes = ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).usb_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_pipes;
                ((*(instance_ptr)).gsi_debug_stats).num_tx_instances = ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).usb_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_tx_instances;
                ((*(instance_ptr)).gsi_debug_stats).num_rx_instances = ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).usb_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_rx_instances;
                if (ipa3_get_usb_gsi_stats((((&raw mut (stats))) as *mut ipa_uc_dbg_ring_stats))) != 0 {
                    instance_ptr = ((((((((((((instance_ptr) as u64)).wrapping_add((24u64)))).wrapping_add(((((((*(instance_ptr)).gsi_debug_stats).num_tx_instances) as u64)).wrapping_mul((56u64)))))).wrapping_add(((((((*(instance_ptr)).gsi_debug_stats).num_rx_instances) as u64)).wrapping_mul((48u64)))))).wrapping_add((((((*(instance_ptr)).num_pipes) as u64)).wrapping_mul((120u64)))))) as *mut usb_instance_info);
                    continue '__kf_loop_2;
                }
                tx_instance_ptr = ((((((instance_ptr) as u64)).wrapping_add((24u64)))) as *mut ipa_lnx_gsi_tx_debug_stats);
                {
                    j = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < (((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).usb_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_tx_instances))) { break '__kf_loop_3; }
                        tx_instance_ptr_local = ((((((tx_instance_ptr) as u64)).wrapping_add(((((j) as u64)).wrapping_mul((56u64)))))) as *mut ipa_lnx_gsi_tx_debug_stats);
                        client_type = (((*((((&raw mut ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).usb_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).tx_inst_client_type)) as *mut u32)).wrapping_offset((j) as isize))) as i32);
                        (*(tx_instance_ptr_local)).tx_client = ((client_type) as u32);
                        (*(tx_instance_ptr_local)).num_tx_ring_100_perc_with_cred = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((((1 as i32)).wrapping_add(j))) as isize))).ringFull)) as *const u32);
                        (*(tx_instance_ptr_local)).num_tx_ring_0_perc_with_cred = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((((1 as i32)).wrapping_add(j))) as isize))).ringEmpty)) as *const u32);
                        (*(tx_instance_ptr_local)).num_tx_ring_above_75_perc_cred = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((((1 as i32)).wrapping_add(j))) as isize))).ringUsageHigh)) as *const u32);
                        (*(tx_instance_ptr_local)).num_tx_ring_above_25_perc_cred = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((((1 as i32)).wrapping_add(j))) as isize))).ringUsageLow)) as *const u32);
                        (*(tx_instance_ptr_local)).num_tx_ring_stats_polled = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((((1 as i32)).wrapping_add(j))) as isize))).RingUtilCount)) as *const u32);
                        ipa_lnx_calculate_gsi_ring_summay(tx_instance_ptr_local, (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_gsi_rx_debug_stats), client_type);
                        (*(tx_instance_ptr_local)).num_tx_oob = (0 as u32);
                        (*(tx_instance_ptr_local)).num_tx_oob_time = (0 as u32);
                        (*(tx_instance_ptr_local)).gsi_debug1 = (0 as u32);
                        (*(tx_instance_ptr_local)).gsi_debug2 = (0 as u32);
                        (*(tx_instance_ptr_local)).gsi_debug3 = (0 as u32);
                        (*(tx_instance_ptr_local)).gsi_debug4 = (0 as u32);
                    }
                }
                rx_instance_ptr = ((((((((instance_ptr) as u64)).wrapping_add((24u64)))).wrapping_add((((56u64)).wrapping_mul(((((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).usb_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_tx_instances) as u64)))))) as *mut ipa_lnx_gsi_rx_debug_stats);
                {
                    j = (0 as i32);
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < (((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).usb_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_rx_instances))) { break '__kf_loop_4; }
                        rx_instance_ptr_local = ((((((rx_instance_ptr) as u64)).wrapping_add(((((j) as u64)).wrapping_mul((48u64)))))) as *mut ipa_lnx_gsi_rx_debug_stats);
                        client_type = (((*((((&raw mut ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).usb_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).rx_inst_client_type)) as *mut u32)).wrapping_offset((j) as isize))) as i32);
                        (*(rx_instance_ptr_local)).rx_client = ((client_type) as u32);
                        (*(rx_instance_ptr_local)).num_rx_ring_100_perc_with_pack = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset((j) as isize))).ringFull)) as *const u32);
                        (*(rx_instance_ptr_local)).num_rx_ring_0_perc_with_pack = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset((j) as isize))).ringEmpty)) as *const u32);
                        (*(rx_instance_ptr_local)).num_rx_ring_above_75_perc_pack = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset((j) as isize))).ringUsageHigh)) as *const u32);
                        (*(rx_instance_ptr_local)).num_rx_ring_above_25_perc_pack = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset((j) as isize))).ringUsageLow)) as *const u32);
                        (*(rx_instance_ptr_local)).num_rx_ring_stats_polled = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset((j) as isize))).RingUtilCount)) as *const u32);
                        (*(rx_instance_ptr_local)).num_rx_drop_stats = (0 as u32);
                        ipa_lnx_calculate_gsi_ring_summay((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_gsi_tx_debug_stats), rx_instance_ptr_local, client_type);
                        (*(rx_instance_ptr_local)).gsi_debug1 = (0 as u32);
                        (*(rx_instance_ptr_local)).gsi_debug2 = (0 as u32);
                        (*(rx_instance_ptr_local)).gsi_debug3 = (0 as u32);
                        (*(rx_instance_ptr_local)).gsi_debug4 = (0 as u32);
                    }
                }
                pipe_info_ptr = ((((((((((instance_ptr) as u64)).wrapping_add((24u64)))).wrapping_add((((56u64)).wrapping_mul(((((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).usb_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_tx_instances) as u64)))))).wrapping_add((((48u64)).wrapping_mul(((((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).usb_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_rx_instances) as u64)))))) as *mut ipa_lnx_pipe_info);
                {
                    j = (0 as i32);
                    let mut __kf_first_5: bool = true;
                    '__kf_loop_5: loop {
                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < ((*(instance_ptr)).num_pipes))) { break '__kf_loop_5; }
                        pipe_info_ptr_local = ((((((pipe_info_ptr) as u64)).wrapping_add(((((j) as u64)).wrapping_mul((120u64)))))) as *mut ipa_lnx_pipe_info);
                        ep_idx = ipa_get_ep_mapping((*((((&raw mut ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).usb_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).pipes_client_type)) as *mut u32)).wrapping_offset((j) as isize)));
                        if ((ep_idx) == (((1 as i32)).wrapping_neg())) {
                            kfree(((usb_stats) as *const core::ffi::c_void));
                            return ((14 as i32)).wrapping_neg();
                        }
                        (*(pipe_info_ptr_local)).pipe_num = ((ep_idx) as u32);
                        ipa_get_gsi_pipe_info(pipe_info_ptr_local, (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ep_idx) as isize))) as *mut ipa3_ep_context));
                    }
                }
                instance_ptr = ((((((pipe_info_ptr) as u64)).wrapping_add((((120u64)).wrapping_mul((((*(instance_ptr)).num_pipes) as u64)))))) as *mut usb_instance_info);
            }
        }
    } // label: success
    if (copy_to_user(((arg) as *mut core::ffi::c_void), ((((usb_stats) as *mut u8)) as *const core::ffi::c_void), ((alloc_size) as u64))) != 0 {
        {
            { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d copy to user failed\0".as_ptr()) as *const u8), ((b"ipa_get_usb_inst_stats\0".as_ptr()) as *const u8), (1273 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d copy to user failed\0".as_ptr()) as *const u8), ((b"ipa_get_usb_inst_stats\0".as_ptr()) as *const u8), (1273 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d copy to user failed\0".as_ptr()) as *const u8), ((b"ipa_get_usb_inst_stats\0".as_ptr()) as *const u8), (1273 as i32));
                }
            }
        }
        kfree(((usb_stats) as *const core::ffi::c_void));
        return ((14 as i32)).wrapping_neg();
    }
    kfree(((usb_stats) as *const core::ffi::c_void));
    return (0 as i32);
    0 as i32
}

// source line 1464
unsafe extern "C" fn ipa_get_page_recycle_stats(mut arg: u64) -> i32 {
    let mut page_recycle_stats: *mut ipa_lnx_pipe_page_recycling_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_pipe_page_recycling_stats);
    let mut alloc_size: i32 = (((864u64)) as i32);
    page_recycle_stats = ((memdup_user(((arg) as *const core::ffi::c_void), ((alloc_size) as u64))) as *mut ipa_lnx_pipe_page_recycling_stats);
    if __kforge_is_err(((page_recycle_stats) as *const core::ffi::c_void)) {
        {
            { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d copy from user failed\0".as_ptr()) as *const u8), ((b"ipa_get_page_recycle_stats\0".as_ptr()) as *const u8), (1474 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d copy from user failed\0".as_ptr()) as *const u8), ((b"ipa_get_page_recycle_stats\0".as_ptr()) as *const u8), (1474 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d copy from user failed\0".as_ptr()) as *const u8), ((b"ipa_get_page_recycle_stats\0".as_ptr()) as *const u8), (1474 as i32));
                }
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ipa3_ctx)).recycle_stats_collection_lock)) as *mut mutex));
    memcpy(((page_recycle_stats) as *mut core::ffi::c_void), (((((&raw mut (*(ipa3_ctx)).recycle_stats)) as *mut ipa_lnx_pipe_page_recycling_stats)) as *const core::ffi::c_void), (864u64));
    memset((((((&raw mut (*(ipa3_ctx)).recycle_stats)) as *mut ipa_lnx_pipe_page_recycling_stats)) as *mut core::ffi::c_void), (0 as i32), (864u64));
    mutex_unlock((((&raw mut (*(ipa3_ctx)).recycle_stats_collection_lock)) as *mut mutex));
    if (copy_to_user(((arg) as *mut core::ffi::c_void), ((((page_recycle_stats) as *mut u8)) as *const core::ffi::c_void), ((alloc_size) as u64))) != 0 {
        {
            { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d copy to user failed\0".as_ptr()) as *const u8), ((b"ipa_get_page_recycle_stats\0".as_ptr()) as *const u8), (1491 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d copy to user failed\0".as_ptr()) as *const u8), ((b"ipa_get_page_recycle_stats\0".as_ptr()) as *const u8), (1491 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d copy to user failed\0".as_ptr()) as *const u8), ((b"ipa_get_page_recycle_stats\0".as_ptr()) as *const u8), (1491 as i32));
                }
            }
        }
        kfree(((page_recycle_stats) as *const core::ffi::c_void));
        return ((14 as i32)).wrapping_neg();
    }
    kfree(((page_recycle_stats) as *const core::ffi::c_void));
    return (0 as i32);
}

// source line 1500
unsafe extern "C" fn ipa_stats_get_alloc_info(mut arg: u64) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut j: i32 = 0 as i32;
    let mut k: i32 = 0 as i32;
    let mut holb_drop_stats_num_pipes: i32 = (0 as i32);
    let mut ipa_ep_idx_tx: i32 = 0 as i32;
    let mut ipa_ep_idx_rx: i32 = 0 as i32;
    let mut ipa_client_type: i32 = 0 as i32;
    let mut reg_idx: i32 = 0 as i32;
    let mut index: i32 = 0 as i32;
    let mut eth_instance_id: i32 = 0 as i32;
    if (copy_from_user((((((&raw mut (ipa_lnx_agent_ctx))) as *mut ipa_lnx_stats_tlpd_ctx)) as *mut core::ffi::c_void), (({ (1 as i32);
((arg) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (556u64))) != 0 {
        memset((((((&raw mut (ipa_lnx_agent_ctx))) as *mut ipa_lnx_stats_tlpd_ctx)) as *mut core::ffi::c_void), (0 as i32), (556u64));
        {
            { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d copy from user failed\0".as_ptr()) as *const u8), ((b"ipa_stats_get_alloc_info\0".as_ptr()) as *const u8), (1514 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d copy from user failed\0".as_ptr()) as *const u8), ((b"ipa_stats_get_alloc_info\0".as_ptr()) as *const u8), (1514 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d copy from user failed\0".as_ptr()) as *const u8), ((b"ipa_stats_get_alloc_info\0".as_ptr()) as *const u8), (1514 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if ((((ipa_lnx_agent_ctx).log_type_mask) & ((((1 as i32)) as u32)))) != 0 {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((134 as i32)))) { break '__kf_loop_1; }
                let mut ep_idx: i32 = ipa_get_ep_mapping(((i) as u32));
                if ((((((ep_idx) == (((1 as i32)).wrapping_neg()))) || ((!(((((i) < ((134 as i32)))) && (((((i) & ((1 as i32)))) == ((1 as i32)))))))))) || (((((((((((((i) == ((62 as i32)))) || (((i) == ((64 as i32)))))) || (((i) == ((66 as i32)))))) || (((i) == ((68 as i32)))))) || (((i) == ((70 as i32)))))) || (((((((((((i) == ((63 as i32)))) || (((i) == ((65 as i32)))))) || (((i) == ((67 as i32)))))) || (((i) == ((69 as i32)))))) || (((i) == ((71 as i32))))))))) {
                    continue '__kf_loop_1;
                }
                reg_idx = ((ipahal_get_ep_reg_idx(((ep_idx) as u32))) as i32);
                if (!(((!((*(ipa3_ctx)).hw_stats).is_null()) && (((((*((((&raw mut (((*((*(ipa3_ctx)).hw_stats)).drop).init).enabled_bitmask)) as *mut u32)).wrapping_offset((reg_idx) as isize))) & (ipahal_get_ep_bit(((ep_idx) as u32))))) != 0)))) {
                    continue '__kf_loop_1;
                }
                { let __old = holb_drop_stats_num_pipes; let __nv = (__old).wrapping_add(1); holb_drop_stats_num_pipes = __nv; __old };
            }
        }
        ((ipa_lnx_agent_ctx).alloc_info).num_holb_drop_stats_clients = ((holb_drop_stats_num_pipes) as u32);
        ((ipa_lnx_agent_ctx).alloc_info).num_holb_mon_stats_clients = (((*(ipa3_ctx)).uc_ctx).holb_monitor).num_holb_clients;
    }
    if ((((ipa_lnx_agent_ctx).log_type_mask) & ((((2 as i32)) as u32)))) != 0 {
        ((ipa_lnx_agent_ctx).alloc_info).num_pm_clients = ipa3_get_max_num_pipes();
    }
    if ((((ipa_lnx_agent_ctx).log_type_mask) & ((((4 as i32)) as u32)))) != 0 {
        ipa_ep_idx_tx = ipa_get_ep_mapping((((13 as i32)) as u32));
        ipa_ep_idx_rx = ipa_get_ep_mapping((((12 as i32)) as u32));
        if ((((((((ipa_ep_idx_tx) == (((1 as i32)).wrapping_neg()))) || (((ipa_ep_idx_rx) == (((1 as i32)).wrapping_neg()))))) || ((!((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx_tx) as isize))).valid) != 0))))) || ((!((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx_rx) as isize))).valid) != 0)))) {
            ((ipa_lnx_agent_ctx).alloc_info).num_wlan_instances = (0 as u32);
        } else {
            ((ipa_lnx_agent_ctx).alloc_info).num_wlan_instances = (((1 as i32)) as u32);
            ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).wlan_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset(((0 as i32)) as isize))).num_pipes = (((2 as i32)) as u32);
            ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).wlan_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset(((0 as i32)) as isize))).num_tx_instances = (((1 as i32)) as u32);
            ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).wlan_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset(((0 as i32)) as isize))).num_rx_instances = (((1 as i32)) as u32);
            (*((((&raw mut ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).wlan_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset(((0 as i32)) as isize))).pipes_client_type)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((13 as i32)) as u32);
            (*((((&raw mut ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).wlan_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset(((0 as i32)) as isize))).pipes_client_type)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((12 as i32)) as u32);
            (*((((&raw mut ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).wlan_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset(((0 as i32)) as isize))).tx_inst_client_type)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((13 as i32)) as u32);
            (*((((&raw mut ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).wlan_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset(((0 as i32)) as isize))).rx_inst_client_type)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((12 as i32)) as u32);
            if ((((ipa_wdi_is_tx1_used()) as i32)) == ((1 as i32))) {
                { let __lp = ((&raw mut ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).wlan_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset(((0 as i32)) as isize))).num_tx_instances)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                { let __lp = ((&raw mut ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).wlan_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset(((0 as i32)) as isize))).num_pipes)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                (*((((&raw mut ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).wlan_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset(((0 as i32)) as isize))).pipes_client_type)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((119 as i32)) as u32);
                (*((((&raw mut ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).wlan_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset(((0 as i32)) as isize))).tx_inst_client_type)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((119 as i32)) as u32);
            }
        }
    }
    if ((((ipa_lnx_agent_ctx).log_type_mask) & ((((8 as i32)) as u32)))) != 0 {
        ((ipa_lnx_agent_ctx).alloc_info).num_eth_instances = (0 as u32);
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((2 as i32)))) { break '__kf_loop_2; }
                ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).eth_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_pipes = (0 as u32);
                ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).eth_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_pipes = (0 as u32);
                ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).eth_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_tx_instances = (0 as u32);
                ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).eth_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((i) as isize))).num_rx_instances = (0 as u32);
                k = (0 as i32);
                {
                    j = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) < ((6 as i32)))) && (((k) < ((3 as i32)))))) { break '__kf_loop_3; }
                        if (((((ipa_eth_client_exist(((j) as u32), i)) as i32)) != 0) && (((((ipa_lnx_agent_ctx).alloc_info).num_eth_instances) < ((((2 as i32)) as u32))))) {
                            eth_instance_id = ((((ipa_lnx_agent_ctx).alloc_info).num_eth_instances) as i32);
                            ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).eth_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((eth_instance_id) as isize))).num_pipes = ((((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).eth_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((eth_instance_id) as isize))).num_pipes).wrapping_add((((2 as i32)) as u32)));
                            { let __lp = ((&raw mut ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).eth_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((eth_instance_id) as isize))).num_tx_instances)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            { let __lp = ((&raw mut ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).eth_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((eth_instance_id) as isize))).num_rx_instances)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            (*((((&raw mut ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).eth_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((eth_instance_id) as isize))).tx_inst_client_type)) as *mut u32)).wrapping_offset((k) as isize)) = ((j) as u32);
                            ipa_client_type = ((ipa_eth_get_ipa_client_type_from_eth_type(((j) as u32), (0 as u32))) as i32);
                            if ((ipa_client_type) >= ((134 as i32))) {
                                { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d Eth tx client type not found\0".as_ptr()) as *const u8), ((b"ipa_stats_get_alloc_info\0".as_ptr()) as *const u8), (1608 as i32)) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d Eth tx client type not found\0".as_ptr()) as *const u8), ((b"ipa_stats_get_alloc_info\0".as_ptr()) as *const u8), (1608 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d Eth tx client type not found\0".as_ptr()) as *const u8), ((b"ipa_stats_get_alloc_info\0".as_ptr()) as *const u8), (1608 as i32));
                                    }
                                }
                            }
                            (*((((&raw mut ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).eth_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((eth_instance_id) as isize))).pipes_client_type)) as *mut u32)).wrapping_offset((((k).wrapping_mul((2 as i32)))) as isize)) = ((ipa_client_type) as u32);
                            ipa_client_type = ((ipa_eth_get_ipa_client_type_from_eth_type(((j) as u32), (((1 as i32)) as u32))) as i32);
                            if ((ipa_client_type) >= ((134 as i32))) {
                                { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d Eth rx client type not found\0".as_ptr()) as *const u8), ((b"ipa_stats_get_alloc_info\0".as_ptr()) as *const u8), (1620 as i32)) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d Eth rx client type not found\0".as_ptr()) as *const u8), ((b"ipa_stats_get_alloc_info\0".as_ptr()) as *const u8), (1620 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d Eth rx client type not found\0".as_ptr()) as *const u8), ((b"ipa_stats_get_alloc_info\0".as_ptr()) as *const u8), (1620 as i32));
                                    }
                                }
                            }
                            (*((((&raw mut ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).eth_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((eth_instance_id) as isize))).pipes_client_type)) as *mut u32)).wrapping_offset((((((k).wrapping_mul((2 as i32)))).wrapping_add((1 as i32)))) as isize)) = ((ipa_client_type) as u32);
                            { let __lp = ((&raw mut ((ipa_lnx_agent_ctx).alloc_info).num_eth_instances)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old };
                        }
                    }
                }
            }
        }
    }
    if ((((ipa_lnx_agent_ctx).log_type_mask) & ((((16 as i32)) as u32)))) != 0 {
        ((ipa_lnx_agent_ctx).alloc_info).num_usb_instances = (0 as u32);
        index = (0 as i32);
        {
            i = (0 as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) < ((7 as i32)))) && (((index) < ((2 as i32)))))) { break '__kf_loop_4; }
                if ipa_usb_is_teth_prot_connected(((i) as u32)) {
                    if ((index) == ((2 as i32))) {
                        {
                            { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d USB alloc info max size reached\n\0".as_ptr()) as *const u8), ((b"ipa_stats_get_alloc_info\0".as_ptr()) as *const u8), (1643 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d USB alloc info max size reached\n\0".as_ptr()) as *const u8), ((b"ipa_stats_get_alloc_info\0".as_ptr()) as *const u8), (1643 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d USB alloc info max size reached\n\0".as_ptr()) as *const u8), ((b"ipa_stats_get_alloc_info\0".as_ptr()) as *const u8), (1643 as i32));
                                }
                            }
                        }
                        break '__kf_loop_4;
                    }
                    (*((((&raw mut (ipa_lnx_agent_ctx).usb_teth_prot)) as *mut u32)).wrapping_offset((index) as isize)) = ((i) as u32);
                    if (((*((((&raw mut (ipa_lnx_agent_ctx).usb_teth_prot)) as *mut u32)).wrapping_offset((index) as isize))) == ((((5 as i32)) as u32))) {
                        ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).usb_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((index) as isize))).num_pipes = (((2 as i32)) as u32);
                        ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).usb_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((index) as isize))).num_tx_instances = (((1 as i32)) as u32);
                        ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).usb_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((index) as isize))).num_rx_instances = (((1 as i32)) as u32);
                        (*((((&raw mut ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).usb_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((index) as isize))).pipes_client_type)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((20 as i32)) as u32);
                        (*((((&raw mut ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).usb_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((index) as isize))).pipes_client_type)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((21 as i32)) as u32);
                        (*((((&raw mut ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).usb_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((index) as isize))).tx_inst_client_type)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((21 as i32)) as u32);
                        (*((((&raw mut ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).usb_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((index) as isize))).rx_inst_client_type)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((20 as i32)) as u32);
                    } else {
                        if (((*((((&raw mut (ipa_lnx_agent_ctx).usb_teth_prot)) as *mut u32)).wrapping_offset((index) as isize))) == ((((4 as i32)) as u32))) {
                            continue '__kf_loop_4;
                        } else {
                            ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).usb_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((index) as isize))).num_pipes = (((2 as i32)) as u32);
                            ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).usb_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((index) as isize))).num_tx_instances = (((1 as i32)) as u32);
                            ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).usb_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((index) as isize))).num_rx_instances = (((1 as i32)) as u32);
                            (*((((&raw mut ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).usb_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((index) as isize))).pipes_client_type)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((18 as i32)) as u32);
                            (*((((&raw mut ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).usb_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((index) as isize))).pipes_client_type)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((19 as i32)) as u32);
                            (*((((&raw mut ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).usb_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((index) as isize))).tx_inst_client_type)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((19 as i32)) as u32);
                            (*((((&raw mut ((*((((&raw mut ((ipa_lnx_agent_ctx).alloc_info).usb_inst_info)) as *mut ipa_lnx_each_inst_alloc_info)).wrapping_offset((index) as isize))).rx_inst_client_type)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((18 as i32)) as u32);
                        }
                    }
                    { let __lp = ((&raw mut ((ipa_lnx_agent_ctx).alloc_info).num_usb_instances)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
                }
            }
        }
    }
    if ((((ipa_lnx_agent_ctx).log_type_mask) & ((((32 as i32)) as u32)))) != 0 {
        ((ipa_lnx_agent_ctx).alloc_info).num_mhip_instances = (0 as u32);
    }
    if ((((ipa_lnx_agent_ctx).log_type_mask) & ((((64 as i32)) as u32)))) != 0 {
        ((ipa_lnx_agent_ctx).alloc_info).num_page_rec_interval = (((5 as i32)) as u32);
    }
    if (copy_to_user(((((arg) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (ipa_lnx_agent_ctx))) as *mut ipa_lnx_stats_tlpd_ctx)) as *const core::ffi::c_void), (556u64))) != 0 {
        {
            { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d copy to user failed\0".as_ptr()) as *const u8), ((b"ipa_stats_get_alloc_info\0".as_ptr()) as *const u8), (1735 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d copy to user failed\0".as_ptr()) as *const u8), ((b"ipa_stats_get_alloc_info\0".as_ptr()) as *const u8), (1735 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d copy to user failed\0".as_ptr()) as *const u8), ((b"ipa_stats_get_alloc_info\0".as_ptr()) as *const u8), (1735 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1741
unsafe extern "C" fn ipa_lnx_stats_ioctl(mut filp: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut retval: i32 = (0 as i32);
    let mut consolidated_stats: *mut ipa_lnx_consolidated_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_lnx_consolidated_stats);
    if ((((((cmd) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) != ((((114 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d IOC type mismatch %d\n\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1749 as i32), cmd) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d IOC type mismatch %d\n\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1749 as i32), cmd);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d IOC type mismatch %d\n\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1749 as i32), cmd);
                }
            }
        }
        return ((((25 as i32)).wrapping_neg()) as i64);
    }
    if (!(!(ipa3_ctx).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d IPA driver is not up, rejecting the ioctl\n\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1754 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d IPA driver is not up, rejecting the ioctl\n\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1754 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d IPA driver is not up, rejecting the ioctl\n\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1754 as i32));
                }
            }
        }
        return ((((1 as i32)).wrapping_neg()) as i64);
    }
    mutex_lock((((&raw mut (ipa_lnx_ctx_mutex))) as *mut mutex));
    match ((cmd) as i128) {
        3257692672 => '__kf_sw_1: {
            retval = ipa_stats_get_alloc_info(arg);
            if (retval) != 0 {
                { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d ipa get alloc info fail\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1763 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d ipa get alloc info fail\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1763 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d ipa get alloc info fail\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1763 as i32));
                    }
                }
            }
            break '__kf_sw_1;
        },
        3230167553 => '__kf_sw_1: {
            retval = ipa_get_generic_stats(arg);
            if (retval) != 0 {
                { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d ipa get generic stats fail\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1768 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d ipa get generic stats fail\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1768 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d ipa get generic stats fail\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1768 as i32));
                    }
                }
            }
            break '__kf_sw_1;
        },
        3222827522 => '__kf_sw_1: {
            retval = ipa_get_clock_stats(arg);
            if (retval) != 0 {
                { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d ipa get clock stats fail\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1773 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d ipa get clock stats fail\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1773 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d ipa get clock stats fail\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1773 as i32));
                    }
                }
            }
            break '__kf_sw_1;
        },
        3221778947 => '__kf_sw_1: {
            retval = ipa_get_wlan_inst_stats(arg);
            if (retval) != 0 {
                { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d ipa get wlan inst stats fail\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1778 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d ipa get wlan inst stats fail\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1778 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d ipa get wlan inst stats fail\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1778 as i32));
                    }
                }
            }
            break '__kf_sw_1;
        },
        3221778948 => '__kf_sw_1: {
            retval = ipa_get_eth_inst_stats(arg);
            if (retval) != 0 {
                { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d ipa get eth inst stats fail\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1783 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d ipa get eth inst stats fail\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1783 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d ipa get eth inst stats fail\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1783 as i32));
                    }
                }
            }
            break '__kf_sw_1;
        },
        3221778949 => '__kf_sw_1: {
            retval = ipa_get_usb_inst_stats(arg);
            if (retval) != 0 {
                { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d ipa get usb inst stats fail\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1788 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d ipa get usb inst stats fail\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1788 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d ipa get usb inst stats fail\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1788 as i32));
                    }
                }
            }
            break '__kf_sw_1;
        },
        3221778950 => '__kf_sw_1: {
            retval = (0 as i32);
            break '__kf_sw_1;
        },
        3221516807 => '__kf_sw_1: {
            consolidated_stats = ((memdup_user(((arg) as *const core::ffi::c_void), (64u64))) as *mut ipa_lnx_consolidated_stats);
            if __kforge_is_err(((consolidated_stats) as *const core::ffi::c_void)) {
                {
                    { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d copy from user failed\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1803 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d copy from user failed\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1803 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d copy from user failed\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1803 as i32));
                        }
                    }
                }
                mutex_unlock((((&raw mut (ipa_lnx_ctx_mutex))) as *mut mutex));
                return ((((12 as i32)).wrapping_neg()) as i64);
            }
            if ((((*(consolidated_stats)).log_type_mask) & ((((1 as i32)) as u64)))) != 0 {
                retval = ipa_get_generic_stats((((*(consolidated_stats)).generic_stats) as u64));
                if (retval) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d ipa get generic stats fail\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1811 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d ipa get generic stats fail\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1811 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d ipa get generic stats fail\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1811 as i32));
                            }
                        }
                    }
                    break '__kf_sw_1;
                }
            }
            if ((((*(consolidated_stats)).log_type_mask) & ((((2 as i32)) as u64)))) != 0 {
                retval = ipa_get_clock_stats((((*(consolidated_stats)).clock_stats) as u64));
                if (retval) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d ipa get clock stats fail\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1818 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d ipa get clock stats fail\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1818 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d ipa get clock stats fail\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1818 as i32));
                            }
                        }
                    }
                    break '__kf_sw_1;
                }
            }
            if ((((*(consolidated_stats)).log_type_mask) & ((((4 as i32)) as u64)))) != 0 {
                retval = ipa_get_wlan_inst_stats((((*(consolidated_stats)).wlan_stats) as u64));
                if (retval) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d ipa get wlan inst stats fail\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1825 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d ipa get wlan inst stats fail\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1825 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d ipa get wlan inst stats fail\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1825 as i32));
                            }
                        }
                    }
                    break '__kf_sw_1;
                }
            }
            if ((((*(consolidated_stats)).log_type_mask) & ((((8 as i32)) as u64)))) != 0 {
                retval = ipa_get_eth_inst_stats((((*(consolidated_stats)).eth_stats) as u64));
                if (retval) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d ipa get eth inst stats fail\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1832 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d ipa get eth inst stats fail\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1832 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d ipa get eth inst stats fail\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1832 as i32));
                            }
                        }
                    }
                    break '__kf_sw_1;
                }
            }
            if ((((*(consolidated_stats)).log_type_mask) & ((((16 as i32)) as u64)))) != 0 {
                retval = ipa_get_usb_inst_stats((((*(consolidated_stats)).usb_stats) as u64));
                if (retval) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d ipa get usb inst stats fail\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1839 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d ipa get usb inst stats fail\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1839 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d ipa get usb inst stats fail\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1839 as i32));
                            }
                        }
                    }
                    break '__kf_sw_1;
                }
            }
            if ((((*(consolidated_stats)).log_type_mask) & ((((32 as i32)) as u64)))) != 0 {
            }
            if ((((*(consolidated_stats)).log_type_mask) & ((((64 as i32)) as u64)))) != 0 {
                retval = ipa_get_page_recycle_stats((((*(consolidated_stats)).recycle_stats) as u64));
                if (retval) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d ipa get page recycle stats fail\n\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1855 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d ipa get page recycle stats fail\n\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1855 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d ipa get page recycle stats fail\n\0".as_ptr()) as *const u8), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8), (1855 as i32));
                            }
                        }
                    }
                    break '__kf_sw_1;
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            retval = ((25 as i32)).wrapping_neg();
        },
    }
    mutex_unlock((((&raw mut (ipa_lnx_ctx_mutex))) as *mut mutex));
    return ((retval) as i64);
}

// source line 1874
unsafe extern "C" fn ipa_tlpd_stats_ioctl_init() -> i32 {
    let mut ipa_lnx_stats_ioctl_major: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    '__lbl_dev_alloc_err: {
        '__lbl_class_err: {
            '__lbl_device_err: {
                '__lbl_cdev_add_err: {
                    ipa_lnx_stats_ioctl_major = (0 as u32);
                    device = ((ipa_lnx_stats_ioctl_major) << (((20 as i32)) as u32));
                    ret = alloc_chrdev_region((((&raw mut (device))) as *mut u32), (0 as u32), dev_num, ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8));
                    if (ret) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d :device_alloc err.\n\0".as_ptr()) as *const u8), ((b"ipa_tlpd_stats_ioctl_init\0".as_ptr()) as *const u8), (1884 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d :device_alloc err.\n\0".as_ptr()) as *const u8), ((b"ipa_tlpd_stats_ioctl_init\0".as_ptr()) as *const u8), (1884 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d :device_alloc err.\n\0".as_ptr()) as *const u8), ((b"ipa_tlpd_stats_ioctl_init\0".as_ptr()) as *const u8), (1884 as i32));
                                }
                            }
                        }
                        break '__lbl_dev_alloc_err;
                    }
                    ipa_lnx_stats_ioctl_major = ((device) >> (((20 as i32)) as u32));
                    class = class_create(((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8));
                    if __kforge_is_err(((class) as *const core::ffi::c_void)) {
                        {
                            { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d :class_create err.\n\0".as_ptr()) as *const u8), ((b"ipa_tlpd_stats_ioctl_init\0".as_ptr()) as *const u8), (1892 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d :class_create err.\n\0".as_ptr()) as *const u8), ((b"ipa_tlpd_stats_ioctl_init\0".as_ptr()) as *const u8), (1892 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d :class_create err.\n\0".as_ptr()) as *const u8), ((b"ipa_tlpd_stats_ioctl_init\0".as_ptr()) as *const u8), (1892 as i32));
                                }
                            }
                        }
                        break '__lbl_class_err;
                    }
                    dev = device_create(((class) as *const class), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device), device, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *const u8));
                    if __kforge_is_err(((dev) as *const core::ffi::c_void)) {
                        {
                            { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d :device_create err.\n\0".as_ptr()) as *const u8), ((b"ipa_tlpd_stats_ioctl_init\0".as_ptr()) as *const u8), (1899 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d :device_create err.\n\0".as_ptr()) as *const u8), ((b"ipa_tlpd_stats_ioctl_init\0".as_ptr()) as *const u8), (1899 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d :device_create err.\n\0".as_ptr()) as *const u8), ((b"ipa_tlpd_stats_ioctl_init\0".as_ptr()) as *const u8), (1899 as i32));
                                }
                            }
                        }
                        break '__lbl_device_err;
                    }
                    cdev_init((((&raw mut (ipa_lnx_stats_ioctl_cdev))) as *mut cdev), (((&raw const (ipa_stats_fops))) as *const file_operations));
                    ret = cdev_add((((&raw mut (ipa_lnx_stats_ioctl_cdev))) as *mut cdev), device, dev_num);
                    if (ret) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d :cdev_add err.\n\0".as_ptr()) as *const u8), ((b"ipa_tlpd_stats_ioctl_init\0".as_ptr()) as *const u8), (1906 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d :cdev_add err.\n\0".as_ptr()) as *const u8), ((b"ipa_tlpd_stats_ioctl_init\0".as_ptr()) as *const u8), (1906 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d :cdev_add err.\n\0".as_ptr()) as *const u8), ((b"ipa_tlpd_stats_ioctl_init\0".as_ptr()) as *const u8), (1906 as i32));
                                }
                            }
                        }
                        break '__lbl_cdev_add_err;
                    }
                    {
                        { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d IPA %s major(%d) initial ok :>>>>\n\0".as_ptr()) as *const u8), ((b"ipa_tlpd_stats_ioctl_init\0".as_ptr()) as *const u8), (1911 as i32), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *mut u8), ipa_lnx_stats_ioctl_major) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d IPA %s major(%d) initial ok :>>>>\n\0".as_ptr()) as *const u8), ((b"ipa_tlpd_stats_ioctl_init\0".as_ptr()) as *const u8), (1911 as i32), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *mut u8), ipa_lnx_stats_ioctl_major);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d IPA %s major(%d) initial ok :>>>>\n\0".as_ptr()) as *const u8), ((b"ipa_tlpd_stats_ioctl_init\0".as_ptr()) as *const u8), (1911 as i32), ((b"ipa_lnx_stats_ioctl\0".as_ptr()) as *mut u8), ipa_lnx_stats_ioctl_major);
                            }
                        }
                    }
                    return (0 as i32);
                } // label: cdev_add_err
                device_destroy(((class) as *const class), device);
            } // label: device_err
            class_destroy(((class) as *const class));
        } // label: class_err
        unregister_chrdev_region(device, dev_num);
    } // label: dev_alloc_err
    return ((19 as i32)).wrapping_neg();
    0 as i32
}

// source line 1924
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_tlpd_stats_init() -> i32 {
    let mut ret: i32 = ipa_tlpd_stats_ioctl_init();
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d IPA_LNX_STATS_IOCTL init failure = %d\n\0".as_ptr()) as *const u8), ((b"ipa_tlpd_stats_init\0".as_ptr()) as *const u8), (1930 as i32), ret) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d IPA_LNX_STATS_IOCTL init failure = %d\n\0".as_ptr()) as *const u8), ((b"ipa_tlpd_stats_init\0".as_ptr()) as *const u8), (1930 as i32), ret);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d IPA_LNX_STATS_IOCTL init failure = %d\n\0".as_ptr()) as *const u8), ((b"ipa_tlpd_stats_init\0".as_ptr()) as *const u8), (1930 as i32), ret);
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (poll_pack_and_cred_info))) as *mut [ipa_gsi_ring_prev_poll_info; 134])) as *mut core::ffi::c_void), (0 as i32), (2680u64));
    memset((((((&raw mut (ipa_lnx_agent_ctx))) as *mut ipa_lnx_stats_tlpd_ctx)) as *mut core::ffi::c_void), (0 as i32), (556u64));
    {
        { {
}
_printk(((b"\x013ipa-lnx-stats %s:%d IPA_LNX_STATS_IOCTL init success\n\0".as_ptr()) as *const u8), ((b"ipa_tlpd_stats_init\0".as_ptr()) as *const u8), (1935 as i32)) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-lnx-stats %s:%d IPA_LNX_STATS_IOCTL init success\n\0".as_ptr()) as *const u8), ((b"ipa_tlpd_stats_init\0".as_ptr()) as *const u8), (1935 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-lnx-stats %s:%d IPA_LNX_STATS_IOCTL init success\n\0".as_ptr()) as *const u8), ((b"ipa_tlpd_stats_init\0".as_ptr()) as *const u8), (1935 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 1941
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_update_usb_per_stats(mut stats_type: u32, mut data: u32) -> i32 {
    let mut peripheral_stats: *mut ipa_peripheral_stats = (((*(ipa3_ctx)).per_stats_smem_va) as *mut ipa_peripheral_stats);
    if (((*(ipa3_ctx)).platform_type) == ((0 as u32))) {
        ((*(peripheral_stats)).mdm).usb_enum_value = (0 as u32);
        ((*(peripheral_stats)).mdm).usb_prot_enum_value = (0 as u32);
        ((*(peripheral_stats)).mdm).usb_max_speed_val = (0 as u32);
        ((*(peripheral_stats)).mdm).usb_pipo_val = (0 as u32);
    } else {
        if (((*(ipa3_ctx)).platform_type) == ((((1 as i32)) as u32))) {
            ((*(peripheral_stats)).msm).usb_enum_value = (0 as u32);
            ((*(peripheral_stats)).msm).usb_prot_enum_value = (0 as u32);
            ((*(peripheral_stats)).msm).usb_max_speed_val = (0 as u32);
            ((*(peripheral_stats)).msm).usb_pipo_val = (0 as u32);
        }
    }
    return (0 as i32);
}

// source line 1958
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_update_pcie_per_stats(mut stats_type: u32, mut data: u32) -> i32 {
    let mut peripheral_stats: *mut ipa_peripheral_stats = (((*(ipa3_ctx)).per_stats_smem_va) as *mut ipa_peripheral_stats);
    if (((*(ipa3_ctx)).platform_type) == ((0 as u32))) {
        ((*(peripheral_stats)).mdm).pcie_gen_type_val = (0 as u32);
        ((*(peripheral_stats)).mdm).pcie_width_type_val = (0 as u32);
        ((*(peripheral_stats)).mdm).pcie_max_speed_val = (0 as u32);
        ((*(peripheral_stats)).mdm).pcie_num_lpm_trans_d3 = (0 as u16);
        ((*(peripheral_stats)).mdm).pcie_num_lpm_trans_m1 = (0 as u16);
        ((*(peripheral_stats)).mdm).pcie_num_lpm_trans_m2 = (0 as u16);
        ((*(peripheral_stats)).mdm).pcie_num_lpm_trans_m0 = (0 as u16);
    }
    return (0 as i32);
}

// source line 1973
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_update_wifi_per_stats(mut stats_type: u32, mut data: u32) -> i32 {
    let mut peripheral_stats: *mut ipa_peripheral_stats = (((*(ipa3_ctx)).per_stats_smem_va) as *mut ipa_peripheral_stats);
    if (((*(ipa3_ctx)).platform_type) == ((0 as u32))) {
        ((*(peripheral_stats)).mdm).wifi_enum_type_val = (0 as u32);
        ((*(peripheral_stats)).mdm).wifi_max_speed_val = (0 as u32);
        ((*(peripheral_stats)).mdm).wifi_dual_band_enabled_val = (0 as u32);
    } else {
        if (((*(ipa3_ctx)).platform_type) == ((((1 as i32)) as u32))) {
            ((*(peripheral_stats)).msm).wifi_enum_type_val = (0 as u32);
            ((*(peripheral_stats)).msm).wifi_max_speed_val = (0 as u32);
            ((*(peripheral_stats)).msm).wifi_dual_band_enabled_val = (0 as u32);
        }
    }
    return (0 as i32);
}

// source line 1988
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_update_eth_per_stats(mut stats_type: u32, mut data: u32) -> i32 {
    let mut peripheral_stats: *mut ipa_peripheral_stats = (((*(ipa3_ctx)).per_stats_smem_va) as *mut ipa_peripheral_stats);
    if (((*(ipa3_ctx)).platform_type) == ((0 as u32))) {
        ((*(peripheral_stats)).mdm).eth_client_val = (0 as u32);
        ((*(peripheral_stats)).mdm).eth_max_speed_val = (0 as u32);
    }
    return (0 as i32);
}

// source line 1998
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_update_apps_per_stats(mut stats_type: u32, mut data: u32) -> i32 {
    let mut peripheral_stats: *mut ipa_peripheral_stats = (((*(ipa3_ctx)).per_stats_smem_va) as *mut ipa_peripheral_stats);
    if (((*(ipa3_ctx)).platform_type) == ((0 as u32))) {
        ((*(peripheral_stats)).mdm).periph_val = (0 as u32);
        ((*(peripheral_stats)).mdm).periph_wwan_val = (0 as u32);
        ((*(peripheral_stats)).mdm).periph_type_val = (0 as u32);
    } else {
        if (((*(ipa3_ctx)).platform_type) == ((((1 as i32)) as u32))) {
            ((*(peripheral_stats)).msm).periph_val = (0 as u32);
            ((*(peripheral_stats)).msm).periph_wwan_val = (0 as u32);
            ((*(peripheral_stats)).msm).periph_type_val = (0 as u32);
        }
    }
    return (0 as i32);
}

// source line 2014
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_update_client_holb_per_stats(mut stats_type: u32, mut data: u32) -> i32 {
    let mut peripheral_stats: *mut ipa_peripheral_stats = (((*(ipa3_ctx)).per_stats_smem_va) as *mut ipa_peripheral_stats);
    if (((*(ipa3_ctx)).platform_type) == ((0 as u32))) {
        ((*(peripheral_stats)).mdm).wifi_holb_uc_stats_num_periph_bad = (0 as u16);
        ((*(peripheral_stats)).mdm).wifi_holb_uc_stats_num_periph_recovered = (0 as u16);
        ((*(peripheral_stats)).mdm).eth_holb_uc_stats_num_periph_bad = (0 as u16);
        ((*(peripheral_stats)).mdm).eth_holb_uc_stats_num_periph_recovered = (0 as u16);
        ((*(peripheral_stats)).mdm).usb_holb_uc_stats_num_periph_bad = (0 as u16);
        ((*(peripheral_stats)).mdm).usb_holb_uc_stats_num_periph_recovered = (0 as u16);
    } else {
        if (((*(ipa3_ctx)).platform_type) == ((((1 as i32)) as u32))) {
            ((*(peripheral_stats)).msm).wifi_holb_uc_stats_num_periph_bad = (0 as u16);
            ((*(peripheral_stats)).msm).wifi_holb_uc_stats_num_periph_recovered = (0 as u16);
            ((*(peripheral_stats)).msm).usb_holb_uc_stats_num_periph_bad = (0 as u16);
            ((*(peripheral_stats)).msm).usb_holb_uc_stats_num_periph_recovered = (0 as u16);
        }
    }
    return (0 as i32);
}

// source line 2036
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_update_dma_per_stats(mut stats_type: u32, mut data: u32) -> i32 {
    let mut peripheral_stats: *mut ipa_peripheral_stats = (((*(ipa3_ctx)).per_stats_smem_va) as *mut ipa_peripheral_stats);
    ((*(peripheral_stats)).mdm).ipa_dma_bytes_val = (0 as u32);
    return (0 as i32);
}

// source line 2043
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_peripheral_stats_init(mut peripheral_stats: *mut ipa_peripheral_stats) -> i32 {
    if (((*(ipa3_ctx)).platform_type) == ((0 as u32))) {
        ((*(peripheral_stats)).mdm).num_entries = (((20 as i32)) as u16);
        ((*(peripheral_stats)).mdm).periph_id = (0 as u16);
        ((*(peripheral_stats)).mdm).periph_len = (((4 as i32)) as u16);
        ((*(peripheral_stats)).mdm).periph_val = (0 as u32);
        ((*(peripheral_stats)).mdm).periph_wwan_id = (((1 as i32)) as u16);
        ((*(peripheral_stats)).mdm).periph_wwan_len = (((4 as i32)) as u16);
        ((*(peripheral_stats)).mdm).periph_wwan_val = (0 as u32);
        ((*(peripheral_stats)).mdm).periph_type_id = (((2 as i32)) as u16);
        ((*(peripheral_stats)).mdm).periph_type_len = (((4 as i32)) as u16);
        ((*(peripheral_stats)).mdm).periph_type_val = (0 as u32);
        ((*(peripheral_stats)).mdm).pcie_gen_type_id = (((3 as i32)) as u16);
        ((*(peripheral_stats)).mdm).pcie_gen_type_len = (((4 as i32)) as u16);
        ((*(peripheral_stats)).mdm).pcie_gen_type_val = (0 as u32);
        ((*(peripheral_stats)).mdm).pcie_width_type_id = (((4 as i32)) as u16);
        ((*(peripheral_stats)).mdm).pcie_width_type_len = (((4 as i32)) as u16);
        ((*(peripheral_stats)).mdm).pcie_width_type_val = (0 as u32);
        ((*(peripheral_stats)).mdm).pcie_max_speed_id = (((5 as i32)) as u16);
        ((*(peripheral_stats)).mdm).pcie_max_speed_len = (((4 as i32)) as u16);
        ((*(peripheral_stats)).mdm).pcie_max_speed_val = (0 as u32);
        ((*(peripheral_stats)).mdm).pcie_num_lpm_trans_id = (((6 as i32)) as u16);
        ((*(peripheral_stats)).mdm).pcie_num_lpm_trans_len = (((8 as i32)) as u16);
        ((*(peripheral_stats)).mdm).pcie_num_lpm_trans_d3 = (0 as u16);
        ((*(peripheral_stats)).mdm).pcie_num_lpm_trans_m1 = (0 as u16);
        ((*(peripheral_stats)).mdm).pcie_num_lpm_trans_m2 = (0 as u16);
        ((*(peripheral_stats)).mdm).pcie_num_lpm_trans_m0 = (0 as u16);
        ((*(peripheral_stats)).mdm).usb_enum_id = (((7 as i32)) as u16);
        ((*(peripheral_stats)).mdm).usb_enum_len = (((4 as i32)) as u16);
        ((*(peripheral_stats)).mdm).usb_enum_value = (0 as u32);
        ((*(peripheral_stats)).mdm).usb_prot_enum_id = (((8 as i32)) as u16);
        ((*(peripheral_stats)).mdm).usb_prot_enum_len = (((4 as i32)) as u16);
        ((*(peripheral_stats)).mdm).usb_prot_enum_value = (0 as u32);
        ((*(peripheral_stats)).mdm).usb_max_speed_id = (((9 as i32)) as u16);
        ((*(peripheral_stats)).mdm).usb_max_speed_len = (((4 as i32)) as u16);
        ((*(peripheral_stats)).mdm).usb_max_speed_val = (0 as u32);
        ((*(peripheral_stats)).mdm).usb_pipo_id = (((10 as i32)) as u16);
        ((*(peripheral_stats)).mdm).usb_pipo_len = (((4 as i32)) as u16);
        ((*(peripheral_stats)).mdm).usb_pipo_val = (0 as u32);
        ((*(peripheral_stats)).mdm).wifi_enum_type_id = (((11 as i32)) as u16);
        ((*(peripheral_stats)).mdm).wifi_enum_type_len = (((4 as i32)) as u16);
        ((*(peripheral_stats)).mdm).wifi_enum_type_val = (0 as u32);
        ((*(peripheral_stats)).mdm).wifi_max_speed_id = (((12 as i32)) as u16);
        ((*(peripheral_stats)).mdm).wifi_max_speed_len = (((4 as i32)) as u16);
        ((*(peripheral_stats)).mdm).wifi_max_speed_val = (0 as u32);
        ((*(peripheral_stats)).mdm).wifi_dual_band_enabled_id = (((13 as i32)) as u16);
        ((*(peripheral_stats)).mdm).wifi_dual_band_enabled_len = (((4 as i32)) as u16);
        ((*(peripheral_stats)).mdm).wifi_dual_band_enabled_val = (0 as u32);
        ((*(peripheral_stats)).mdm).eth_client_id = (((14 as i32)) as u16);
        ((*(peripheral_stats)).mdm).eth_client_len = (((4 as i32)) as u16);
        ((*(peripheral_stats)).mdm).eth_client_val = (0 as u32);
        ((*(peripheral_stats)).mdm).eth_max_speed_id = (((15 as i32)) as u16);
        ((*(peripheral_stats)).mdm).eth_max_speed_len = (((4 as i32)) as u16);
        ((*(peripheral_stats)).mdm).eth_max_speed_val = (0 as u32);
        ((*(peripheral_stats)).mdm).ipa_dma_bytes_id = (((16 as i32)) as u16);
        ((*(peripheral_stats)).mdm).ipa_dma_bytes_len = (((4 as i32)) as u16);
        ((*(peripheral_stats)).mdm).ipa_dma_bytes_val = (0 as u32);
        ((*(peripheral_stats)).mdm).wifi_holb_uc_stats_id = (((17 as i32)) as u16);
        ((*(peripheral_stats)).mdm).wifi_holb_uc_stats_len = (((4 as i32)) as u16);
        ((*(peripheral_stats)).mdm).wifi_holb_uc_stats_num_periph_bad = (0 as u16);
        ((*(peripheral_stats)).mdm).wifi_holb_uc_stats_num_periph_recovered = (0 as u16);
        ((*(peripheral_stats)).mdm).eth_holb_uc_stats_id = (((18 as i32)) as u16);
        ((*(peripheral_stats)).mdm).eth_holb_uc_stats_len = (((4 as i32)) as u16);
        ((*(peripheral_stats)).mdm).eth_holb_uc_stats_num_periph_bad = (0 as u16);
        ((*(peripheral_stats)).mdm).eth_holb_uc_stats_num_periph_recovered = (0 as u16);
        ((*(peripheral_stats)).mdm).usb_holb_uc_stats_id = (((19 as i32)) as u16);
        ((*(peripheral_stats)).mdm).usb_holb_uc_stats_len = (((4 as i32)) as u16);
        ((*(peripheral_stats)).mdm).usb_holb_uc_stats_num_periph_bad = (0 as u16);
        ((*(peripheral_stats)).mdm).usb_holb_uc_stats_num_periph_recovered = (0 as u16);
    } else {
        if (((*(ipa3_ctx)).platform_type) == ((((1 as i32)) as u32))) {
            ((*(peripheral_stats)).msm).num_entries = (((12 as i32)) as u16);
            ((*(peripheral_stats)).msm).periph_id = (0 as u16);
            ((*(peripheral_stats)).msm).periph_len = (((4 as i32)) as u16);
            ((*(peripheral_stats)).msm).periph_val = (0 as u32);
            ((*(peripheral_stats)).msm).periph_wwan_id = (((1 as i32)) as u16);
            ((*(peripheral_stats)).msm).periph_wwan_len = (((4 as i32)) as u16);
            ((*(peripheral_stats)).msm).periph_wwan_val = (0 as u32);
            ((*(peripheral_stats)).msm).periph_type_id = (((2 as i32)) as u16);
            ((*(peripheral_stats)).msm).periph_type_len = (((4 as i32)) as u16);
            ((*(peripheral_stats)).msm).periph_type_val = (0 as u32);
            ((*(peripheral_stats)).msm).usb_enum_id = (((7 as i32)) as u16);
            ((*(peripheral_stats)).msm).usb_enum_len = (((4 as i32)) as u16);
            ((*(peripheral_stats)).msm).usb_enum_value = (0 as u32);
            ((*(peripheral_stats)).msm).usb_prot_enum_id = (((8 as i32)) as u16);
            ((*(peripheral_stats)).msm).usb_prot_enum_len = (((4 as i32)) as u16);
            ((*(peripheral_stats)).msm).usb_prot_enum_value = (0 as u32);
            ((*(peripheral_stats)).msm).usb_max_speed_id = (((9 as i32)) as u16);
            ((*(peripheral_stats)).msm).usb_max_speed_len = (((4 as i32)) as u16);
            ((*(peripheral_stats)).msm).usb_max_speed_val = (0 as u32);
            ((*(peripheral_stats)).msm).usb_pipo_id = (((10 as i32)) as u16);
            ((*(peripheral_stats)).msm).usb_pipo_len = (((4 as i32)) as u16);
            ((*(peripheral_stats)).msm).usb_pipo_val = (0 as u32);
            ((*(peripheral_stats)).msm).wifi_enum_type_id = (((11 as i32)) as u16);
            ((*(peripheral_stats)).msm).wifi_enum_type_len = (((4 as i32)) as u16);
            ((*(peripheral_stats)).msm).wifi_enum_type_val = (0 as u32);
            ((*(peripheral_stats)).msm).wifi_max_speed_id = (((12 as i32)) as u16);
            ((*(peripheral_stats)).msm).wifi_max_speed_len = (((4 as i32)) as u16);
            ((*(peripheral_stats)).msm).wifi_max_speed_val = (0 as u32);
            ((*(peripheral_stats)).msm).wifi_dual_band_enabled_id = (((13 as i32)) as u16);
            ((*(peripheral_stats)).msm).wifi_dual_band_enabled_len = (((4 as i32)) as u16);
            ((*(peripheral_stats)).msm).wifi_dual_band_enabled_val = (0 as u32);
            ((*(peripheral_stats)).msm).wifi_holb_uc_stats_id = (((17 as i32)) as u16);
            ((*(peripheral_stats)).msm).wifi_holb_uc_stats_len = (((4 as i32)) as u16);
            ((*(peripheral_stats)).msm).wifi_holb_uc_stats_num_periph_bad = (0 as u16);
            ((*(peripheral_stats)).msm).wifi_holb_uc_stats_num_periph_recovered = (0 as u16);
            ((*(peripheral_stats)).msm).usb_holb_uc_stats_id = (((19 as i32)) as u16);
            ((*(peripheral_stats)).msm).usb_holb_uc_stats_len = (((4 as i32)) as u16);
            ((*(peripheral_stats)).msm).usb_holb_uc_stats_num_periph_bad = (0 as u16);
            ((*(peripheral_stats)).msm).usb_holb_uc_stats_num_periph_recovered = (0 as u16);
        }
    }
    return (0 as i32);
}

