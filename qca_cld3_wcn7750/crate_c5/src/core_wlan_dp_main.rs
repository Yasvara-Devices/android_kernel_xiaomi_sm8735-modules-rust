// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dp_main
// Source: qcom/opensource/wlan/qcacld-3.0/components/dp/core/src/wlan_dp_main.c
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
    pub static mut wlan_dp_1x1_he80_1kqam: [wlan_dp_memory_profile_ctx; 9] = unsafe { { let mut __init: [wlan_dp_memory_profile_ctx; 9] = core::mem::zeroed();
__init[0].param_type = (0 as u32);
__init[0].size = (((1024 as i32)) as u32);
__init[1].param_type = (((1 as i32)) as u32);
__init[1].size = (((1024 as i32)) as u32);
__init[2].param_type = (((2 as i32)) as u32);
__init[2].size = (((1024 as i32)) as u32);
__init[3].param_type = (((3 as i32)) as u32);
__init[3].size = (((1024 as i32)) as u32);
__init[4].param_type = (((4 as i32)) as u32);
__init[4].size = (((1024 as i32)) as u32);
__init[5].param_type = (((5 as i32)) as u32);
__init[5].size = (((1024 as i32)) as u32);
__init[6].param_type = (((6 as i32)) as u32);
__init[6].size = (((1024 as i32)) as u32);
__init[7].param_type = (((7 as i32)) as u32);
__init[7].size = (((1024 as i32)) as u32);
__init[8].param_type = (((8 as i32)) as u32);
__init[8].size = (((1024 as i32)) as u32);
__init } };
    pub static mut g_dp_profile_info: wlan_dp_memory_profile_info = unsafe { core::mem::zeroed() };
    pub static mut gp_dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
}
use __globals::wlan_dp_1x1_he80_1kqam;
use __globals::g_dp_profile_info;
use __globals::gp_dp_ctx;

// source line 76
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_allocate_ctx() -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = ((__qdf_mem_malloc((2904u64), ((b"dp_allocate_ctx\0".as_ptr()) as *const u8), (((80 as i32)) as u32))) as *mut wlan_dp_psoc_context);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to create DP context\0".as_ptr()) as *const u8), ((b"dp_allocate_ctx\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    qdf_spinlock_create((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock), ((b"dp_allocate_ctx\0".as_ptr()) as *const u8), (86 as i32));
    qdf_spinlock_create((((&raw mut (*(dp_ctx)).dp_link_del_lock)) as *mut qdf_spinlock), ((b"dp_allocate_ctx\0".as_ptr()) as *const u8), (87 as i32));
    qdf_list_create((((&raw mut (*(dp_ctx)).intf_list)) as *mut qdf_list_s), (0 as u32));
    {
        (*((((&raw mut (*(dp_ctx)).inactive_dp_link_list)) as *mut __anon_rec_b35f47ca2526))).tqh_first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
        (*((((&raw mut (*(dp_ctx)).inactive_dp_link_list)) as *mut __anon_rec_b35f47ca2526))).tqh_last = (((&raw mut (*((((&raw mut (*(dp_ctx)).inactive_dp_link_list)) as *mut __anon_rec_b35f47ca2526))).tqh_first)) as *mut *mut wlan_dp_link);
    }
    wlan_dp_spm_flow_table_attach(dp_ctx);
    (*(dp_ctx)).monitor_flag = (0 as u32);
    dp_attach_ctx(dp_ctx);
    return (0 as u32);
}

// source line 98
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_free_ctx() {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_get_context();
    wlan_dp_spm_flow_table_detach(dp_ctx);
    qdf_spinlock_destroy((((&raw mut (*(dp_ctx)).dp_link_del_lock)) as *mut qdf_spinlock));
    qdf_spinlock_destroy((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock));
    qdf_list_destroy((((&raw mut (*(dp_ctx)).intf_list)) as *mut qdf_list_s));
    dp_detach_ctx();
    __qdf_mem_free(((dp_ctx) as *mut core::ffi::c_void));
}

// source line 112
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_get_front_intf_no_lock(mut dp_ctx: *mut wlan_dp_psoc_context, mut out_intf: *mut *mut wlan_dp_intf) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    (*(out_intf)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    status = qdf_list_peek_front((((&raw mut (*(dp_ctx)).intf_list)) as *mut qdf_list_s), (((&raw mut (node))) as *mut *mut list_head));
    if (((0 as u32)) != (status)) {
        return status;
    }
    (*(out_intf)) = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_dp_intf) };
    return (0 as u32);
}

// source line 130
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_get_next_intf_no_lock(mut dp_ctx: *mut wlan_dp_psoc_context, mut cur_intf: *mut wlan_dp_intf, mut out_intf: *mut *mut wlan_dp_intf) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    if (!(!(cur_intf).is_null())) {
        return (((4 as i32)) as u32);
    }
    (*(out_intf)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    status = qdf_list_peek_next((((&raw mut (*(dp_ctx)).intf_list)) as *mut qdf_list_s), (((&raw mut (*(cur_intf)).node)) as *mut list_head), (((&raw mut (node))) as *mut *mut list_head));
    if (((0 as u32)) != (status)) {
        return status;
    }
    (*(out_intf)) = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_dp_intf) };
    return status;
}

// source line 195
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_get_intf_by_macaddr(mut dp_ctx: *mut wlan_dp_psoc_context, mut addr: *mut qdf_mac_addr) -> *mut wlan_dp_intf {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    qdf_spin_lock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock), ((b"dp_get_intf_by_macaddr\0".as_ptr()) as *const u8));
    {
        dp_get_front_intf_no_lock(dp_ctx, (((&raw mut (dp_intf))) as *mut *mut wlan_dp_intf));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { dp_get_next_intf_no_lock(dp_ctx, dp_intf, (((&raw mut (dp_intf))) as *mut *mut wlan_dp_intf)); }
            if !(!(dp_intf).is_null()) { break '__kf_loop_1; }
            if qdf_is_macaddr_equal((((((&raw mut (*(dp_intf)).mac_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), ((addr) as *const qdf_mac_addr)) {
                qdf_spin_unlock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock));
                return dp_intf;
            }
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock));
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
}

// source line 280
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_get_intf_by_netdev(mut dp_ctx: *mut wlan_dp_psoc_context, mut dev: *mut net_device) -> *mut wlan_dp_intf {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    qdf_spin_lock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock), ((b"dp_get_intf_by_netdev\0".as_ptr()) as *const u8));
    {
        dp_get_front_intf_no_lock(dp_ctx, (((&raw mut (dp_intf))) as *mut *mut wlan_dp_intf));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { dp_get_next_intf_no_lock(dp_ctx, dp_intf, (((&raw mut (dp_intf))) as *mut *mut wlan_dp_intf)); }
            if !(!(dp_intf).is_null()) { break '__kf_loop_1; }
            if (((*(dp_intf)).dev) == (dev)) {
                qdf_spin_unlock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock));
                return dp_intf;
            }
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock));
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
}

// source line 303
unsafe extern "C" fn validate_link_id(mut link_id: u8) -> bool {
    if ((((link_id) as i32)) == ((255 as i32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Interface is not up: %ps\0".as_ptr()) as *const u8), ((b"validate_link_id\0".as_ptr()) as *const u8), ((((core::ptr::null_mut::<core::ffi::c_void>()) as u64)) as *mut core::ffi::c_void));
        return ((0 as i32)) != 0;
    }
    if ((((link_id) as i32)) >= ((6 as i32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Bad interface id:%u\0".as_ptr()) as *const u8), ((b"validate_link_id\0".as_ptr()) as *const u8), ((link_id) as i32));
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 318
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_dp_intf_valid(mut dp_intf: *mut wlan_dp_intf) -> i32 {
    if (!(!(dp_intf).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Interface is NULL\0".as_ptr()) as *const u8), ((b"is_dp_intf_valid\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(dp_intf)).dev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP interface net_device is null\0".as_ptr()) as *const u8), ((b"is_dp_intf_valid\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((((*((*(dp_intf)).dev)).flags) & ((((1 as i32)) as u32)))) != 0)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: DP interface '%s' is not up %ps\0".as_ptr()) as *const u8), ((b"is_dp_intf_valid\0".as_ptr()) as *const u8), (((&raw mut (*((*(dp_intf)).dev)).name)) as *mut u8), ((((core::ptr::null_mut::<core::ffi::c_void>()) as u64)) as *mut core::ffi::c_void));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((11 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 339
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_dp_link_valid(mut dp_link: *mut wlan_dp_link) -> bool {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut ret: i32 = 0 as i32;
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: link is NULL\0".as_ptr()) as *const u8), ((b"is_dp_link_valid\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (((*(dp_link)).magic) != ((((6864700102251466315 as i64)) as u64))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dp_link %pK bad magic %llx\0".as_ptr()) as *const u8), ((b"is_dp_link_valid\0".as_ptr()) as *const u8), dp_link, (*(dp_link)).magic);
        return ((0 as i32)) != 0;
    }
    dp_intf = (*(dp_link)).dp_intf;
    ret = is_dp_intf_valid(dp_intf);
    if (ret) != 0 {
        return ((0 as i32)) != 0;
    }
    return validate_link_id((*(dp_link)).link_id);
}

// source line 362
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_get_front_link_no_lock(mut dp_intf: *mut wlan_dp_intf, mut out_link: *mut *mut wlan_dp_link) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    (*(out_link)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    status = qdf_list_peek_front((((&raw mut (*(dp_intf)).dp_link_list)) as *mut qdf_list_s), (((&raw mut (node))) as *mut *mut list_head));
    if (((0 as u32)) != (status)) {
        return status;
    }
    (*(out_link)) = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_dp_link) };
    return (0 as u32);
}

// source line 380
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_get_next_link_no_lock(mut dp_intf: *mut wlan_dp_intf, mut cur_link: *mut wlan_dp_link, mut out_link: *mut *mut wlan_dp_link) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    if (!(!(cur_link).is_null())) {
        return (((4 as i32)) as u32);
    }
    (*(out_link)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    status = qdf_list_peek_next((((&raw mut (*(dp_intf)).dp_link_list)) as *mut qdf_list_s), (((&raw mut (*(cur_link)).node)) as *mut list_head), (((&raw mut (node))) as *mut *mut list_head));
    if (((0 as u32)) != (status)) {
        return status;
    }
    (*(out_link)) = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_dp_link) };
    return status;
}

// source line 405
unsafe extern "C" fn dp_intf_wait_for_task_complete(mut dp_intf: *mut wlan_dp_intf) -> u32 {
    let mut count: i32 = (100 as i32);
    let mut r: i32 = 0 as i32;
    '__kf_loop_1: while (count) != 0 {
        r = atomic_read((((((&raw mut (*(dp_intf)).num_active_task)) as *mut atomic_t)) as *const atomic_t));
        if (!((r) != 0)) {
            return (0 as u32);
        }
        if ({ let __old = count; let __nv = (__old).wrapping_sub(1); count = __nv; __nv }) != 0 {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Waiting for DP task to complete: %d\0".as_ptr()) as *const u8), ((b"dp_intf_wait_for_task_complete\0".as_ptr()) as *const u8), count);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            qdf_sleep((((200 as i32)) as u32));
        }
    }
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Timed-out waiting for DP task completion\0".as_ptr()) as *const u8), ((b"dp_intf_wait_for_task_complete\0".as_ptr()) as *const u8));
    return (((15 as i32)) as u32);
}

// source line 426
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_wait_complete_tasks(mut dp_ctx: *mut wlan_dp_psoc_context) {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_intf_next: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    {
        { { { qdf_spin_lock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock), ((b"dp_wait_complete_tasks\0".as_ptr()) as *const u8)); dp_get_front_intf_no_lock(dp_ctx, (((&raw mut (dp_intf))) as *mut *mut wlan_dp_intf)) }; dp_get_next_intf_no_lock(dp_ctx, dp_intf, (((&raw mut (dp_intf_next))) as *mut *mut wlan_dp_intf)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { qdf_spin_lock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock), ((b"dp_wait_complete_tasks\0".as_ptr()) as *const u8)); { let __v: *mut wlan_dp_intf = dp_intf_next; dp_intf = __v; __v } }; dp_get_next_intf_no_lock(dp_ctx, dp_intf, (((&raw mut (dp_intf_next))) as *mut *mut wlan_dp_intf)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock)) }; }
            if !((!((!(!(dp_intf).is_null()))))) { break '__kf_loop_1; }
            if (qdf_atomic_read((((&raw mut (*(dp_intf)).num_active_task)) as *mut atomic_t))) != 0 {
                if (dp_intf_wait_for_task_complete(dp_intf)) != 0 {
                    break '__kf_loop_1;
                }
            }
        }
    }
}

// source line 584
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_trace_init(mut psoc: *mut wlan_objmgr_psoc) {
}

// source line 588
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_set_dump_dp_trace(mut cmd_type: u16, mut count: u16) {
}

// source line 600
unsafe extern "C" fn dp_ini_bus_bandwidth(mut config: *mut wlan_dp_psoc_cfg, mut psoc: *mut wlan_objmgr_psoc) {
    (*(config)).bus_bw_super_high_threshold = (*(cfg_psoc_get_values(psoc))).__CFG_DP_BUS_BANDWIDTH_SUPER_HIGH_THRESHOLD_internal;
    (*(config)).bus_bw_ultra_high_threshold = (*(cfg_psoc_get_values(psoc))).__CFG_DP_BUS_BANDWIDTH_ULTRA_HIGH_THRESHOLD_internal;
    (*(config)).bus_bw_very_high_threshold = (*(cfg_psoc_get_values(psoc))).__CFG_DP_BUS_BANDWIDTH_VERY_HIGH_THRESHOLD_internal;
    (*(config)).bus_bw_dbs_threshold = (*(cfg_psoc_get_values(psoc))).__CFG_DP_BUS_BANDWIDTH_DBS_THRESHOLD_internal;
    (*(config)).bus_bw_mid_high_threshold = (*(cfg_psoc_get_values(psoc))).__CFG_DP_BUS_BANDWIDTH_MID_HIGH_THRESHOLD_internal;
    (*(config)).bus_bw_high_threshold = (*(cfg_psoc_get_values(psoc))).__CFG_DP_BUS_BANDWIDTH_HIGH_THRESHOLD_internal;
    (*(config)).bus_bw_medium_threshold = (*(cfg_psoc_get_values(psoc))).__CFG_DP_BUS_BANDWIDTH_MEDIUM_THRESHOLD_internal;
    (*(config)).bus_bw_low_threshold = (*(cfg_psoc_get_values(psoc))).__CFG_DP_BUS_BANDWIDTH_LOW_THRESHOLD_internal;
    (*(config)).bus_bw_compute_interval = (*(cfg_psoc_get_values(psoc))).__CFG_DP_BUS_BANDWIDTH_COMPUTE_INTERVAL_internal;
    (*(config)).bus_low_cnt_threshold = (*(cfg_psoc_get_values(psoc))).__CFG_DP_BUS_LOW_BW_CNT_THRESHOLD_internal;
    (*(config)).enable_latency_crit_clients = (*(cfg_psoc_get_values(psoc))).__CFG_DP_BUS_HANDLE_LATENCY_CRITICAL_CLIENTS_internal;
}

// source line 634
unsafe extern "C" fn dp_ini_tcp_settings(mut config: *mut wlan_dp_psoc_cfg, mut psoc: *mut wlan_objmgr_psoc) {
    let mut adv_win_scl_bit_set: u32 = 0 as u32;
    (*(config)).enable_tcp_limit_output = (*(cfg_psoc_get_values(psoc))).__CFG_DP_ENABLE_TCP_LIMIT_OUTPUT_internal;
    adv_win_scl_bit_set = (*(cfg_psoc_get_values(psoc))).__CFG_DP_ENABLE_TCP_ADV_WIN_SCALE_internal;
    if ((((1 as u64)) & (((adv_win_scl_bit_set) as u64)))) != 0 {
        (*(config)).enable_tcp_adv_win_scale = (((1 as i32)) as u32);
        if ((((2 as u64)) & (((adv_win_scl_bit_set) as u64)))) != 0 {
            (*(config)).tcp_adv_win_scl_disc_lvl_low = ((1 as i32)) != 0;
        }
    }
    (*(config)).enable_tcp_delack = (((*(cfg_psoc_get_values(psoc))).__CFG_DP_ENABLE_TCP_DELACK_internal) as u32);
    (*(config)).tcp_delack_thres_high = (*(cfg_psoc_get_values(psoc))).__CFG_DP_TCP_DELACK_THRESHOLD_HIGH_internal;
    (*(config)).tcp_delack_thres_low = (*(cfg_psoc_get_values(psoc))).__CFG_DP_TCP_DELACK_THRESHOLD_LOW_internal;
    (*(config)).tcp_delack_timer_count = (*(cfg_psoc_get_values(psoc))).__CFG_DP_TCP_DELACK_TIMER_COUNT_internal;
    (*(config)).tcp_tx_high_tput_thres = (*(cfg_psoc_get_values(psoc))).__CFG_DP_TCP_TX_HIGH_TPUT_THRESHOLD_internal;
    (*(config)).enable_tcp_param_update = (*(cfg_psoc_get_values(psoc))).__CFG_DP_ENABLE_TCP_PARAM_UPDATE_internal;
}

// source line 682
unsafe extern "C" fn dp_ini_load_balance(mut config: *mut wlan_dp_psoc_cfg, mut psoc: *mut wlan_objmgr_psoc) {
    (*(config)).is_load_balance_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_DP_ENABLE_LOAD_BALANCE_internal;
}

// source line 703
unsafe extern "C" fn dp_ini_flow_balance(mut config: *mut wlan_dp_psoc_cfg, mut psoc: *mut wlan_objmgr_psoc) {
    (*(config)).is_flow_balance_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_DP_ENABLE_FLOW_BALANCE_internal;
}

// source line 737
unsafe extern "C" fn dp_trace_cfg_update(mut config: *mut wlan_dp_psoc_cfg, mut psoc: *mut wlan_objmgr_psoc) {
}

// source line 749
unsafe extern "C" fn dp_nud_tracking_cfg_update(mut config: *mut wlan_dp_psoc_cfg, mut psoc: *mut wlan_objmgr_psoc) {
    (*(config)).enable_nud_tracking = (((*(cfg_psoc_get_values(psoc))).__CFG_DP_ENABLE_NUD_TRACKING_internal) as u8);
}

// source line 776
unsafe extern "C" fn dp_haps_cfg_update(mut config: *mut wlan_dp_psoc_cfg, mut psoc: *mut wlan_objmgr_psoc) {
}

// source line 803
unsafe extern "C" fn dp_ini_tcp_del_ack_settings(mut config: *mut wlan_dp_psoc_cfg, mut psoc: *mut wlan_objmgr_psoc) {
}

// source line 828
unsafe extern "C" fn dp_hl_bundle_cfg_update(mut config: *mut wlan_dp_psoc_cfg, mut psoc: *mut wlan_objmgr_psoc) {
}

// source line 840
unsafe extern "C" fn dp_set_rx_mode_value(mut dp_ctx: *mut wlan_dp_psoc_context) {
    let mut rx_mode: u32 = ((*(dp_ctx)).dp_cfg).rx_mode;
    let mut con_mode: u32 = (0 as u32);
    con_mode = cds_get_conparam();
    if (((((((rx_mode) as u64)) & ((2 as u64)))) != 0) && ((((((rx_mode) as u64)) & ((8 as u64)))) != 0)) {
        { let __old = rx_mode; let __nv = (__old & ((((!((8 as u64)))) as u32))); rx_mode = __nv; __nv };
    }
    if (((((((rx_mode) as u64)) & ((1 as u64)))) != 0) && ((((((rx_mode) as u64)) & ((2 as u64)))) != 0)) {
        qdf_trace_msg((((69 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: rx_mode wrong configuration. Make it default\0".as_ptr()) as *const u8), ((b"dp_set_rx_mode_value\0".as_ptr()) as *const u8));
        rx_mode = (((20 as u64)) as u32);
    }
    if (((((rx_mode) as u64)) & ((1 as u64)))) != 0 {
        (*(dp_ctx)).enable_rxthread = ((1 as i32)) != 0;
    } else {
        if (((((rx_mode) as u64)) & ((16 as u64)))) != 0 {
            if ((con_mode) == ((((4 as i32)) as u32))) {
                (*(dp_ctx)).enable_dp_rx_threads = ((0 as i32)) != 0;
            } else {
                (*(dp_ctx)).enable_dp_rx_threads = ((1 as i32)) != 0;
            }
        }
    }
    if (((((rx_mode) as u64)) & ((2 as u64)))) != 0 {
        (*(dp_ctx)).rps = ((1 as i32)) != 0;
    }
    if (((((rx_mode) as u64)) & ((4 as u64)))) != 0 {
        (*(dp_ctx)).napi_enable = ((1 as i32)) != 0;
    }
    if (((((rx_mode) as u64)) & ((8 as u64)))) != 0 {
        (*(dp_ctx)).dynamic_rps = ((1 as i32)) != 0;
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: rx_mode:%u dp_rx_threads:%u rx_thread:%u napi:%u rps:%u dynamic rps %u\0".as_ptr()) as *const u8), ((b"dp_set_rx_mode_value\0".as_ptr()) as *const u8), rx_mode, (((*(dp_ctx)).enable_dp_rx_threads) as i32), (((*(dp_ctx)).enable_rxthread) as i32), (((*(dp_ctx)).napi_enable) as i32), (((*(dp_ctx)).rps) as i32), (((*(dp_ctx)).dynamic_rps) as i32));
}

// source line 882
unsafe extern "C" fn dp_direct_link_cfg_init(mut config: *mut wlan_dp_psoc_cfg, mut psoc: *mut wlan_objmgr_psoc) {
    (*(config)).is_direct_link_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_DP_DIRECT_LINK_ENABLE_internal;
}

// source line 900
unsafe extern "C" fn dp_cfg_init(mut ctx: *mut wlan_dp_psoc_context) {
    let mut config: *mut wlan_dp_psoc_cfg = (((&raw mut (*(ctx)).dp_cfg)) as *mut wlan_dp_psoc_cfg);
    let mut psoc: *mut wlan_objmgr_psoc = (*(ctx)).psoc;
    let mut cfg_len: u16 = ((((qdf_str_len((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_DP_RPS_RX_QUEUE_CPU_MAP_LIST_internal)) as *const u8))).wrapping_add((((1 as i32)) as u64)))) as u16);
    dp_ini_bus_bandwidth(config, psoc);
    dp_ini_tcp_settings(config, psoc);
    dp_ini_load_balance(config, psoc);
    dp_ini_flow_balance(config, psoc);
    dp_ini_tcp_del_ack_settings(config, psoc);
    dp_hl_bundle_cfg_update(config, psoc);
    (*(config)).rx_thread_ul_affinity_mask = (*(cfg_psoc_get_values(psoc))).__CFG_DP_RX_THREAD_UL_CPU_MASK_internal;
    (*(config)).rx_thread_affinity_mask = (*(cfg_psoc_get_values(psoc))).__CFG_DP_RX_THREAD_CPU_MASK_internal;
    if ((((cfg_len) as i32)) < ((30 as i32))) {
        qdf_str_lcopy((((&raw mut (*(config)).cpu_map_list)) as *mut u8), (((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_DP_RPS_RX_QUEUE_CPU_MAP_LIST_internal)) as *const u8), ((cfg_len) as u32));
    } else {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ini string length greater than max size %d\0".as_ptr()) as *const u8), ((b"dp_cfg_init\0".as_ptr()) as *const u8), (30 as i32));
        cfg_len = ((qdf_str_len(((b"e\0".as_ptr()) as *const u8))) as u16);
        qdf_str_lcopy((((&raw mut (*(config)).cpu_map_list)) as *mut u8), ((b"e\0".as_ptr()) as *const u8), ((cfg_len) as u32));
    }
    (*(config)).tx_orphan_enable = (*(cfg_psoc_get_values(psoc))).__CFG_DP_TX_ORPHAN_ENABLE_internal;
    (*(config)).rx_mode = (*(cfg_psoc_get_values(psoc))).__CFG_DP_RX_MODE_internal;
    dp_set_rx_mode_value(ctx);
    (*(config)).multicast_replay_filter = (*(cfg_psoc_get_values(psoc))).__CFG_DP_FILTER_MULTICAST_REPLAY_internal;
    (*(config)).rx_wakelock_timeout = (*(cfg_psoc_get_values(psoc))).__CFG_DP_RX_WAKELOCK_TIMEOUT_internal;
    (*(config)).num_dp_rx_threads = (((*(cfg_psoc_get_values(psoc))).__CFG_DP_NUM_DP_RX_THREADS_internal) as u8);
    (*(config)).icmp_req_to_fw_mark_interval = (*(cfg_psoc_get_values(psoc))).__CFG_DP_ICMP_REQ_TO_FW_MARK_INTERVAL_internal;
    (*(config)).rx_softirq_max_yield_duration_ns = (((*(cfg_psoc_get_values(psoc))).__CFG_DP_RX_SOFTIRQ_MAX_YIELD_TIME_NS_internal) as u64);
    dp_trace_cfg_update(config, psoc);
    dp_nud_tracking_cfg_update(config, psoc);
    dp_trace_cfg_update(config, psoc);
    dp_fisa_cfg_init(config, psoc);
    dp_direct_link_cfg_init(config, psoc);
    wlan_dp_stc_cfg_init(config, psoc);
    (*(config)).dp_irq_affinity_mask = (*(cfg_psoc_get_values(psoc))).__CFG_DP_IRQ_AFFINITY_MASK_internal;
    dp_haps_cfg_update(config, psoc);
}

// source line 966
unsafe extern "C" fn __dp_process_mic_error(mut dp_intf: *mut wlan_dp_intf) {
    let mut ops: *mut wlan_dp_psoc_callbacks = (((&raw mut (*((*(dp_intf)).dp_ctx)).dp_ops)) as *mut wlan_dp_psoc_callbacks);
    let mut vdev: *mut wlan_objmgr_vdev = __dp_objmgr_get_vdev_by_user((*(dp_intf)).def_link, (((97 as i32)) as u32), ((b"__dp_process_mic_error\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return;
    }
    if (((((((*(dp_intf)).device_mode) == ((0 as u32)))) || ((((*(dp_intf)).device_mode) == ((((2 as i32)) as u32)))))) && ((((wlan_cm_is_vdev_active(vdev)) as i32)) != 0)) {
        (((*(ops)).osif_dp_process_mic_error).unwrap_unchecked())(((*(dp_intf)).mic_work).info, vdev);
    } else {
        if (((((*(dp_intf)).device_mode) == ((((1 as i32)) as u32)))) || ((((*(dp_intf)).device_mode) == ((((3 as i32)) as u32))))) {
            (((*(ops)).osif_dp_process_mic_error).unwrap_unchecked())(((*(dp_intf)).mic_work).info, vdev);
        } else {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid interface type:%d\0".as_ptr()) as *const u8), ((b"__dp_process_mic_error\0".as_ptr()) as *const u8), (*(dp_intf)).device_mode);
        }
    }
    __dp_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"__dp_process_mic_error\0".as_ptr()) as *const u8));
}

// source line 998
unsafe extern "C" fn dp_process_mic_error(mut data: *mut core::ffi::c_void) {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    '__lbl_exit: {
        dp_intf = ((data) as *mut wlan_dp_intf);
        if (is_dp_intf_valid(dp_intf)) != 0 {
            break '__lbl_exit;
        }
        __dp_process_mic_error(dp_intf);
    } // label: exit
    qdf_spin_lock_bh((((&raw mut ((*(dp_intf)).mic_work).lock)) as *mut qdf_spinlock), ((b"dp_process_mic_error\0".as_ptr()) as *const u8));
    if !(((*(dp_intf)).mic_work).info).is_null() {
        __qdf_mem_free(((((*(dp_intf)).mic_work).info) as *mut core::ffi::c_void));
        ((*(dp_intf)).mic_work).info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mic_error_info);
    }
    if ((((*(dp_intf)).mic_work).status) == ((((2 as i32)) as u32))) {
        ((*(dp_intf)).mic_work).status = (((1 as i32)) as u32);
    }
    qdf_spin_unlock_bh((((&raw mut ((*(dp_intf)).mic_work).lock)) as *mut qdf_spinlock));
}

// source line 1019
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_mic_error_ind(mut psoc: *mut cdp_ctrl_objmgr_psoc, mut pdev_id: u8, mut mic_failure_info: *mut cdp_rx_mic_err_info) {
    let mut dp_mic_info: *mut dp_mic_error_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mic_error_info);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    if (!(!(psoc).is_null())) {
        return;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(((psoc) as *mut wlan_objmgr_psoc), (((*(mic_failure_info)).vdev_id) as u8), (((97 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return;
    }
    dp_link = dp_get_vdev_priv_obj(vdev);
    if (!(!(dp_link).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((97 as i32)) as u32));
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    dp_mic_info = ((__qdf_mem_malloc((16u64), ((b"dp_rx_mic_error_ind\0".as_ptr()) as *const u8), (((1042 as i32)) as u32))) as *mut dp_mic_error_info);
    if (!(!(dp_mic_info).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((97 as i32)) as u32));
        return;
    }
    qdf_copy_macaddr((((&raw mut (*(dp_mic_info)).ta_mac_addr)) as *mut qdf_mac_addr), (((((&raw mut (*(mic_failure_info)).ta_mac_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    (*(dp_mic_info)).multicast = (*(mic_failure_info)).multicast;
    (*(dp_mic_info)).key_id = (*(mic_failure_info)).key_id;
    qdf_mem_copy((((((&raw mut (*(dp_mic_info)).tsc)) as *mut [u8; 6])) as *mut core::ffi::c_void), (((((&raw mut (*(mic_failure_info)).tsc)) as *mut [u8; 6])) as *const core::ffi::c_void), (((6 as i32)) as u32));
    (*(dp_mic_info)).vdev_id = (*(mic_failure_info)).vdev_id;
    qdf_spin_lock_bh((((&raw mut ((*(dp_intf)).mic_work).lock)) as *mut qdf_spinlock), ((b"dp_rx_mic_error_ind\0".as_ptr()) as *const u8));
    if ((((*(dp_intf)).mic_work).status) != ((((1 as i32)) as u32))) {
        qdf_spin_unlock_bh((((&raw mut ((*(dp_intf)).mic_work).lock)) as *mut qdf_spinlock));
        __qdf_mem_free(((dp_mic_info) as *mut core::ffi::c_void));
        wlan_objmgr_vdev_release_ref(vdev, (((97 as i32)) as u32));
        return;
    }
    ((*(dp_intf)).mic_work).status = (((2 as i32)) as u32);
    ((*(dp_intf)).mic_work).info = dp_mic_info;
    qdf_sched_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut ((*(dp_intf)).mic_work).work)) as *mut __qdf_work_t));
    qdf_spin_unlock_bh((((&raw mut ((*(dp_intf)).mic_work).lock)) as *mut qdf_spinlock));
    wlan_objmgr_vdev_release_ref(vdev, (((97 as i32)) as u32));
}

// source line 1082
unsafe extern "C" fn dp_mic_flush_work(mut dp_intf: *mut wlan_dp_intf) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Flush the MIC error work\0".as_ptr()) as *const u8), ((b"dp_mic_flush_work\0".as_ptr()) as *const u8));
    qdf_spin_lock_bh((((&raw mut ((*(dp_intf)).mic_work).lock)) as *mut qdf_spinlock), ((b"dp_mic_flush_work\0".as_ptr()) as *const u8));
    if ((((*(dp_intf)).mic_work).status) != ((((2 as i32)) as u32))) {
        qdf_spin_unlock_bh((((&raw mut ((*(dp_intf)).mic_work).lock)) as *mut qdf_spinlock));
        return;
    }
    ((*(dp_intf)).mic_work).status = (((3 as i32)) as u32);
    qdf_spin_unlock_bh((((&raw mut ((*(dp_intf)).mic_work).lock)) as *mut qdf_spinlock));
    qdf_flush_work((((&raw mut ((*(dp_intf)).mic_work).work)) as *mut __qdf_work_t));
}

// source line 1103
unsafe extern "C" fn dp_mic_enable_work(mut dp_intf: *mut wlan_dp_intf) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Enable the MIC error work\0".as_ptr()) as *const u8), ((b"dp_mic_enable_work\0".as_ptr()) as *const u8));
    qdf_spin_lock_bh((((&raw mut ((*(dp_intf)).mic_work).lock)) as *mut qdf_spinlock), ((b"dp_mic_enable_work\0".as_ptr()) as *const u8));
    if ((((*(dp_intf)).mic_work).status) == ((((3 as i32)) as u32))) {
        ((*(dp_intf)).mic_work).status = (((1 as i32)) as u32);
    }
    qdf_spin_unlock_bh((((&raw mut ((*(dp_intf)).mic_work).lock)) as *mut qdf_spinlock));
}

// source line 1113
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mic_deinit_work(mut dp_intf: *mut wlan_dp_intf) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: DeInitialize the MIC error work\0".as_ptr()) as *const u8), ((b"dp_mic_deinit_work\0".as_ptr()) as *const u8));
    if ((((*(dp_intf)).mic_work).status) != ((0 as u32))) {
        qdf_destroy_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut ((*(dp_intf)).mic_work).work)) as *mut __qdf_work_t));
        qdf_spin_lock_bh((((&raw mut ((*(dp_intf)).mic_work).lock)) as *mut qdf_spinlock), ((b"dp_mic_deinit_work\0".as_ptr()) as *const u8));
        ((*(dp_intf)).mic_work).status = (0 as u32);
        if !(((*(dp_intf)).mic_work).info).is_null() {
            __qdf_mem_free(((((*(dp_intf)).mic_work).info) as *mut core::ffi::c_void));
            ((*(dp_intf)).mic_work).info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mic_error_info);
        }
        qdf_spin_unlock_bh((((&raw mut ((*(dp_intf)).mic_work).lock)) as *mut qdf_spinlock));
        qdf_spinlock_destroy((((&raw mut ((*(dp_intf)).mic_work).lock)) as *mut qdf_spinlock));
    }
}

// source line 1131
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mic_init_work(mut dp_intf: *mut wlan_dp_intf) {
    qdf_spinlock_create((((&raw mut ((*(dp_intf)).mic_work).lock)) as *mut qdf_spinlock), ((b"dp_mic_init_work\0".as_ptr()) as *const u8), (1133 as i32));
    qdf_create_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut ((*(dp_intf)).mic_work).work)) as *mut __qdf_work_t), Some(dp_process_mic_error), ((dp_intf) as *mut core::ffi::c_void));
    ((*(dp_intf)).mic_work).status = (((1 as i32)) as u32);
    ((*(dp_intf)).mic_work).info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mic_error_info);
}

// source line 1151
unsafe extern "C" fn dp_intf_get_next_deflink_candidate(mut dp_intf: *mut wlan_dp_intf, mut cur_def_link: *mut wlan_dp_link) -> *mut wlan_dp_link {
    let mut dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut dp_link_next: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    {
        { { { qdf_spin_lock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock), ((b"dp_intf_get_next_deflink_candidate\0".as_ptr()) as *const u8)); dp_get_front_link_no_lock(dp_intf, (((&raw mut (dp_link))) as *mut *mut wlan_dp_link)) }; dp_get_next_link_no_lock(dp_intf, dp_link, (((&raw mut (dp_link_next))) as *mut *mut wlan_dp_link)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { qdf_spin_lock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock), ((b"dp_intf_get_next_deflink_candidate\0".as_ptr()) as *const u8)); { let __v: *mut wlan_dp_link = dp_link_next; dp_link = __v; __v } }; dp_get_next_link_no_lock(dp_intf, dp_link, (((&raw mut (dp_link_next))) as *mut *mut wlan_dp_link)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock)) }; }
            if !((!((!(!(dp_link).is_null()))))) { break '__kf_loop_1; }
            if (!(is_dp_link_valid(dp_link))) {
                continue '__kf_loop_1;
            }
            if ((dp_link) != (cur_def_link)) {
                return dp_link;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
}

// source line 1185
#[inline(always)]
unsafe extern "C" fn dp_change_def_link(mut dp_intf: *mut wlan_dp_intf, mut dp_link: *mut wlan_dp_link, mut lswitch_req: *mut wlan_mlo_link_switch_req) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (*(dp_intf)).dp_ctx;
    let mut next_def_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut peer_param: cdp_config_param_t = { let mut __init: cdp_config_param_t = core::mem::zeroed();
__init.cdp_peer_param_nawds = ((0 as i32)) != 0;
__init };
    let mut status: u32 = 0 as u32;
    next_def_link = dp_intf_get_next_deflink_candidate(dp_intf, dp_link);
    if (!(is_dp_link_valid(next_def_link))) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Unable to get next def link %pK\0".as_ptr()) as *const u8), ((b"dp_change_def_link\0".as_ptr()) as *const u8), next_def_link);
        return (((16 as i32)) as u32);
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Peer %pM, change vdev %d -> %d\0".as_ptr()) as *const u8), ((b"dp_change_def_link\0".as_ptr()) as *const u8), (((&raw mut ((*(lswitch_req)).peer_mld_addr).bytes)) as *mut u8), (((*(dp_link)).link_id) as i32), (((*(next_def_link)).link_id) as i32));
    (peer_param).new_vdev_id = (*(next_def_link)).link_id;
    status = cdp_txrx_set_peer_param((*(dp_ctx)).cdp_soc, (*(dp_link)).link_id, (((&raw mut ((*(lswitch_req)).peer_mld_addr).bytes)) as *mut u8), (((4 as i32)) as u32), peer_param);
    if (((0 as u32)) == (status)) {
        (*(dp_intf)).def_link = next_def_link;
    }
    return status;
}

// source line 1227
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_link_switch_notification(mut vdev: *mut wlan_objmgr_vdev, mut lswitch_req: *mut wlan_mlo_link_switch_req, mut notify_reason: u32) -> u32 {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut status: u32 = 0 as u32;
    '__lbl_exit: {
        status = (0 as u32);
        if ((notify_reason) != ((((1 as i32)) as u32))) {
            return (0 as u32);
        }
        dp_link = dp_get_vdev_priv_obj(vdev);
        if (!(is_dp_link_valid(dp_link))) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dp_link from vdev %pK is invalid\0".as_ptr()) as *const u8), ((b"dp_link_switch_notification\0".as_ptr()) as *const u8), vdev);
            return (((4 as i32)) as u32);
        }
        dp_intf = (*(dp_link)).dp_intf;
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Link switch req for dp_link %pK id %d (%pM), dp_intf %pK (%pM) cur_def_link %pK id %d device_mode %d num_links %d\0".as_ptr()) as *const u8), ((b"dp_link_switch_notification\0".as_ptr()) as *const u8), dp_link, (((*(dp_link)).link_id) as i32), (((&raw mut ((*(dp_link)).mac_addr).bytes)) as *mut u8), dp_intf, (((&raw mut ((*(dp_intf)).mac_addr).bytes)) as *mut u8), (*(dp_intf)).def_link, (((*((*(dp_intf)).def_link)).link_id) as i32), (*(dp_intf)).device_mode, (((*(dp_intf)).num_links) as i32));
        if (((*(dp_intf)).device_mode) != ((0 as u32))) {
            status = (((4 as i32)) as u32);
            break '__lbl_exit;
        }
        if (((((*(dp_intf)).num_links) as i32)) == ((1 as i32))) {
            status = (((9 as i32)) as u32);
            break '__lbl_exit;
        }
        if ((dp_link) != ((*(dp_intf)).def_link)) {
            break '__lbl_exit;
        }
        status = dp_change_def_link(dp_intf, dp_link, lswitch_req);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Failed to change def_link for dp_intf %pK\0".as_ptr()) as *const u8), ((b"dp_link_switch_notification\0".as_ptr()) as *const u8), dp_intf);
            break '__lbl_exit;
        }
    } // label: exit
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Link switch req %s (ret %d) for dp_link %pK id %d (%pM), dp_intf %pK (%pM) cur_def_link %pK id %d device_mode %d num_links %d\0".as_ptr()) as *const u8), ((b"dp_link_switch_notification\0".as_ptr()) as *const u8), (if (((0 as u32)) != (status)) { ((b"Failed\0".as_ptr()) as *mut u8) } else { ((b"Successful\0".as_ptr()) as *mut u8) }), status, dp_link, (((*(dp_link)).link_id) as i32), (((&raw mut ((*(dp_link)).mac_addr).bytes)) as *mut u8), dp_intf, (((&raw mut ((*(dp_intf)).mac_addr).bytes)) as *mut u8), (*(dp_intf)).def_link, (((*((*(dp_intf)).def_link)).link_id) as i32), (*(dp_intf)).device_mode, (((*(dp_intf)).num_links) as i32));
    return status;
    0 as u32
}

// source line 1307
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_obj_create_notification(mut peer: *mut wlan_objmgr_peer, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut priv_ctx: *mut wlan_dp_peer_priv_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_peer_priv_context);
    let mut sta_info: *mut wlan_dp_sta_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_sta_info);
    let mut status: u32 = 0 as u32;
    priv_ctx = ((__qdf_mem_malloc((32u64), ((b"dp_peer_obj_create_notification\0".as_ptr()) as *const u8), (((1313 as i32)) as u32))) as *mut wlan_dp_peer_priv_context);
    if (!(!(priv_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocated DP peer priv ctx\0".as_ptr()) as *const u8), ((b"dp_peer_obj_create_notification\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    status = wlan_objmgr_peer_component_obj_attach(peer, (((46 as i32)) as u32), ((priv_ctx) as *mut core::ffi::c_void), (0 as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP peer (%pM) attach failed\0".as_ptr()) as *const u8), ((b"dp_peer_obj_create_notification\0".as_ptr()) as *const u8), (((&raw mut (*(peer)).macaddr)) as *mut u8));
        __qdf_mem_free(((priv_ctx) as *mut core::ffi::c_void));
        return status;
    }
    sta_info = (((&raw mut (*(priv_ctx)).sta_info)) as *mut wlan_dp_sta_info);
    qdf_mem_copy((((((&raw mut ((*(sta_info)).sta_mac).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(peer)).macaddr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    (*(sta_info)).pending_eap_frm_type = (0 as u64);
    (*(sta_info)).dhcp_phase = (0 as u32);
    (*(sta_info)).dhcp_nego_status = (0 as u32);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: sta info created mac:%pM\0".as_ptr()) as *const u8), ((b"dp_peer_obj_create_notification\0".as_ptr()) as *const u8), (((&raw mut ((*(sta_info)).sta_mac).bytes)) as *mut u8));
    return status;
}

// source line 1343
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_obj_destroy_notification(mut peer: *mut wlan_objmgr_peer, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut priv_ctx: *mut wlan_dp_peer_priv_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_peer_priv_context);
    let mut status: u32 = 0 as u32;
    priv_ctx = dp_get_peer_priv_obj(peer);
    if (!(!(priv_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP_peer_obj is NULL\0".as_ptr()) as *const u8), ((b"dp_peer_obj_destroy_notification\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    wlan_dp_resource_mgr_vote_node_free(peer);
    status = wlan_objmgr_peer_component_obj_detach(peer, (((46 as i32)) as u32), ((priv_ctx) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP peer (%pM) detach failed\0".as_ptr()) as *const u8), ((b"dp_peer_obj_destroy_notification\0".as_ptr()) as *const u8), (((&raw mut (*(peer)).macaddr)) as *mut u8));
    }
    __qdf_mem_free(((priv_ctx) as *mut core::ffi::c_void));
    return status;
}

// source line 1368
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_vdev_obj_create_notification(mut vdev: *mut wlan_objmgr_vdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut status: u32 = (0 as u32);
    let mut mac_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: DP VDEV OBJ create notification, vdev_id %d\0".as_ptr()) as *const u8), ((b"dp_vdev_obj_create_notification\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get psoc\0".as_ptr()) as *const u8), ((b"dp_vdev_obj_create_notification\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    dp_ctx = dp_psoc_get_priv(psoc);
    mac_addr = ((wlan_vdev_mlme_get_macaddr(vdev)) as *mut qdf_mac_addr);
    dev = ((((*(dp_ctx)).dp_ops).dp_get_netdev_by_vdev_mac).unwrap_unchecked())(mac_addr);
    if (!(!(dev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get intf mac:%pM\0".as_ptr()) as *const u8), ((b"dp_vdev_obj_create_notification\0".as_ptr()) as *const u8), (((&raw mut (*(mac_addr)).bytes)) as *mut u8));
        return (((4 as i32)) as u32);
    }
    dp_intf = dp_get_intf_by_netdev(dp_ctx, dev);
    if (!(!(dp_intf).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get dp intf dev: %s\0".as_ptr()) as *const u8), ((b"dp_vdev_obj_create_notification\0".as_ptr()) as *const u8), qdf_netdev_get_devname(dev));
        return (((4 as i32)) as u32);
    }
    dp_link = ((__qdf_mem_malloc((128u64), ((b"dp_vdev_obj_create_notification\0".as_ptr()) as *const u8), (((1405 as i32)) as u32))) as *mut wlan_dp_link);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link(%pM) memory alloc failed\0".as_ptr()) as *const u8), ((b"dp_vdev_obj_create_notification\0".as_ptr()) as *const u8), (((&raw mut (*(mac_addr)).bytes)) as *mut u8));
        return (((2 as i32)) as u32);
    }
    (*(dp_link)).magic = (((6864700102251466315 as i64)) as u64);
    (*(dp_link)).destroyed = (0 as u8);
    {
        (*((((&raw mut (*(dp_link)).cdp_vdev_list)) as *mut __anon_rec_2dd3c106a710))).tqh_first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_vdev);
        (*((((&raw mut (*(dp_link)).cdp_vdev_list)) as *mut __anon_rec_2dd3c106a710))).tqh_last = (((&raw mut (*((((&raw mut (*(dp_link)).cdp_vdev_list)) as *mut __anon_rec_2dd3c106a710))).tqh_first)) as *mut *mut cdp_vdev);
    }
    (*(dp_link)).dp_intf = dp_intf;
    qdf_spin_lock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock), ((b"dp_vdev_obj_create_notification\0".as_ptr()) as *const u8));
    qdf_list_insert_front((((&raw mut (*(dp_intf)).dp_link_list)) as *mut qdf_list_s), (((&raw mut (*(dp_link)).node)) as *mut list_head));
    { let __lp = ((&raw mut (*(dp_intf)).num_links)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    qdf_spin_unlock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock));
    qdf_copy_macaddr((((&raw mut (*(dp_link)).mac_addr)) as *mut qdf_mac_addr), ((mac_addr) as *const qdf_mac_addr));
    qdf_spinlock_create((((&raw mut (*(dp_link)).vdev_lock)) as *mut qdf_spinlock), ((b"dp_vdev_obj_create_notification\0".as_ptr()) as *const u8), (1423 as i32));
    qdf_spin_lock_bh((((&raw mut (*(dp_link)).vdev_lock)) as *mut qdf_spinlock), ((b"dp_vdev_obj_create_notification\0".as_ptr()) as *const u8));
    (*(dp_link)).link_id = ((*(vdev)).vdev_objmgr).vdev_id;
    (*(dp_link)).vdev = vdev;
    qdf_spin_unlock_bh((((&raw mut (*(dp_link)).vdev_lock)) as *mut qdf_spinlock));
    status = wlan_objmgr_vdev_component_obj_attach(vdev, (((46 as i32)) as u32), ((dp_link) as *mut core::ffi::c_void), (0 as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach dp_link with vdev\0".as_ptr()) as *const u8), ((b"dp_vdev_obj_create_notification\0".as_ptr()) as *const u8));
        return status;
    }
    wlan_dp_resource_mgr_notify_vdev_creation((*(dp_ctx)).rsrc_mgr_ctx, vdev);
    (*(dp_intf)).device_mode = wlan_vdev_mlme_get_opmode(vdev);
    if (((((*(dp_intf)).device_mode) == ((((1 as i32)) as u32)))) || ((((*(dp_intf)).device_mode) == ((((3 as i32)) as u32))))) {
        (*(dp_link)).sap_tx_block_mask = (((3 as i32)) as u32);
    }
    if (((((*(dp_intf)).num_links) as i32)) == ((1 as i32))) {
        (*(dp_intf)).def_link = dp_link;
        qdf_atomic_init((((&raw mut (*(dp_intf)).num_active_task)) as *mut atomic_t));
        dp_nud_ignore_tracking(dp_intf, ((0 as i32)) != 0);
        dp_mic_enable_work(dp_intf);
        dp_flow_priortization_init(dp_intf);
        wlan_dp_spm_intf_ctx_init(dp_intf);
        dp_telemetry_init(dp_intf);
        dp_vdev_haps_attach(((wlan_psoc_get_dp_handle(psoc)) as *mut cdp_soc), dp_intf, ((*(vdev)).vdev_objmgr).vdev_id);
        if (((((*(dp_intf)).device_mode) == ((((1 as i32)) as u32)))) || ((((*(dp_intf)).device_mode) == ((((3 as i32)) as u32))))) {
            (*(dp_intf)).sap_tx_block_mask = ((1 as i32)) != 0;
            status = qdf_event_create((((&raw mut (*(dp_intf)).qdf_sta_eap_frm_done_event)) as *mut qdf_evt));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: eap frm done event init failed!!\0".as_ptr()) as *const u8), ((b"dp_vdev_obj_create_notification\0".as_ptr()) as *const u8));
                return status;
            }
            qdf_mem_zero((((((&raw mut (*(dp_intf)).stats)) as *mut net_device_stats)) as *mut core::ffi::c_void), (((184u64)) as u32));
        }
    }
    return status;
}

// source line 1478
unsafe extern "C" fn dp_link_handle_cdp_vdev_delete(mut dp_ctx: *mut wlan_dp_psoc_context, mut dp_link: *mut wlan_dp_link) {
    qdf_spin_lock_bh((((&raw mut (*(dp_ctx)).dp_link_del_lock)) as *mut qdf_spinlock), ((b"dp_link_handle_cdp_vdev_delete\0".as_ptr()) as *const u8));
    if (((*((((&raw mut (*(dp_link)).cdp_vdev_list)) as *mut __anon_rec_2dd3c106a710))).tqh_first) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_vdev))) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Free dp_link %pK id %d (%pM)\0".as_ptr()) as *const u8), ((b"dp_link_handle_cdp_vdev_delete\0".as_ptr()) as *const u8), dp_link, (((*(dp_link)).link_id) as i32), (((&raw mut ((*(dp_link)).mac_addr).bytes)) as *mut u8));
        (*(dp_link)).magic = (0 as u64);
        __qdf_mem_free(((dp_link) as *mut core::ffi::c_void));
    } else {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Add to inactive list dp_link %pK id %d (%pM)\0".as_ptr()) as *const u8), ((b"dp_link_handle_cdp_vdev_delete\0".as_ptr()) as *const u8), dp_link, (((*(dp_link)).link_id) as i32), (((&raw mut ((*(dp_link)).mac_addr).bytes)) as *mut u8));
        {
            ((*(dp_link)).inactive_list_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
            ((*(dp_link)).inactive_list_elem).tqe_prev = (*((((&raw mut (*(dp_ctx)).inactive_dp_link_list)) as *mut __anon_rec_b35f47ca2526))).tqh_last;
            (*((*((((&raw mut (*(dp_ctx)).inactive_dp_link_list)) as *mut __anon_rec_b35f47ca2526))).tqh_last)) = dp_link;
            (*((((&raw mut (*(dp_ctx)).inactive_dp_link_list)) as *mut __anon_rec_b35f47ca2526))).tqh_last = (((&raw mut ((*(dp_link)).inactive_list_elem).tqe_next)) as *mut *mut wlan_dp_link);
        }
        (*(dp_link)).destroyed = (((1 as i32)) as u8);
    }
    qdf_spin_unlock_bh((((&raw mut (*(dp_ctx)).dp_link_del_lock)) as *mut qdf_spinlock));
}

// source line 1512
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_vdev_obj_destroy_notification(mut vdev: *mut wlan_objmgr_vdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut status: u32 = (0 as u32);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: DP VDEV OBJ destroy notification, vdev_id %d\0".as_ptr()) as *const u8), ((b"dp_vdev_obj_destroy_notification\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
    dp_link = dp_get_vdev_priv_obj(vdev);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get DP link obj\0".as_ptr()) as *const u8), ((b"dp_vdev_obj_destroy_notification\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    dp_intf = (*(dp_link)).dp_intf;
    dp_ctx = (*(dp_intf)).dp_ctx;
    wlan_dp_resource_mgr_notify_vdev_deletion((*(dp_ctx)).rsrc_mgr_ctx, vdev);
    qdf_spin_lock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock), ((b"dp_vdev_obj_destroy_notification\0".as_ptr()) as *const u8));
    qdf_list_remove_node((((&raw mut (*(dp_intf)).dp_link_list)) as *mut qdf_list_s), (((&raw mut (*(dp_link)).node)) as *mut list_head));
    { let __lp = ((&raw mut (*(dp_intf)).num_links)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    qdf_spin_unlock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock));
    if (((((*(dp_intf)).device_mode) == ((((1 as i32)) as u32)))) || ((((*(dp_intf)).device_mode) == ((((3 as i32)) as u32))))) {
        { let __lp = ((&raw mut (*(dp_link)).sap_tx_block_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if (((((*(dp_intf)).num_links) as i32)) == ((0 as i32))) {
        wlan_dp_spm_intf_ctx_deinit(dp_intf);
        dp_vdev_haps_detach(dp_intf);
        dp_flow_priortization_deinit(dp_intf);
        dp_telemetry_deinit(dp_intf);
        dp_nud_ignore_tracking(dp_intf, ((1 as i32)) != 0);
        dp_nud_reset_tracking(dp_intf);
        dp_nud_flush_work(dp_intf);
        dp_mic_flush_work(dp_intf);
        if (((((*(dp_intf)).device_mode) == ((((1 as i32)) as u32)))) || ((((*(dp_intf)).device_mode) == ((((3 as i32)) as u32))))) {
            status = qdf_event_destroy((((&raw mut (*(dp_intf)).qdf_sta_eap_frm_done_event)) as *mut qdf_evt));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: eap frm done event destroy failed!!\0".as_ptr()) as *const u8), ((b"dp_vdev_obj_destroy_notification\0".as_ptr()) as *const u8));
                return status;
            }
            (((*(dp_intf)).txrx_ops).tx).tx = (Option::<unsafe extern "C" fn(*mut cdp_soc_t, u8, *mut sk_buff) -> *mut sk_buff>::None);
            (*(dp_intf)).sap_tx_block_mask = ((1 as i32)) != 0;
        }
    }
    qdf_mem_zero((((((&raw mut (*(dp_link)).conn_info)) as *mut wlan_dp_conn_info)) as *mut core::ffi::c_void), (((14u64)) as u32));
    if (((*(dp_intf)).def_link) == (dp_link)) {
        (*(dp_intf)).def_link = dp_intf_get_next_deflink_candidate(dp_intf, dp_link);
    }
    status = dp_intf_wait_for_task_complete(dp_intf);
    if (((0 as u32)) != (status)) {
        return status;
    }
    qdf_spin_lock_bh((((&raw mut (*(dp_link)).vdev_lock)) as *mut qdf_spinlock), ((b"dp_vdev_obj_destroy_notification\0".as_ptr()) as *const u8));
    (*(dp_link)).vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    qdf_spin_unlock_bh((((&raw mut (*(dp_link)).vdev_lock)) as *mut qdf_spinlock));
    qdf_spinlock_destroy((((&raw mut (*(dp_link)).vdev_lock)) as *mut qdf_spinlock));
    status = wlan_objmgr_vdev_component_obj_detach(vdev, (((46 as i32)) as u32), ((dp_link) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to detach dp_link with vdev\0".as_ptr()) as *const u8), ((b"dp_vdev_obj_destroy_notification\0".as_ptr()) as *const u8));
        return status;
    }
    dp_link_handle_cdp_vdev_delete(dp_ctx, dp_link);
    return status;
}

// source line 1606
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_pdev_obj_create_notification(mut pdev: *mut wlan_objmgr_pdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut status: u32 = 0 as u32;
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: DP PDEV OBJ create notification\0".as_ptr()) as *const u8), ((b"dp_pdev_obj_create_notification\0".as_ptr()) as *const u8));
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL in pdev\0".as_ptr()) as *const u8), ((b"dp_pdev_obj_create_notification\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    dp_ctx = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get dp_ctx from psoc\0".as_ptr()) as *const u8), ((b"dp_pdev_obj_create_notification\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = wlan_objmgr_pdev_component_obj_attach(pdev, (((46 as i32)) as u32), ((dp_ctx) as *mut core::ffi::c_void), (0 as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach dp_ctx to pdev\0".as_ptr()) as *const u8), ((b"dp_pdev_obj_create_notification\0".as_ptr()) as *const u8));
        return status;
    }
    (*(dp_ctx)).pdev = pdev;
    if (((0 as u32)) != (wlan_dp_stc_attach(dp_ctx))) {
        wlan_dp_spm_flow_table_detach(dp_ctx);
    }
    return status;
}

// source line 1651
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_pdev_obj_destroy_notification(mut pdev: *mut wlan_objmgr_pdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut status: u32 = 0 as u32;
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: DP PDEV OBJ destroy notification\0".as_ptr()) as *const u8), ((b"dp_pdev_obj_destroy_notification\0".as_ptr()) as *const u8));
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((87 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL in pdev\0".as_ptr()) as *const u8), ((b"dp_pdev_obj_destroy_notification\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    dp_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((46 as i32)) as u32))) as *mut wlan_dp_psoc_context);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get dp_ctx from pdev\0".as_ptr()) as *const u8), ((b"dp_pdev_obj_destroy_notification\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = wlan_objmgr_pdev_component_obj_detach(pdev, (((46 as i32)) as u32), ((dp_ctx) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to detach dp_ctx from pdev\0".as_ptr()) as *const u8), ((b"dp_pdev_obj_destroy_notification\0".as_ptr()) as *const u8));
        return status;
    }
    if (!(!((*(dp_ctx)).pdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP Pdev is NULL\0".as_ptr()) as *const u8), ((b"dp_pdev_obj_destroy_notification\0".as_ptr()) as *const u8));
    }
    (*(dp_ctx)).pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    return status;
}

// source line 1692
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_psoc_obj_create_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = gp_dp_ctx;
    let mut status: u32 = wlan_objmgr_psoc_component_obj_attach(psoc, (((46 as i32)) as u32), ((dp_ctx) as *mut core::ffi::c_void), (0 as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach psoc component obj\0".as_ptr()) as *const u8), ((b"dp_psoc_obj_create_notification\0".as_ptr()) as *const u8));
        return status;
    }
    (*(dp_ctx)).psoc = psoc;
    dp_cfg_init(dp_ctx);
    target_if_dp_register_tx_ops((((&raw mut (*(dp_ctx)).sb_ops)) as *mut wlan_dp_psoc_sb_ops));
    target_if_dp_register_rx_ops((((&raw mut (*(dp_ctx)).nb_ops)) as *mut wlan_dp_psoc_nb_ops));
    return status;
}

// source line 1714
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_psoc_obj_destroy_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut status: u32 = 0 as u32;
    dp_ctx = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc priv is NULL\0".as_ptr()) as *const u8), ((b"dp_psoc_obj_destroy_notification\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = wlan_objmgr_psoc_component_obj_detach(psoc, (((46 as i32)) as u32), ((dp_ctx) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to detach psoc component obj\0".as_ptr()) as *const u8), ((b"dp_psoc_obj_destroy_notification\0".as_ptr()) as *const u8));
        return status;
    }
    dp_reset_all_intfs_connectivity_stats(dp_ctx);
    return status;
}

// source line 1738
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_attach_ctx(mut dp_ctx: *mut wlan_dp_psoc_context) {
    if !(gp_dp_ctx).is_null() {
        __qdf_trace_noop((((69 as i32)) as u32), ((b"already attached global dp ctx\0".as_ptr()) as *const u8));
    }
    gp_dp_ctx = dp_ctx;
}

// source line 1745
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_detach_ctx() {
    if (!(!(gp_dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: global dp ctx is already detached\0".as_ptr()) as *const u8), ((b"dp_detach_ctx\0".as_ptr()) as *const u8));
        return;
    }
    gp_dp_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
}

// source line 1754
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_get_context() -> *mut wlan_dp_psoc_context {
    return gp_dp_ctx;
}

// source line 1775
unsafe extern "C" fn dp_hex_string_to_u16_array(mut str: *mut u8, mut int_array: *mut u16, mut len: *mut u8, mut int_array_max_len: u8) -> u32 {
    let mut s: *mut u8 = str;
    let mut val: u32 = (0 as u32);
    if (((((!(!(str).is_null()))) || ((!(!(int_array).is_null()))))) || ((!(!(len).is_null())))) {
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((69 as i32)) as u32), ((b"str %pK intArray %pK intArrayMaxLen %d\0".as_ptr()) as *const u8), s, int_array, ((int_array_max_len) as i32));
    (*(len)) = (0 as u8);
    '__kf_loop_1: while ((!(s).is_null()) && ((((((*(len))) as i32)) < (((int_array_max_len) as i32))))) {
        if ((sscanf(((s) as *const u8), ((b"%x\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32))) == ((1 as i32))) {
            (*(int_array).wrapping_offset(((*(len))) as isize)) = ((val) as u16);
            __qdf_trace_noop((((69 as i32)) as u32), ((b"s %pK val %x intArray[%d]=0x%x\0".as_ptr()) as *const u8), s, val, (((*(len))) as i32), (((*(int_array).wrapping_offset(((*(len))) as isize))) as i32));
            { let __lp = (len) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u8)); *__lp = __nv; __nv };
        }
        s = strpbrk(((s) as *const u8), ((b" \0".as_ptr()) as *const u8));
        if !(s).is_null() {
            { let __old = s; let __nv = (__old).wrapping_offset(1); s = __nv; __old };
        }
    }
    return (0 as u32);
}

// source line 1818
unsafe extern "C" fn dp_get_interface(mut dp_ctx: *mut wlan_dp_psoc_context, mut mode: u32) -> *mut wlan_dp_intf {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_intf_next: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    {
        { { { qdf_spin_lock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock), ((b"dp_get_interface\0".as_ptr()) as *const u8)); dp_get_front_intf_no_lock(dp_ctx, (((&raw mut (dp_intf))) as *mut *mut wlan_dp_intf)) }; dp_get_next_intf_no_lock(dp_ctx, dp_intf, (((&raw mut (dp_intf_next))) as *mut *mut wlan_dp_intf)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { qdf_spin_lock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock), ((b"dp_get_interface\0".as_ptr()) as *const u8)); { let __v: *mut wlan_dp_intf = dp_intf_next; dp_intf = __v; __v } }; dp_get_next_intf_no_lock(dp_ctx, dp_intf, (((&raw mut (dp_intf_next))) as *mut *mut wlan_dp_intf)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock)) }; }
            if !((!((!(!(dp_intf).is_null()))))) { break '__kf_loop_1; }
            if (!(!(dp_intf).is_null())) {
                continue '__kf_loop_1;
            }
            if (((*(dp_intf)).device_mode) == (mode)) {
                return dp_intf;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
}

// source line 1835
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_send_rps_ind(mut dp_intf: *mut wlan_dp_intf) {
    let mut i: i32 = 0 as i32;
    let mut cpu_map_list_len: u8 = 0 as u8;
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut rps_data: wlan_rps_data = core::mem::zeroed::<wlan_rps_data>();
    let mut cds_cfg: *mut cds_config_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cds_config_info);
    '__lbl_err: {
        cpu_map_list_len = (0 as u8);
        dp_ctx = (*(dp_intf)).dp_ctx;
        cds_cfg = cds_get_ini_config();
        if (!(!(cds_cfg).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cds_cfg is NULL\0".as_ptr()) as *const u8), ((b"dp_send_rps_ind\0".as_ptr()) as *const u8));
            return;
        }
        (rps_data).num_queues = (((5 as i32)) as u16);
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: cpu_map_list '%s'\0".as_ptr()) as *const u8), ((b"dp_send_rps_ind\0".as_ptr()) as *const u8), (((&raw mut ((*(dp_ctx)).dp_cfg).cpu_map_list)) as *mut u8));
        if (!((strlen((((((&raw mut ((*(dp_ctx)).dp_cfg).cpu_map_list)) as *mut u8)) as *const u8))) != 0)) {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: no cpu map list found\0".as_ptr()) as *const u8), ((b"dp_send_rps_ind\0".as_ptr()) as *const u8));
            break '__lbl_err;
        }
        if (((0 as u32)) != (dp_hex_string_to_u16_array((((&raw mut ((*(dp_ctx)).dp_cfg).cpu_map_list)) as *mut u8), (((&raw mut (rps_data).cpu_map_list)) as *mut u16), (((&raw mut (cpu_map_list_len))) as *mut u8), (((6 as i32)) as u8)))) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid cpu map list\0".as_ptr()) as *const u8), ((b"dp_send_rps_ind\0".as_ptr()) as *const u8));
            break '__lbl_err;
        }
        (rps_data).num_queues = (((if ((((cpu_map_list_len) as i32)) < ((((rps_data).num_queues) as i32))) { ((cpu_map_list_len) as i32) } else { (((rps_data).num_queues) as i32) })) as u16);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((rps_data).num_queues) as i32)))) { break '__kf_loop_1; }
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: cpu_map_list[%d] = 0x%x\0".as_ptr()) as *const u8), ((b"dp_send_rps_ind\0".as_ptr()) as *const u8), i, (((*((((&raw mut (rps_data).cpu_map_list)) as *mut u16)).wrapping_offset((i) as isize))) as i32));
            }
        }
        sized_strscpy((((&raw mut (rps_data).ifname)) as *mut u8), ((qdf_netdev_get_devname((*(dp_intf)).dev)) as *const u8), (16 as u64));
        ((((*(dp_ctx)).dp_ops).dp_send_svc_nlink_msg).unwrap_unchecked())(cds_get_radio_index(), (266 as i32), (((((&raw mut (rps_data))) as *mut wlan_rps_data)) as *mut core::ffi::c_void), (((30u64)) as i32));
        (*(cds_cfg)).rps_enabled = ((1 as i32)) != 0;
        return;
    } // label: err
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Wrong RPS configuration. enabling rx_thread\0".as_ptr()) as *const u8), ((b"dp_send_rps_ind\0".as_ptr()) as *const u8));
    (*(cds_cfg)).rps_enabled = ((0 as i32)) != 0;
}

// source line 1892
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_try_send_rps_ind(mut vdev: *mut wlan_objmgr_vdev) {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dp link is NULL\0".as_ptr()) as *const u8), ((b"dp_try_send_rps_ind\0".as_ptr()) as *const u8));
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    if (*((*(dp_intf)).dp_ctx)).rps {
        dp_send_rps_ind(dp_intf);
    }
}

// source line 1907
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_send_rps_disable_ind(mut dp_intf: *mut wlan_dp_intf) {
    let mut rps_data: wlan_rps_data = core::mem::zeroed::<wlan_rps_data>();
    let mut cds_cfg: *mut cds_config_info = cds_get_ini_config();
    if (!(!(cds_cfg).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cds_cfg is NULL\0".as_ptr()) as *const u8), ((b"dp_send_rps_disable_ind\0".as_ptr()) as *const u8));
        return;
    }
    (rps_data).num_queues = (((5 as i32)) as u16);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Set cpu_map_list 0\0".as_ptr()) as *const u8), ((b"dp_send_rps_disable_ind\0".as_ptr()) as *const u8));
    qdf_mem_zero((((((&raw mut (rps_data).cpu_map_list)) as *mut [u16; 6])) as *mut core::ffi::c_void), (((12u64)) as u32));
    sized_strscpy((((&raw mut (rps_data).ifname)) as *mut u8), ((qdf_netdev_get_devname((*(dp_intf)).dev)) as *const u8), (16 as u64));
    ((((*((*(dp_intf)).dp_ctx)).dp_ops).dp_send_svc_nlink_msg).unwrap_unchecked())(cds_get_radio_index(), (266 as i32), (((((&raw mut (rps_data))) as *mut wlan_rps_data)) as *mut core::ffi::c_void), (((30u64)) as i32));
    (*(cds_cfg)).rps_enabled = ((0 as i32)) != 0;
}

// source line 1935
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_set_rps(mut vdev_id: u8, mut enable: bool) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    dp_ctx = dp_get_context();
    if (!(!(dp_ctx).is_null())) {
        return;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(dp_ctx)).psoc, vdev_id, (((97 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return;
    }
    dp_link = dp_get_vdev_priv_obj(vdev);
    if (!(!(dp_link).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((97 as i32)) as u32));
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link not found for vdev_id: %d\0".as_ptr()) as *const u8), ((b"dp_set_rps\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Set RPS to %d for vdev_id %d\0".as_ptr()) as *const u8), ((b"dp_set_rps\0".as_ptr()) as *const u8), ((enable) as i32), ((vdev_id) as i32));
    if (!((*(dp_ctx)).rps)) {
        if enable {
            dp_send_rps_ind(dp_intf);
        } else {
            dp_send_rps_disable_ind(dp_intf);
        }
    }
    wlan_objmgr_vdev_release_ref(vdev, (((97 as i32)) as u32));
}

// source line 1971
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_set_rx_mode_rps(mut enable: bool) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut cds_cfg: *mut cds_config_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cds_config_info);
    dp_ctx = dp_get_context();
    cds_cfg = cds_get_ini_config();
    if (((!(!(dp_ctx).is_null()))) || ((!(!(cds_cfg).is_null())))) {
        return;
    }
    dp_intf = dp_get_interface(dp_ctx, (((1 as i32)) as u32));
    if (!(!(dp_intf).is_null())) {
        return;
    }
    if (((!((*((*(dp_intf)).dp_ctx)).rps))) && (((((*(cds_cfg)).uc_offload_enabled) as i32)) != 0)) {
        if (((((enable) as i32)) != 0) && ((!((*(cds_cfg)).rps_enabled)))) {
            dp_send_rps_ind(dp_intf);
        } else {
            if (((!(enable))) && (((((*(cds_cfg)).rps_enabled) as i32)) != 0)) {
                dp_send_rps_disable_ind(dp_intf);
            }
        }
    }
}

// source line 1994
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_set_rps_cpu_mask(mut dp_ctx: *mut wlan_dp_psoc_context) {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_intf_next: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    {
        { { { qdf_spin_lock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock), ((b"dp_set_rps_cpu_mask\0".as_ptr()) as *const u8)); dp_get_front_intf_no_lock(dp_ctx, (((&raw mut (dp_intf))) as *mut *mut wlan_dp_intf)) }; dp_get_next_intf_no_lock(dp_ctx, dp_intf, (((&raw mut (dp_intf_next))) as *mut *mut wlan_dp_intf)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { qdf_spin_lock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock), ((b"dp_set_rps_cpu_mask\0".as_ptr()) as *const u8)); { let __v: *mut wlan_dp_intf = dp_intf_next; dp_intf = __v; __v } }; dp_get_next_intf_no_lock(dp_ctx, dp_intf, (((&raw mut (dp_intf_next))) as *mut *mut wlan_dp_intf)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock)) }; }
            if !((!((!(!(dp_intf).is_null()))))) { break '__kf_loop_1; }
            if (!(!(dp_intf).is_null())) {
                continue '__kf_loop_1;
            }
            dp_send_rps_ind(dp_intf);
        }
    }
}

// source line 2007
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_try_set_rps_cpu_mask(mut psoc: *mut wlan_objmgr_psoc) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dp context is NULL\0".as_ptr()) as *const u8), ((b"dp_try_set_rps_cpu_mask\0".as_ptr()) as *const u8));
        return;
    }
    if (*(dp_ctx)).dynamic_rps {
        dp_set_rps_cpu_mask(dp_ctx);
    }
}

// source line 2020
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_clear_rps_cpu_mask(mut dp_ctx: *mut wlan_dp_psoc_context) {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_intf_next: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    {
        { { { qdf_spin_lock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock), ((b"dp_clear_rps_cpu_mask\0".as_ptr()) as *const u8)); dp_get_front_intf_no_lock(dp_ctx, (((&raw mut (dp_intf))) as *mut *mut wlan_dp_intf)) }; dp_get_next_intf_no_lock(dp_ctx, dp_intf, (((&raw mut (dp_intf_next))) as *mut *mut wlan_dp_intf)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { qdf_spin_lock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock), ((b"dp_clear_rps_cpu_mask\0".as_ptr()) as *const u8)); { let __v: *mut wlan_dp_intf = dp_intf_next; dp_intf = __v; __v } }; dp_get_next_intf_no_lock(dp_ctx, dp_intf, (((&raw mut (dp_intf_next))) as *mut *mut wlan_dp_intf)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock)) }; }
            if !((!((!(!(dp_intf).is_null()))))) { break '__kf_loop_1; }
            if (!(!(dp_intf).is_null())) {
                continue '__kf_loop_1;
            }
            dp_send_rps_disable_ind(dp_intf);
        }
    }
}

// source line 2033
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_get_arp_stats_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut rsp: *mut dp_rsp_stats) -> u32 {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((*(rsp)).vdev_id) as u8), (((97 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Can't get vdev by vdev_id:%d\0".as_ptr()) as *const u8), ((b"dp_get_arp_stats_event_handler\0".as_ptr()) as *const u8), (*(rsp)).vdev_id);
        return (((4 as i32)) as u32);
    }
    dp_link = dp_get_vdev_priv_obj(vdev);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link for vdev_id %d\0".as_ptr()) as *const u8), ((b"dp_get_arp_stats_event_handler\0".as_ptr()) as *const u8), (*(rsp)).vdev_id);
        wlan_objmgr_vdev_release_ref(vdev, (((97 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    dp_intf = (*(dp_link)).dp_intf;
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: rsp->arp_req_enqueue :%x\0".as_ptr()) as *const u8), ((b"dp_get_arp_stats_event_handler\0".as_ptr()) as *const u8), (*(rsp)).arp_req_enqueue);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: rsp->arp_req_tx_success :%x\0".as_ptr()) as *const u8), ((b"dp_get_arp_stats_event_handler\0".as_ptr()) as *const u8), (*(rsp)).arp_req_tx_success);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: rsp->arp_req_tx_failure :%x\0".as_ptr()) as *const u8), ((b"dp_get_arp_stats_event_handler\0".as_ptr()) as *const u8), (*(rsp)).arp_req_tx_failure);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: rsp->arp_rsp_recvd :%x\0".as_ptr()) as *const u8), ((b"dp_get_arp_stats_event_handler\0".as_ptr()) as *const u8), (*(rsp)).arp_rsp_recvd);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: rsp->out_of_order_arp_rsp_drop_cnt :%x\0".as_ptr()) as *const u8), ((b"dp_get_arp_stats_event_handler\0".as_ptr()) as *const u8), (*(rsp)).out_of_order_arp_rsp_drop_cnt);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: rsp->dad_detected :%x\0".as_ptr()) as *const u8), ((b"dp_get_arp_stats_event_handler\0".as_ptr()) as *const u8), (*(rsp)).dad_detected);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: rsp->connect_status :%x\0".as_ptr()) as *const u8), ((b"dp_get_arp_stats_event_handler\0".as_ptr()) as *const u8), (*(rsp)).connect_status);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: rsp->ba_session_establishment_status :%x\0".as_ptr()) as *const u8), ((b"dp_get_arp_stats_event_handler\0".as_ptr()) as *const u8), (*(rsp)).ba_session_establishment_status);
    (((*(dp_intf)).dp_stats).arp_stats).rx_fw_cnt = (((*(rsp)).arp_rsp_recvd) as u16);
    { let __lp = ((&raw mut (*(dp_intf)).dad)) as *mut bool; let __old = *__lp; let __nv = (__old | (((*(rsp)).dad_detected) != 0)); *__lp = __nv; __nv };
    (*(dp_intf)).con_status = ((*(rsp)).connect_status) != 0;
    if (*(rsp)).connect_stats_present {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: rsp->tcp_ack_recvd :%x\0".as_ptr()) as *const u8), ((b"dp_get_arp_stats_event_handler\0".as_ptr()) as *const u8), (*(rsp)).tcp_ack_recvd);
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: rsp->icmpv4_rsp_recvd :%x\0".as_ptr()) as *const u8), ((b"dp_get_arp_stats_event_handler\0".as_ptr()) as *const u8), (*(rsp)).icmpv4_rsp_recvd);
        (((*(dp_intf)).dp_stats).tcp_stats).rx_fw_cnt = (((*(rsp)).tcp_ack_recvd) as u16);
        (((*(dp_intf)).dp_stats).icmpv4_stats).rx_fw_cnt = (((*(rsp)).icmpv4_rsp_recvd) as u16);
    }
    wlan_objmgr_vdev_release_ref(vdev, (((97 as i32)) as u32));
    return (0 as u32);
}

// source line 2127
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __dp_objmgr_get_vdev_by_user(mut dp_link: *mut wlan_dp_link, mut id: u32, mut func: *const u8) -> *mut wlan_objmgr_vdev {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    if (!(!(dp_link).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    qdf_spin_lock_bh((((&raw mut (*(dp_link)).vdev_lock)) as *mut qdf_spinlock), ((b"__dp_objmgr_get_vdev_by_user\0".as_ptr()) as *const u8));
    vdev = (*(dp_link)).vdev;
    if !(vdev).is_null() {
        status = wlan_objmgr_vdev_try_get_ref(vdev, id);
        if (((0 as u32)) != (status)) {
            vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(dp_link)).vdev_lock)) as *mut qdf_spinlock));
    if (!(!(vdev).is_null())) {
        __qdf_trace_noop((((69 as i32)) as u32), ((b"VDEV is NULL (via %s, id %d)\0".as_ptr()) as *const u8), func, id);
    }
    return vdev;
}

// source line 2153
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __dp_objmgr_put_vdev_by_user(mut vdev: *mut wlan_objmgr_vdev, mut id: u32, mut func: *const u8) {
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is NULL (via %s, id %d)\0".as_ptr()) as *const u8), ((b"__dp_objmgr_put_vdev_by_user\0".as_ptr()) as *const u8), func, id);
        return;
    }
    wlan_objmgr_vdev_release_ref(vdev, id);
}

// source line 2165
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_is_data_stall_event_enabled(mut evt: u32) -> bool {
    let mut bitmap: u32 = cdp_cfg_get(((__cds_get_context((((71 as i32)) as u32), ((b"dp_is_data_stall_event_enabled\0".as_ptr()) as *const u8))) as *mut cdp_soc_t), (0 as u32));
    if (((((((bitmap) as u64)) & ((1 as u64)))) != 0) || ((((bitmap) & (evt))) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2178
#[inline(always)]
unsafe extern "C" fn wlan_dp_rx_fisa_attach_target(mut dp_ctx: *mut wlan_dp_psoc_context) -> u32 {
    let mut status: u32 = dp_rx_fst_target_config(dp_ctx);
    if ((((status) != ((0 as u32)))) && (((status) != ((((11 as i32)) as u32))))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send htt fst setup config message to target\0".as_ptr()) as *const u8), ((b"wlan_dp_rx_fisa_attach_target\0".as_ptr()) as *const u8));
        return status;
    }
    if ((status) == ((((11 as i32)) as u32))) {
        return (0 as u32);
    }
    if ((status) == ((0 as u32))) {
        status = dp_rx_fisa_config(dp_ctx);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send htt FISA config message to target\0".as_ptr()) as *const u8), ((b"wlan_dp_rx_fisa_attach_target\0".as_ptr()) as *const u8));
            return status;
        }
    }
    return status;
}

// source line 2205
#[inline(always)]
unsafe extern "C" fn wlan_dp_rx_fisa_attach(mut dp_ctx: *mut wlan_dp_psoc_context) -> u32 {
    return dp_rx_fst_attach(dp_ctx);
}

// source line 2210
#[inline(always)]
unsafe extern "C" fn wlan_dp_rx_fisa_detach(mut dp_ctx: *mut wlan_dp_psoc_context) {
    dp_rx_fst_detach(dp_ctx);
    return;
}

// source line 2216
#[inline(always)]
unsafe extern "C" fn wlan_dp_rx_fisa_cmem_attach(mut dp_ctx: *mut wlan_dp_psoc_context) {
    (*(dp_ctx)).fst_cmem_base = cdp_get_fst_cem_base((*(dp_ctx)).cdp_soc, (((16384 as i32)) as u64));
}

// source line 2223
#[inline(always)]
unsafe extern "C" fn wlan_dp_fisa_suspend(mut dp_ctx: *mut wlan_dp_psoc_context) -> u32 {
    dp_suspend_fse_cache_flush(dp_ctx);
    dp_rx_fst_update_pm_suspend_status(dp_ctx, ((1 as i32)) != 0);
    return (0 as u32);
}

// source line 2232
#[inline(always)]
unsafe extern "C" fn wlan_dp_fisa_resume(mut dp_ctx: *mut wlan_dp_psoc_context) -> u32 {
    dp_resume_fse_cache_flush(dp_ctx);
    dp_rx_fst_update_pm_suspend_status(dp_ctx, ((0 as i32)) != 0);
    dp_rx_fst_requeue_wq(dp_ctx);
    return (0 as u32);
}

// source line 2277
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_link_cdp_vdev_delete_notification(mut context: *mut ol_osif_vdev_t, mut cdp_vdev: *mut cdp_vdev) {
    let mut dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut tmp_dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut found: u8 = 0 as u8;
    '__lbl_exit: {
        dp_link = ((context) as *mut wlan_dp_link);
        dp_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
        found = (0 as u8);
        if (((!(!(dp_link).is_null()))) || ((((*(dp_link)).magic) != ((((6864700102251466315 as i64)) as u64))))) {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: dp_link %pK magic 0x%llx\0".as_ptr()) as *const u8), ((b"wlan_dp_link_cdp_vdev_delete_notification\0".as_ptr()) as *const u8), dp_link, (if !(dp_link).is_null() { (*(dp_link)).magic } else { (((3735936685 as u32)) as u64) }));
            return;
        }
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: dp_link %pK id %d mac (%pM)\0".as_ptr()) as *const u8), ((b"wlan_dp_link_cdp_vdev_delete_notification\0".as_ptr()) as *const u8), dp_link, (((*(dp_link)).link_id) as i32), (((&raw mut ((*(dp_link)).mac_addr).bytes)) as *mut u8));
        dp_ctx = dp_get_context();
        qdf_spin_lock_bh((((&raw mut (*(dp_ctx)).dp_link_del_lock)) as *mut qdf_spinlock), ((b"wlan_dp_link_cdp_vdev_delete_notification\0".as_ptr()) as *const u8));
        if wlan_dp_link_check_cdp_vdev(dp_link, cdp_vdev) {
            if ((((*(cdp_vdev)).cdp_vdev_list_elem).tqe_next) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_vdev))) {
                ((*(((*(cdp_vdev)).cdp_vdev_list_elem).tqe_next)).cdp_vdev_list_elem).tqe_prev = ((*(cdp_vdev)).cdp_vdev_list_elem).tqe_prev;
            } else {
                (*((((&raw mut (*(dp_link)).cdp_vdev_list)) as *mut __anon_rec_2dd3c106a710))).tqh_last = ((*(cdp_vdev)).cdp_vdev_list_elem).tqe_prev;
            }
            (*(((*(cdp_vdev)).cdp_vdev_list_elem).tqe_prev)) = ((*(cdp_vdev)).cdp_vdev_list_elem).tqe_next;
            {
                ((*(cdp_vdev)).cdp_vdev_list_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_vdev);
            }
            {
                ((*(cdp_vdev)).cdp_vdev_list_elem).tqe_prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut cdp_vdev);
            }
        } else {
            {
                { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"0\0".as_ptr()) as *mut u8), ((b"wlan_dp_link_cdp_vdev_delete_notification\0".as_ptr()) as *const u8), ((b"components/dp/core/src/wlan_dp_main.c\0".as_ptr()) as *mut u8), (2303 as i32)) };
                dump_stack();
                {
                    {
                    }
                }
            }
        }
        if (((((*((((&raw mut (*(dp_link)).cdp_vdev_list)) as *mut __anon_rec_2dd3c106a710))).tqh_first) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_vdev)))) && (((((*(dp_link)).destroyed) as i32)) != 0)) {
            {
                tmp_dp_link = (*((((&raw mut (*(dp_ctx)).inactive_dp_link_list)) as *mut __anon_rec_b35f47ca2526))).tqh_first;
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut wlan_dp_link = ((*(tmp_dp_link)).inactive_list_elem).tqe_next; tmp_dp_link = __v; __v }; }
                    if !(!(tmp_dp_link).is_null()) { break '__kf_loop_1; }
                    if ((tmp_dp_link) == (dp_link)) {
                        found = (((1 as i32)) as u8);
                        break '__kf_loop_1;
                    }
                }
            }
            if (found) != 0 {
                if ((((*(dp_link)).inactive_list_elem).tqe_next) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link))) {
                    ((*(((*(dp_link)).inactive_list_elem).tqe_next)).inactive_list_elem).tqe_prev = ((*(dp_link)).inactive_list_elem).tqe_prev;
                } else {
                    (*((((&raw mut (*(dp_ctx)).inactive_dp_link_list)) as *mut __anon_rec_b35f47ca2526))).tqh_last = ((*(dp_link)).inactive_list_elem).tqe_prev;
                }
                (*(((*(dp_link)).inactive_list_elem).tqe_prev)) = ((*(dp_link)).inactive_list_elem).tqe_next;
                {
                    ((*(dp_link)).inactive_list_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
                }
                {
                    ((*(dp_link)).inactive_list_elem).tqe_prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut wlan_dp_link);
                }
            } else {
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: dp_link %pK release skipped\0".as_ptr()) as *const u8), ((b"wlan_dp_link_cdp_vdev_delete_notification\0".as_ptr()) as *const u8), dp_link);
                break '__lbl_exit;
            }
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Free dp_link %pK id %d (%pM)\0".as_ptr()) as *const u8), ((b"wlan_dp_link_cdp_vdev_delete_notification\0".as_ptr()) as *const u8), dp_link, (((*(dp_link)).link_id) as i32), (((&raw mut ((*(dp_link)).mac_addr).bytes)) as *mut u8));
            (*(dp_link)).magic = (0 as u64);
            __qdf_mem_free(((dp_link) as *mut core::ffi::c_void));
        }
    } // label: exit
    qdf_spin_unlock_bh((((&raw mut (*(dp_ctx)).dp_link_del_lock)) as *mut qdf_spinlock));
}

// source line 2337
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __wlan_dp_runtime_suspend(mut soc: *mut cdp_soc_t, mut pdev_id: u8) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut status: u32 = 0 as u32;
    dp_ctx = dp_get_context();
    status = cdp_runtime_suspend(soc, pdev_id);
    if (((0 as u32)) != (status)) {
        return status;
    }
    status = wlan_dp_fisa_suspend(dp_ctx);
    return status;
}

// source line 2352
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __wlan_dp_runtime_resume(mut soc: *mut cdp_soc_t, mut pdev_id: u8) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut status: u32 = 0 as u32;
    dp_ctx = dp_get_context();
    status = cdp_runtime_resume(soc, pdev_id);
    if (((0 as u32)) != (status)) {
        return status;
    }
    status = wlan_dp_fisa_resume(dp_ctx);
    return status;
}

// source line 2367
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __wlan_dp_bus_suspend(mut soc: *mut cdp_soc_t, mut pdev_id: u8) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut status: u32 = 0 as u32;
    dp_ctx = dp_get_context();
    status = cdp_bus_suspend(soc, pdev_id);
    if (((0 as u32)) != (status)) {
        return status;
    }
    status = wlan_dp_fisa_suspend(dp_ctx);
    if (((0 as u32)) != (status)) {
        return status;
    }
    return status;
}

// source line 2385
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __wlan_dp_bus_resume(mut soc: *mut cdp_soc_t, mut pdev_id: u8) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut status: u32 = 0 as u32;
    dp_ctx = dp_get_context();
    status = cdp_bus_resume(soc, pdev_id);
    if (((0 as u32)) != (status)) {
        return status;
    }
    status = wlan_dp_fisa_resume(dp_ctx);
    if (((0 as u32)) != (status)) {
        return status;
    }
    return status;
}

// source line 2403
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_txrx_soc_attach(mut params: *mut dp_txrx_soc_attach_params, mut is_wifi3_0_target: *mut bool) -> *mut core::ffi::c_void {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut dp_soc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut hif_context: *mut hif_opaque_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_opaque_softc);
    let mut htc_ctx: *mut opaque_htc_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_htc_handle);
    let mut qdf_ctx: *mut __qdf_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_device);
    '__lbl_err_soc_detach: {
        dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        htc_ctx = ((__cds_get_context((((62 as i32)) as u32), ((b"wlan_dp_txrx_soc_attach\0".as_ptr()) as *const u8))) as *mut opaque_htc_handle);
        qdf_ctx = ((__cds_get_context((((64 as i32)) as u32), ((b"wlan_dp_txrx_soc_attach\0".as_ptr()) as *const u8))) as *mut __qdf_device);
        dp_ctx = dp_get_context();
        hif_context = ((__cds_get_context((((61 as i32)) as u32), ((b"wlan_dp_txrx_soc_attach\0".as_ptr()) as *const u8))) as *mut hif_opaque_softc);
        if (((((((((((21 as i32)) as u32)) == ((*(params)).target_type))) || ((((((23 as i32)) as u32)) == ((*(params)).target_type))))) || ((((((27 as i32)) as u32)) == ((*(params)).target_type))))) || ((((((28 as i32)) as u32)) == ((*(params)).target_type)))) {
            dp_soc = ((cdp_soc_attach((((65533 as i32)) as u16), hif_context, (((*(params)).target_psoc) as *mut cdp_ctrl_objmgr_psoc), htc_ctx, qdf_ctx, (*(params)).dp_ol_if_ops)) as *mut core::ffi::c_void);
            if !(dp_soc).is_null() {
                if (!(!(cdp_soc_init(((dp_soc) as *mut cdp_soc_t), (((65533 as i32)) as u16), ((hif_context) as *mut core::ffi::c_void), (((*(params)).target_psoc) as *mut cdp_ctrl_objmgr_psoc), htc_ctx, qdf_ctx, (*(params)).dp_ol_if_ops)).is_null())) {
                    break '__lbl_err_soc_detach;
                }
            }
            (*(is_wifi3_0_target)) = ((1 as i32)) != 0;
        } else {
            if (((((((((((*(params)).target_type) == ((((31 as i32)) as u32)))) || ((((*(params)).target_type) == ((((34 as i32)) as u32)))))) || ((((*(params)).target_type) == ((((37 as i32)) as u32)))))) || ((((*(params)).target_type) == ((((40 as i32)) as u32)))))) || ((((*(params)).target_type) == ((((42 as i32)) as u32))))) {
                dp_soc = ((cdp_soc_attach((((45054 as i32)) as u16), hif_context, (((*(params)).target_psoc) as *mut cdp_ctrl_objmgr_psoc), htc_ctx, qdf_ctx, (*(params)).dp_ol_if_ops)) as *mut core::ffi::c_void);
                if !(dp_soc).is_null() {
                    if (!(!(cdp_soc_init(((dp_soc) as *mut cdp_soc_t), (((45054 as i32)) as u16), ((hif_context) as *mut core::ffi::c_void), (((*(params)).target_psoc) as *mut cdp_ctrl_objmgr_psoc), htc_ctx, qdf_ctx, (*(params)).dp_ol_if_ops)).is_null())) {
                        break '__lbl_err_soc_detach;
                    }
                }
                (*(is_wifi3_0_target)) = ((1 as i32)) != 0;
            } else {
                if (((*(params)).target_type) == ((((38 as i32)) as u32))) {
                    dp_soc = ((cdp_soc_attach((((49136 as i32)) as u16), hif_context, (((*(params)).target_psoc) as *mut cdp_ctrl_objmgr_psoc), htc_ctx, qdf_ctx, (*(params)).dp_ol_if_ops)) as *mut core::ffi::c_void);
                    if !(dp_soc).is_null() {
                        if (!(!(cdp_soc_init(((dp_soc) as *mut cdp_soc_t), (((49136 as i32)) as u16), ((hif_context) as *mut core::ffi::c_void), (((*(params)).target_psoc) as *mut cdp_ctrl_objmgr_psoc), htc_ctx, qdf_ctx, (*(params)).dp_ol_if_ops)).is_null())) {
                            break '__lbl_err_soc_detach;
                        }
                    }
                    (*(is_wifi3_0_target)) = ((1 as i32)) != 0;
                } else {
                    dp_soc = ((cdp_soc_attach((((57069 as i32)) as u16), hif_context, (((*(params)).target_psoc) as *mut cdp_ctrl_objmgr_psoc), htc_ctx, qdf_ctx, (*(params)).dp_ol_if_ops)) as *mut core::ffi::c_void);
                }
            }
        }
        if (!(!(dp_soc).is_null())) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        }
        (*(dp_ctx)).cdp_soc = ((dp_soc) as *mut cdp_soc_t);
        wlan_dp_rx_fisa_cmem_attach(dp_ctx);
        wlan_dp_svc_init(dp_ctx);
        wlan_dp_resource_mgr_attach(dp_ctx);
        return dp_soc;
    } // label: err_soc_detach
    cdp_soc_detach(((dp_soc) as *mut cdp_soc_t));
    dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return dp_soc;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 2481
#[inline(always)]
unsafe extern "C" fn wlan_dp_check_inactive_dp_links(mut dp_ctx: *mut wlan_dp_psoc_context) {
    if (((*((((&raw mut (*(dp_ctx)).inactive_dp_link_list)) as *mut __anon_rec_b35f47ca2526))).tqh_first) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link))) {
        return;
    }
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Inactive dp links still present!\0".as_ptr()) as *const u8), ((b"wlan_dp_check_inactive_dp_links\0".as_ptr()) as *const u8));
}

// source line 2490
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_txrx_soc_detach(mut soc: *mut cdp_soc_t) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_get_context();
    wlan_dp_resource_mgr_detach(dp_ctx);
    cdp_soc_deinit(soc);
    wlan_dp_check_inactive_dp_links(dp_ctx);
    cdp_soc_detach(soc);
    wlan_dp_svc_deinit(dp_ctx);
    (*(dp_ctx)).cdp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_soc_t);
}

// source line 2502
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_txrx_attach_target(mut soc: *mut cdp_soc_t, mut pdev_id: u8) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut qdf_status: u32 = 0 as u32;
    let mut errno: i32 = 0 as i32;
    '__lbl_err_soc_detach_target: {
        dp_ctx = dp_get_context();
        qdf_status = cdp_soc_attach_target(soc);
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach soc target; status:%d\0".as_ptr()) as *const u8), ((b"wlan_dp_txrx_attach_target\0".as_ptr()) as *const u8), qdf_status);
            return qdf_status;
        }
        qdf_status = wlan_dp_rx_fisa_attach_target(dp_ctx);
        if (((0 as u32)) != (qdf_status)) {
            return qdf_status;
        }
        errno = cdp_pdev_attach_target(soc, pdev_id);
        if (errno) != 0 {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach pdev target; errno:%d\0".as_ptr()) as *const u8), ((b"wlan_dp_txrx_attach_target\0".as_ptr()) as *const u8), errno);
            qdf_status = (((16 as i32)) as u32);
            break '__lbl_err_soc_detach_target;
        }
        return qdf_status;
    } // label: err_soc_detach_target
    return qdf_status;
    0 as u32
}

// source line 2534
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_txrx_pdev_attach(mut soc: *mut cdp_soc_t) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut pdev_params: cdp_pdev_attach_params = core::mem::zeroed::<cdp_pdev_attach_params>();
    let mut qdf_status: u32 = 0 as u32;
    '__lbl_fisa_attach_fail: {
        pdev_params = { let mut __init: cdp_pdev_attach_params = core::mem::zeroed();
__init.htc_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_htc_handle);
__init };
        dp_ctx = dp_get_context();
        (pdev_params).htc_handle = ((__cds_get_context((((62 as i32)) as u32), ((b"wlan_dp_txrx_pdev_attach\0".as_ptr()) as *const u8))) as *mut opaque_htc_handle);
        (pdev_params).qdf_osdev = ((__cds_get_context((((64 as i32)) as u32), ((b"wlan_dp_txrx_pdev_attach\0".as_ptr()) as *const u8))) as *mut __qdf_device);
        (pdev_params).pdev_id = (0 as u8);
        qdf_status = cdp_pdev_attach(((__cds_get_context((((71 as i32)) as u32), ((b"wlan_dp_txrx_pdev_attach\0".as_ptr()) as *const u8))) as *mut cdp_soc_t), (((&raw mut (pdev_params))) as *mut cdp_pdev_attach_params));
        if (((0 as u32)) != (qdf_status)) {
            return qdf_status;
        }
        qdf_status = wlan_dp_rx_fisa_attach(dp_ctx);
        if ((qdf_status) == ((((11 as i32)) as u32))) {
            qdf_status = (0 as u32);
        }
        if (((0 as u32)) != (qdf_status)) {
            break '__lbl_fisa_attach_fail;
        }
        wlan_dp_resource_mgr_set_req_resources((*(dp_ctx)).rsrc_mgr_ctx);
        return qdf_status;
    } // label: fisa_attach_fail
    wlan_dp_txrx_pdev_detach(((__cds_get_context((((71 as i32)) as u32), ((b"wlan_dp_txrx_pdev_attach\0".as_ptr()) as *const u8))) as *mut cdp_soc_t), (0 as u8), (0 as i32));
    return qdf_status;
    0 as u32
}

// source line 2569
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_txrx_pdev_detach(mut soc: *mut cdp_soc_t, mut pdev_id: u8, mut force: i32) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_get_context();
    wlan_dp_stc_detach(dp_ctx);
    wlan_dp_rx_fisa_detach(dp_ctx);
    return cdp_pdev_detach(soc, pdev_id, force);
}

// source line 2593
unsafe extern "C" fn dp_lpass_h2t_tx_complete(mut ctx: *mut core::ffi::c_void, mut pkt: *mut _HTC_PACKET) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Unexpected lpass tx complete trigger\0".as_ptr()) as *const u8), ((b"dp_lpass_h2t_tx_complete\0".as_ptr()) as *const u8));
}

// source line 2607
unsafe extern "C" fn dp_lpass_t2h_msg_handler(mut ctx: *mut core::ffi::c_void, mut pkt: *mut _HTC_PACKET) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Unexpected receive msg trigger for lpass service\0".as_ptr()) as *const u8), ((b"dp_lpass_t2h_msg_handler\0".as_ptr()) as *const u8));
}

// source line 2620
unsafe extern "C" fn dp_lpass_connect_htc_service(mut dp_direct_link_ctx: *mut dp_direct_link_context) -> u32 {
    let mut connect: htc_service_connect_req = { let mut __init: htc_service_connect_req = core::mem::zeroed();
__init.service_id = (0 as u16);
__init };
    let mut response: htc_service_connect_resp = { let mut __init: htc_service_connect_resp = core::mem::zeroed();
__init.pMetaData = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
__init };
    let mut htc_handle: *mut opaque_htc_handle = ((__cds_get_context((((62 as i32)) as u32), ((b"dp_lpass_connect_htc_service\0".as_ptr()) as *const u8))) as *mut opaque_htc_handle);
    let mut status: u32 = 0 as u32;
    if (!(!(htc_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    ((connect).EpCallbacks).pContext = ((dp_direct_link_ctx) as *mut core::ffi::c_void);
    ((connect).EpCallbacks).EpTxComplete = Some(dp_lpass_h2t_tx_complete);
    ((connect).EpCallbacks).EpRecv = Some(dp_lpass_t2h_msg_handler);
    { let __lp = ((&raw mut (connect).ConnectionFlags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u16))); *__lp = __nv; __nv };
    (connect).service_id = (((1792 as i32)) as u16);
    status = htc_connect_service(htc_handle, (((&raw mut (connect))) as *mut htc_service_connect_req), (((&raw mut (response))) as *mut htc_service_connect_resp));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: LPASS_DATA_MSG connect service failed\0".as_ptr()) as *const u8), ((b"dp_lpass_connect_htc_service\0".as_ptr()) as *const u8));
        return status;
    }
    (*(dp_direct_link_ctx)).lpass_ep_id = (response).Endpoint;
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: LPASS_DATA_MSG connect service successful\0".as_ptr()) as *const u8), ((b"dp_lpass_connect_htc_service\0".as_ptr()) as *const u8));
    return status;
}

// source line 2660
unsafe extern "C" fn dp_direct_link_refill_ring_init(mut direct_link_ctx: *mut dp_direct_link_context) -> u32 {
    let mut soc: *mut cdp_soc_t = ((__cds_get_context((((71 as i32)) as u32), ((b"dp_direct_link_refill_ring_init\0".as_ptr()) as *const u8))) as *mut cdp_soc_t);
    let mut pdev_id: u8 = 0 as u8;
    if (!(!(soc).is_null())) {
        return (((16 as i32)) as u32);
    }
    pdev_id = wlan_objmgr_pdev_get_pdev_id((*((*(direct_link_ctx)).dp_ctx)).pdev);
    (*(direct_link_ctx)).direct_link_refill_ring_hdl = dp_setup_direct_link_refill_ring(soc, pdev_id);
    if (!(!((*(direct_link_ctx)).direct_link_refill_ring_hdl).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Refill ring init for Direct Link failed\0".as_ptr()) as *const u8), ((b"dp_direct_link_refill_ring_init\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 2689
unsafe extern "C" fn dp_direct_link_refill_ring_deinit(mut dlink_ctx: *mut dp_direct_link_context) {
    let mut soc: *mut cdp_soc_t = ((__cds_get_context((((71 as i32)) as u32), ((b"dp_direct_link_refill_ring_deinit\0".as_ptr()) as *const u8))) as *mut cdp_soc_t);
    let mut pdev_id: u8 = 0 as u8;
    if (!(!(soc).is_null())) {
        return;
    }
    pdev_id = wlan_objmgr_pdev_get_pdev_id((*((*(dlink_ctx)).dp_ctx)).pdev);
    dp_destroy_direct_link_refill_ring(soc, pdev_id);
    (*(dlink_ctx)).direct_link_refill_ring_hdl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_srng);
}

// source line 2702
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_direct_link_init(mut dp_ctx: *mut wlan_dp_psoc_context) -> u32 {
    let mut dp_direct_link_ctx: *mut dp_direct_link_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_direct_link_context);
    let mut is_direct_link_fw_support: bool = false;
    let mut status: u32 = 0 as u32;
    is_direct_link_fw_support = pld_is_direct_link_supported((*((*(dp_ctx)).qdf_dev)).dev);
    if (((!(is_direct_link_fw_support))) || ((!(((*(dp_ctx)).dp_cfg).is_direct_link_enabled)))) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Direct Link is not supported FW cap:%d ini:%d\0".as_ptr()) as *const u8), ((b"dp_direct_link_init\0".as_ptr()) as *const u8), ((is_direct_link_fw_support) as i32), ((((*(dp_ctx)).dp_cfg).is_direct_link_enabled) as i32));
        return (0 as u32);
    }
    dp_direct_link_ctx = ((__qdf_mem_malloc((40u64), ((b"dp_direct_link_init\0".as_ptr()) as *const u8), (((2718 as i32)) as u32))) as *mut dp_direct_link_context);
    if (!(!(dp_direct_link_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate memory for DP Direct Link context\0".as_ptr()) as *const u8), ((b"dp_direct_link_init\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    (*(dp_direct_link_ctx)).dp_ctx = dp_ctx;
    status = dp_lpass_connect_htc_service(dp_direct_link_ctx);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to connect to LPASS data msg service\0".as_ptr()) as *const u8), ((b"dp_direct_link_init\0".as_ptr()) as *const u8));
        __qdf_mem_free(((dp_direct_link_ctx) as *mut core::ffi::c_void));
        return status;
    }
    status = dp_direct_link_refill_ring_init(dp_direct_link_ctx);
    if (((0 as u32)) != (status)) {
        __qdf_mem_free(((dp_direct_link_ctx) as *mut core::ffi::c_void));
        return status;
    }
    status = dp_wfds_init(dp_direct_link_ctx);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to initialize QMI for Direct Link\0".as_ptr()) as *const u8), ((b"dp_direct_link_init\0".as_ptr()) as *const u8));
        dp_direct_link_refill_ring_deinit((*(dp_ctx)).dp_direct_link_ctx);
        __qdf_mem_free(((dp_direct_link_ctx) as *mut core::ffi::c_void));
        return status;
    }
    qdf_mutex_create((((&raw mut (*(dp_ctx)).dp_direct_link_lock)) as *mut qdf_lock_s), ((b"dp_direct_link_init\0".as_ptr()) as *const u8), (2746 as i32));
    (*(dp_ctx)).dp_direct_link_ctx = dp_direct_link_ctx;
    return status;
}

// source line 2753
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_direct_link_deinit(mut dp_ctx: *mut wlan_dp_psoc_context, mut is_ssr: bool) {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    if (!(!((*(dp_ctx)).dp_direct_link_ctx).is_null())) {
        return;
    }
    {
        dp_get_front_intf_no_lock(dp_ctx, (((&raw mut (dp_intf))) as *mut *mut wlan_dp_intf));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { dp_get_next_intf_no_lock(dp_ctx, dp_intf, (((&raw mut (dp_intf))) as *mut *mut wlan_dp_intf)); }
            if !(!(dp_intf).is_null()) { break '__kf_loop_1; }
            if (((*(dp_intf)).device_mode) == ((((1 as i32)) as u32))) {
                dp_config_direct_link(dp_intf, ((0 as i32)) != 0, ((0 as i32)) != 0);
            }
        }
    }
    dp_wfds_deinit((*(dp_ctx)).dp_direct_link_ctx, is_ssr);
    dp_direct_link_refill_ring_deinit((*(dp_ctx)).dp_direct_link_ctx);
    qdf_mutex_destroy((((&raw mut (*(dp_ctx)).dp_direct_link_lock)) as *mut qdf_lock_s));
    __qdf_mem_free((((*(dp_ctx)).dp_direct_link_ctx) as *mut core::ffi::c_void));
    (*(dp_ctx)).dp_direct_link_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_direct_link_context);
}

// source line 2773
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_config_direct_link(mut dp_intf: *mut wlan_dp_intf, mut config_direct_link: bool, mut enable_low_latency: bool) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (*(dp_intf)).dp_ctx;
    let mut config: *mut direct_link_info = (((&raw mut (*(dp_intf)).direct_link_config)) as *mut direct_link_info);
    let mut dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut dp_link_next: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut htc_handle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut prev_ll: bool = false;
    let mut update_ll: bool = false;
    let mut vdev_param: cdp_config_param_t = { let mut __init: cdp_config_param_t = core::mem::zeroed();
__init.cdp_peer_param_nawds = ((0 as i32)) != 0;
__init };
    let mut status: u32 = 0 as u32;
    if (((!(!(dp_ctx).is_null()))) || ((!(!((*(dp_ctx)).psoc).is_null())))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP Handle is NULL\0".as_ptr()) as *const u8), ((b"dp_config_direct_link\0".as_ptr()) as *const u8));
        return (((9 as i32)) as u32);
    }
    if (!(!((*(dp_ctx)).dp_direct_link_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Direct link not enabled\0".as_ptr()) as *const u8), ((b"dp_config_direct_link\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    htc_handle = ((lmac_get_htc_hdl((*(dp_ctx)).psoc)) as *mut core::ffi::c_void);
    if (!(!(htc_handle).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HTC handle is NULL\0".as_ptr()) as *const u8), ((b"dp_config_direct_link\0".as_ptr()) as *const u8));
        return (((13 as i32)) as u32);
    }
    qdf_mutex_acquire((((&raw mut (*(dp_ctx)).dp_direct_link_lock)) as *mut qdf_lock_s));
    prev_ll = (*(config)).low_latency;
    update_ll = ((if (((config_direct_link) as i32)) != 0 { ((enable_low_latency) as i32) } else { ((prev_ll) as i32) })) != 0;
    (*(config)).config_set = config_direct_link;
    (*(config)).low_latency = enable_low_latency;
    {
        { { { qdf_spin_lock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock), ((b"dp_config_direct_link\0".as_ptr()) as *const u8)); dp_get_front_link_no_lock(dp_intf, (((&raw mut (dp_link))) as *mut *mut wlan_dp_link)) }; dp_get_next_link_no_lock(dp_intf, dp_link, (((&raw mut (dp_link_next))) as *mut *mut wlan_dp_link)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { qdf_spin_lock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock), ((b"dp_config_direct_link\0".as_ptr()) as *const u8)); { let __v: *mut wlan_dp_link = dp_link_next; dp_link = __v; __v } }; dp_get_next_link_no_lock(dp_intf, dp_link, (((&raw mut (dp_link_next))) as *mut *mut wlan_dp_link)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock)) }; }
            if !((!((!(!(dp_link).is_null()))))) { break '__kf_loop_1; }
            (vdev_param).cdp_vdev_tx_to_fw = config_direct_link;
            status = cdp_txrx_set_vdev_param(((wlan_psoc_get_dp_handle((*(dp_ctx)).psoc)) as *mut cdp_soc_t), (*(dp_link)).link_id, (((29 as i32)) as u32), vdev_param);
            if (((0 as u32)) != (status)) {
                break '__kf_loop_1;
            }
        }
    }
    if config_direct_link {
        if update_ll {
            hif_prevent_link_low_power_states(((htc_get_hif_device(((htc_handle) as *mut opaque_htc_handle))) as *mut hif_opaque_softc));
        } else {
            if prev_ll {
                hif_allow_link_low_power_states(((htc_get_hif_device(((htc_handle) as *mut opaque_htc_handle))) as *mut hif_opaque_softc));
            }
        }
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Direct link config set. Low link latency enabled: %d\0".as_ptr()) as *const u8), ((b"dp_config_direct_link\0".as_ptr()) as *const u8), ((enable_low_latency) as i32));
    } else {
        if update_ll {
            hif_allow_link_low_power_states(((htc_get_hif_device(((htc_handle) as *mut opaque_htc_handle))) as *mut hif_opaque_softc));
        }
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Direct link config cleared.\0".as_ptr()) as *const u8), ((b"dp_config_direct_link\0".as_ptr()) as *const u8));
    }
    qdf_mutex_release((((&raw mut (*(dp_ctx)).dp_direct_link_lock)) as *mut qdf_lock_s));
    return status;
}

// source line 2837
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_direct_link_handle_lpass_ssr_notif(mut dp_ctx: *mut wlan_dp_psoc_context) -> u32 {
    let mut dp_direct_link_ctx: *mut dp_direct_link_context = (*(dp_ctx)).dp_direct_link_ctx;
    if (!(dp_wfds_is_nmi_adsp_crash((*(dp_direct_link_ctx)).dl_wfds))) {
        return (0 as u32);
    }
    __qdf_trigger_self_recovery((((*(dp_ctx)).psoc) as *mut core::ffi::c_void), (((42 as i32)) as u32), ((b"dp_direct_link_handle_lpass_ssr_notif\0".as_ptr()) as *const u8), (((2845 as i32)) as u32));
    return (0 as u32);
}

// source line 2853
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_get_profile_info() -> *mut wlan_dp_memory_profile_info {
    return (((&raw mut (g_dp_profile_info))) as *mut wlan_dp_memory_profile_info);
}

// source line 2858
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_select_profile_cfg(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut info: pld_soc_info = { let mut __init: pld_soc_info = core::mem::zeroed();
__init.v_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
    let mut hw_cap_info: *mut pld_wlan_hw_cap_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pld_wlan_hw_cap_info);
    let mut qdf_dev: *mut __qdf_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_device);
    let mut apply_profile: bool = ((0 as i32)) != 0;
    let mut ret: i32 = 0 as i32;
    apply_profile = (*(cfg_psoc_get_values(psoc))).__CFG_DP_APPLY_MEM_PROFILE_internal;
    if (!(apply_profile)) {
        return (((11 as i32)) as u32);
    }
    qdf_dev = wlan_psoc_get_qdf_dev(psoc);
    if (!(!(qdf_dev).is_null())) {
        return (((16 as i32)) as u32);
    }
    ret = pld_get_soc_info((*(qdf_dev)).dev, (((&raw mut (info))) as *mut pld_soc_info));
    if (ret) != 0 {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: profile selection failed unable to H.W caps reason:%u\0".as_ptr()) as *const u8), ((b"wlan_dp_select_profile_cfg\0".as_ptr()) as *const u8), qdf_status_from_os_return(ret));
        return qdf_status_from_os_return(ret);
    }
    hw_cap_info = (((&raw mut (info).hw_cap_info)) as *mut pld_wlan_hw_cap_info);
    if (((((((*(hw_cap_info)).nss) == ((((1 as i32)) as u32)))) && ((((*(hw_cap_info)).bw) == ((((1 as i32)) as u32)))))) && ((((*(hw_cap_info)).qam) == ((((1 as i32)) as u32))))) {
        (g_dp_profile_info).is_selected = ((1 as i32)) != 0;
        (g_dp_profile_info).ctx = (((&raw mut (wlan_dp_1x1_he80_1kqam))) as *mut wlan_dp_memory_profile_ctx);
        (g_dp_profile_info).size = (((9 as u64)) as i32);
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: DP profile selected is 1x1_HE80_1KQAM based\0".as_ptr()) as *const u8), ((b"wlan_dp_select_profile_cfg\0".as_ptr()) as *const u8));
    }
    return (0 as u32);
}

// source line 2898
unsafe extern "C" fn wlan_dp_rx_refill_pool_cfg_sync_profile(mut cdp_soc: *mut cdp_soc_t, mut profile_ctx: *mut wlan_dp_memory_profile_ctx) {
    let mut val: cdp_config_param_t = core::mem::zeroed::<cdp_config_param_t>();
    let mut status: u32 = 0 as u32;
    let mut cur_val: i32 = 0 as i32;
    status = cdp_txrx_get_psoc_param(cdp_soc, (((19 as i32)) as u32), (((&raw mut (val))) as *mut cdp_config_param_t));
    if (((((0 as u32)) == (status))) && ((((((val).cdp_rx_refill_buf_pool_size) as u32)) != ((*(profile_ctx)).size)))) {
        cur_val = (val).cdp_rx_refill_buf_pool_size;
        (val).cdp_rx_refill_buf_pool_size = (((*(profile_ctx)).size) as i32);
        if (cdp_txrx_set_psoc_param(cdp_soc, (((19 as i32)) as u32), val)) != 0 {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to sync param type:%u\0".as_ptr()) as *const u8), ((b"wlan_dp_rx_refill_pool_cfg_sync_profile\0".as_ptr()) as *const u8), (*(profile_ctx)).param_type);
            return;
        }
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: current Rx refill pool size:%u synced with profile:%u\0".as_ptr()) as *const u8), ((b"wlan_dp_rx_refill_pool_cfg_sync_profile\0".as_ptr()) as *const u8), cur_val, (*(profile_ctx)).size);
    }
}

// source line 2928
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_soc_cfg_sync_profile(mut cdp_soc: *mut cdp_soc_t) {
    let mut profile_info: *mut wlan_dp_memory_profile_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_memory_profile_info);
    let mut profile_ctx: *mut wlan_dp_memory_profile_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_memory_profile_ctx);
    let mut val: cdp_config_param_t = { let mut __init: cdp_config_param_t = core::mem::zeroed();
__init.cdp_peer_param_nawds = ((0 as i32)) != 0;
__init };
    let mut status: u32 = 0 as u32;
    let mut cur_val: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    profile_info = wlan_dp_get_profile_info();
    if (!((*(profile_info)).is_selected)) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(profile_info)).size))) { break '__kf_loop_1; }
            profile_ctx = (((((*(profile_info)).ctx).wrapping_offset((i) as isize))) as *mut wlan_dp_memory_profile_ctx);
            qdf_mem_zero((((((&raw mut (val))) as *mut cdp_config_param_t)) as *mut core::ffi::c_void), (((24u64)) as u32));
            match (((*(profile_ctx)).param_type) as i128) {
                0 => '__kf_sw_2: {
                    status = cdp_txrx_get_psoc_param(cdp_soc, (((12 as i32)) as u32), (((&raw mut (val))) as *mut cdp_config_param_t));
                    if (((((0 as u32)) == (status))) && ((((((val).cdp_tx_desc_num) as u32)) != ((*(profile_ctx)).size)))) {
                        cur_val = (val).cdp_tx_desc_num;
                        (val).cdp_tx_desc_num = (((*(profile_ctx)).size) as i32);
                        if (cdp_txrx_set_psoc_param(cdp_soc, (((12 as i32)) as u32), val)) != 0 {
                            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to sync param type:%u\0".as_ptr()) as *const u8), ((b"wlan_dp_soc_cfg_sync_profile\0".as_ptr()) as *const u8), (*(profile_ctx)).param_type);
                            break '__kf_sw_2;
                        }
                        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: current Tx desc num:%u synced with profile:%u\0".as_ptr()) as *const u8), ((b"wlan_dp_soc_cfg_sync_profile\0".as_ptr()) as *const u8), cur_val, (*(profile_ctx)).size);
                    }
                    break '__kf_sw_2;
                },
                1 => '__kf_sw_2: {
                    status = cdp_txrx_get_psoc_param(cdp_soc, (((13 as i32)) as u32), (((&raw mut (val))) as *mut cdp_config_param_t));
                    if (((((0 as u32)) == (status))) && ((((((val).cdp_tx_ext_desc_num) as u32)) != ((*(profile_ctx)).size)))) {
                        cur_val = (val).cdp_tx_ext_desc_num;
                        (val).cdp_tx_ext_desc_num = (((*(profile_ctx)).size) as i32);
                        if (cdp_txrx_set_psoc_param(cdp_soc, (((13 as i32)) as u32), val)) != 0 {
                            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to sync param type:%u\0".as_ptr()) as *const u8), ((b"wlan_dp_soc_cfg_sync_profile\0".as_ptr()) as *const u8), (*(profile_ctx)).param_type);
                            break '__kf_sw_2;
                        }
                        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: current Ext Tx desc num:%u synced with profile:%u\0".as_ptr()) as *const u8), ((b"wlan_dp_soc_cfg_sync_profile\0".as_ptr()) as *const u8), cur_val, (*(profile_ctx)).size);
                    }
                    break '__kf_sw_2;
                },
                2 => '__kf_sw_2: {
                    status = cdp_txrx_get_psoc_param(cdp_soc, (((14 as i32)) as u32), (((&raw mut (val))) as *mut cdp_config_param_t));
                    if (((((0 as u32)) == (status))) && ((((((val).cdp_tx_ring_size) as u32)) != ((*(profile_ctx)).size)))) {
                        cur_val = (val).cdp_tx_ring_size;
                        (val).cdp_tx_ring_size = (((*(profile_ctx)).size) as i32);
                        if (cdp_txrx_set_psoc_param(cdp_soc, (((14 as i32)) as u32), val)) != 0 {
                            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to sync param type:%u\0".as_ptr()) as *const u8), ((b"wlan_dp_soc_cfg_sync_profile\0".as_ptr()) as *const u8), (*(profile_ctx)).param_type);
                            break '__kf_sw_2;
                        }
                        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: current Tx Ring size:%u synced with profile:%u\0".as_ptr()) as *const u8), ((b"wlan_dp_soc_cfg_sync_profile\0".as_ptr()) as *const u8), cur_val, (*(profile_ctx)).size);
                    }
                    break '__kf_sw_2;
                },
                3 => '__kf_sw_2: {
                    status = cdp_txrx_get_psoc_param(cdp_soc, (((15 as i32)) as u32), (((&raw mut (val))) as *mut cdp_config_param_t));
                    if (((((0 as u32)) == (status))) && ((((((val).cdp_tx_comp_ring_size) as u32)) != ((*(profile_ctx)).size)))) {
                        cur_val = (val).cdp_tx_comp_ring_size;
                        (val).cdp_tx_comp_ring_size = (((*(profile_ctx)).size) as i32);
                        if (cdp_txrx_set_psoc_param(cdp_soc, (((15 as i32)) as u32), val)) != 0 {
                            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to sync param type:%u\0".as_ptr()) as *const u8), ((b"wlan_dp_soc_cfg_sync_profile\0".as_ptr()) as *const u8), (*(profile_ctx)).param_type);
                            break '__kf_sw_2;
                        }
                        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: current Tx Comp Ring size:%u synced with profile:%u\0".as_ptr()) as *const u8), ((b"wlan_dp_soc_cfg_sync_profile\0".as_ptr()) as *const u8), cur_val, (*(profile_ctx)).size);
                    }
                    break '__kf_sw_2;
                },
                4 => '__kf_sw_2: {
                    status = cdp_txrx_get_psoc_param(cdp_soc, (((16 as i32)) as u32), (((&raw mut (val))) as *mut cdp_config_param_t));
                    if (((((0 as u32)) == (status))) && ((((((val).cdp_rx_sw_desc_num) as u32)) != ((*(profile_ctx)).size)))) {
                        cur_val = (val).cdp_rx_sw_desc_num;
                        (val).cdp_rx_sw_desc_num = (((*(profile_ctx)).size) as i32);
                        if (cdp_txrx_set_psoc_param(cdp_soc, (((16 as i32)) as u32), val)) != 0 {
                            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to sync param type:%u\0".as_ptr()) as *const u8), ((b"wlan_dp_soc_cfg_sync_profile\0".as_ptr()) as *const u8), (*(profile_ctx)).param_type);
                            break '__kf_sw_2;
                        }
                        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: current Rx desc num:%u synced with profile:%u\0".as_ptr()) as *const u8), ((b"wlan_dp_soc_cfg_sync_profile\0".as_ptr()) as *const u8), cur_val, (*(profile_ctx)).size);
                    }
                    break '__kf_sw_2;
                },
                5 => '__kf_sw_2: {
                    status = cdp_txrx_get_psoc_param(cdp_soc, (((17 as i32)) as u32), (((&raw mut (val))) as *mut cdp_config_param_t));
                    if (((((0 as u32)) == (status))) && ((((((val).cdp_reo_dst_ring_size) as u32)) != ((*(profile_ctx)).size)))) {
                        cur_val = (val).cdp_reo_dst_ring_size;
                        (val).cdp_reo_dst_ring_size = (((*(profile_ctx)).size) as i32);
                        if (cdp_txrx_set_psoc_param(cdp_soc, (((17 as i32)) as u32), val)) != 0 {
                            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to sync param type:%u\0".as_ptr()) as *const u8), ((b"wlan_dp_soc_cfg_sync_profile\0".as_ptr()) as *const u8), (*(profile_ctx)).param_type);
                            break '__kf_sw_2;
                        }
                        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: current Rx Ring size:%u synced with profile:%u\0".as_ptr()) as *const u8), ((b"wlan_dp_soc_cfg_sync_profile\0".as_ptr()) as *const u8), cur_val, (*(profile_ctx)).size);
                    }
                    break '__kf_sw_2;
                },
                7 => '__kf_sw_2: {
                    status = cdp_txrx_get_psoc_param(cdp_soc, (((18 as i32)) as u32), (((&raw mut (val))) as *mut cdp_config_param_t));
                    if (((((0 as u32)) == (status))) && ((((((val).cdp_rxdma_refill_ring_size) as u32)) != ((*(profile_ctx)).size)))) {
                        cur_val = (val).cdp_rxdma_refill_ring_size;
                        (val).cdp_rxdma_refill_ring_size = (((*(profile_ctx)).size) as i32);
                        if (cdp_txrx_set_psoc_param(cdp_soc, (((18 as i32)) as u32), val)) != 0 {
                            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to sync param type:%u\0".as_ptr()) as *const u8), ((b"wlan_dp_soc_cfg_sync_profile\0".as_ptr()) as *const u8), (*(profile_ctx)).param_type);
                            break '__kf_sw_2;
                        }
                        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: current RXDMA refill ring size:%u synced with profile:%u\0".as_ptr()) as *const u8), ((b"wlan_dp_soc_cfg_sync_profile\0".as_ptr()) as *const u8), cur_val, (*(profile_ctx)).size);
                    }
                    break '__kf_sw_2;
                },
                8 => '__kf_sw_2: {
                    wlan_dp_rx_refill_pool_cfg_sync_profile(cdp_soc, profile_ctx);
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    __qdf_trace_noop((((69 as i32)) as u32), ((b"Unknown profile param type:%u\0".as_ptr()) as *const u8), (*(profile_ctx)).param_type);
                    break '__kf_sw_2;
                },
            }
        }
    }
}

// source line 3061
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_pdev_cfg_sync_profile(mut cdp_soc: *mut cdp_soc_t, mut pdev_id: u8) {
    let mut profile_info: *mut wlan_dp_memory_profile_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_memory_profile_info);
    let mut profile_ctx: *mut wlan_dp_memory_profile_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_memory_profile_ctx);
    let mut val: cdp_config_param_t = { let mut __init: cdp_config_param_t = core::mem::zeroed();
__init.cdp_peer_param_nawds = ((0 as i32)) != 0;
__init };
    let mut status: u32 = 0 as u32;
    let mut cur_val: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    profile_info = wlan_dp_get_profile_info();
    if (!((*(profile_info)).is_selected)) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(profile_info)).size))) { break '__kf_loop_1; }
            profile_ctx = (((((*(profile_info)).ctx).wrapping_offset((i) as isize))) as *mut wlan_dp_memory_profile_ctx);
            if (((*(profile_ctx)).param_type) == ((((6 as i32)) as u32))) {
                status = cdp_txrx_get_pdev_param(cdp_soc, pdev_id, (((31 as i32)) as u32), (((&raw mut (val))) as *mut cdp_config_param_t));
                if (((((0 as u32)) == (status))) && ((((((val).cdp_rxdma_buf_ring_size) as u32)) != ((*(profile_ctx)).size)))) {
                    cur_val = (val).cdp_rxdma_buf_ring_size;
                    (val).cdp_rxdma_buf_ring_size = (((*(profile_ctx)).size) as i32);
                    if (cdp_txrx_set_pdev_param(cdp_soc, pdev_id, (((31 as i32)) as u32), val)) != 0 {
                        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to sync param type:%u\0".as_ptr()) as *const u8), ((b"wlan_dp_pdev_cfg_sync_profile\0".as_ptr()) as *const u8), (*(profile_ctx)).param_type);
                        return;
                    }
                    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: current RXDMA buf ring size:%u synced with profile:%u\0".as_ptr()) as *const u8), ((b"wlan_dp_pdev_cfg_sync_profile\0".as_ptr()) as *const u8), cur_val, (*(profile_ctx)).size);
                }
                return;
            }
        }
    }
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev based config item not found in profile table\0".as_ptr()) as *const u8), ((b"wlan_dp_pdev_cfg_sync_profile\0".as_ptr()) as *const u8));
}

// source line 3119
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __wlan_dp_update_def_link(mut psoc: *mut wlan_objmgr_psoc, mut intf_mac: *mut qdf_mac_addr, mut vdev: *mut wlan_objmgr_vdev) {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut zero_addr: qdf_mac_addr = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init.bytes[0] = (0 as u8);
__init.bytes[1] = (0 as u8);
__init.bytes[2] = (0 as u8);
__init.bytes[3] = (0 as u8);
__init.bytes[4] = (0 as u8);
__init.bytes[5] = (0 as u8);
__init };
    dp_ctx = dp_psoc_get_priv(psoc);
    dp_intf = dp_get_intf_by_macaddr(dp_ctx, intf_mac);
    if (!(!(dp_intf).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP interface not found addr:%pM\0".as_ptr()) as *const u8), ((b"__wlan_dp_update_def_link\0".as_ptr()) as *const u8), (((&raw mut (*(intf_mac)).bytes)) as *mut u8));
        {
            {
            }
        }
        return;
    }
    dp_link = dp_get_vdev_priv_obj(vdev);
    if ((!(dp_link).is_null()) && ((((*(dp_link)).dp_intf) == (dp_intf)))) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: change dp_intf %pK(%pM) def_link %d(%pM) -> %d(%pM)\0".as_ptr()) as *const u8), ((b"__wlan_dp_update_def_link\0".as_ptr()) as *const u8), dp_intf, (((&raw mut ((*(dp_intf)).mac_addr).bytes)) as *mut u8), (((*((*(dp_intf)).def_link)).link_id) as i32), (((&raw mut ((*((*(dp_intf)).def_link)).mac_addr).bytes)) as *mut u8), (((*(dp_link)).link_id) as i32), (((&raw mut ((*(dp_link)).mac_addr).bytes)) as *mut u8));
        (*(dp_intf)).def_link = dp_link;
        return;
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Update failed dp_intf %pK(%pM) from %pK(%pM) to %pK(%pM) (intf %pK(%pM) id %d) \0".as_ptr()) as *const u8), ((b"__wlan_dp_update_def_link\0".as_ptr()) as *const u8), dp_intf, (((&raw mut ((*(dp_intf)).mac_addr).bytes)) as *mut u8), (*(dp_intf)).def_link, (((&raw mut ((*((*(dp_intf)).def_link)).mac_addr).bytes)) as *mut u8), dp_link, (if !(dp_link).is_null() { (((&raw mut ((*(dp_link)).mac_addr).bytes)) as *mut u8) } else { (((&raw mut (zero_addr).bytes)) as *mut u8) }), (if !(dp_link).is_null() { (*(dp_link)).dp_intf } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf) }), (if !(dp_link).is_null() { (((&raw mut ((*((*(dp_link)).dp_intf)).mac_addr).bytes)) as *mut u8) } else { (((&raw mut (zero_addr).bytes)) as *mut u8) }), (if !(dp_link).is_null() { (((*(dp_link)).link_id) as i32) } else { (255 as i32) }));
}

// source line 3167
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_rx_aggr_dis_req(mut dp_intf: *mut wlan_dp_intf, mut id: u32, mut disable: bool) {
    if ((id) >= ((((2 as i32)) as u32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid client id: %u\0".as_ptr()) as *const u8), ((b"wlan_dp_rx_aggr_dis_req\0".as_ptr()) as *const u8), id);
        return;
    }
    if ((((id) == ((0 as u32)))) && ((!(((*((*(dp_intf)).dp_ctx)).dp_cfg).wlm_rx_aggr_control)))) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: wlm rx aggregation control feature not enabled\0".as_ptr()) as *const u8), ((b"wlan_dp_rx_aggr_dis_req\0".as_ptr()) as *const u8));
        return;
    }
    if (((((*((((&raw mut (*(dp_intf)).disable_rx_aggr)) as *mut bool)).wrapping_offset((id) as isize))) as i32)) == (((disable) as i32))) {
        return;
    }
    (*((((&raw mut (*(dp_intf)).disable_rx_aggr)) as *mut bool)).wrapping_offset((id) as isize)) = disable;
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Module: %u disable: %u\0".as_ptr()) as *const u8), ((b"wlan_dp_rx_aggr_dis_req\0".as_ptr()) as *const u8), id, ((disable) as i32));
}

