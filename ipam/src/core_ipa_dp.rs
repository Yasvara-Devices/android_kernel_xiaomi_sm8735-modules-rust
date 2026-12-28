// ===========================================================================
// LAYER 1: Module Core Logic — ipa_dp
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_dp.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_ipam_t10_dma_map_single_attrs"]
    fn dma_map_single_attrs(dev: *mut device, ptr: *mut core::ffi::c_void, size: u64, dir: u32, attrs: u64) -> u64;
    #[link_name = "__kabi_wrap_ipam_t10_init_completion"]
    fn init_completion(x: *mut completion);
    #[link_name = "__kabi_wrap_ipam_t10_trace_handle_page_completion"]
    fn trace_handle_page_completion(p: *mut page, skb: *mut sk_buff, len: u16, is_tmp_alloc: bool, client: u32);
    #[link_name = "__kabi_wrap_ipam_t10_trace_idle_sleep_enter3"]
    fn trace_idle_sleep_enter3(client: u64);
    #[link_name = "__kabi_wrap_ipam_t10_trace_idle_sleep_exit3"]
    fn trace_idle_sleep_exit3(client: u64);
    #[link_name = "__kabi_wrap_ipam_t10_trace_ipa3_napi_poll_entry"]
    fn trace_ipa3_napi_poll_entry(client: u64);
    #[link_name = "__kabi_wrap_ipam_t10_trace_ipa3_napi_poll_exit"]
    fn trace_ipa3_napi_poll_exit(client: u64);
    #[link_name = "__kabi_wrap_ipam_t10_trace_ipa3_napi_rx_poll_cnt"]
    fn trace_ipa3_napi_rx_poll_cnt(client: u64, poll_num: i32);
    #[link_name = "__kabi_wrap_ipam_t10_trace_ipa3_napi_rx_poll_num"]
    fn trace_ipa3_napi_rx_poll_num(client: u64, poll_num: i32);
    #[link_name = "__kabi_wrap_ipam_t10_trace_ipa3_napi_schedule"]
    fn trace_ipa3_napi_schedule(client: u64);
    #[link_name = "__kabi_wrap_ipam_t10_trace_ipa3_replenish_rx_page_recycle"]
    fn trace_ipa3_replenish_rx_page_recycle(i: u32, p: *mut page, is_tmp_alloc: bool);
    #[link_name = "__kabi_wrap_ipam_t10_trace_ipa3_rx_napi_chain"]
    fn trace_ipa3_rx_napi_chain(first_skb: *mut sk_buff, prev_skb: *mut sk_buff, rx_skb: *mut sk_buff);
    #[link_name = "__kabi_wrap_ipam_t10_trace_ipa3_tx_done"]
    fn trace_ipa3_tx_done(client: u64);
    #[link_name = "__kabi_wrap_ipam_t10_trace_ipa_tx_dp"]
    fn trace_ipa_tx_dp(skb: *const sk_buff, devname: *const u8, client: u64);
    #[link_name = "__kabi_wrap_ipam_t10_trace_poll_to_intr3"]
    fn trace_poll_to_intr3(client: u64);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(no_mangle)]
    pub static mut g_lan_rx_notify: [gsi_chan_xfer_notify; 64] = [unsafe { core::mem::zeroed() }; 64];
    pub static mut ipa3_collect_default_coal_recycle_stats_wq_work: delayed_work = unsafe { { let mut __init: delayed_work = core::mem::zeroed();
__init.work.data.counter = (((4503599625273344 as u64)) as i64);
__init.work.entry.next = (((&raw mut ((ipa3_collect_default_coal_recycle_stats_wq_work).work).entry)) as *mut list_head);
__init.work.entry.prev = (((&raw mut ((ipa3_collect_default_coal_recycle_stats_wq_work).work).entry)) as *mut list_head);
__init.work.func = Some(ipa3_collect_default_coal_recycle_stats_wq);
__init.timer.entry.next = (((((16045481047390946048 as u64)) as *mut core::ffi::c_void)) as *mut hlist_node);
__init.timer.function = Some(delayed_work_timer_fn);
__init.timer.flags = (((2097152 as i32)) as u32);
__init } };
    pub static mut ipa3_collect_low_lat_data_recycle_stats_wq_work: delayed_work = unsafe { { let mut __init: delayed_work = core::mem::zeroed();
__init.work.data.counter = (((4503599625273344 as u64)) as i64);
__init.work.entry.next = (((&raw mut ((ipa3_collect_low_lat_data_recycle_stats_wq_work).work).entry)) as *mut list_head);
__init.work.entry.prev = (((&raw mut ((ipa3_collect_low_lat_data_recycle_stats_wq_work).work).entry)) as *mut list_head);
__init.work.func = Some(ipa3_collect_low_lat_data_recycle_stats_wq);
__init.timer.entry.next = (((((16045481047390946048 as u64)) as *mut core::ffi::c_void)) as *mut hlist_node);
__init.timer.function = Some(delayed_work_timer_fn);
__init.timer.flags = (((2097152 as i32)) as u32);
__init } };
    pub static mut ipa3_rmnet_mem_blk: notifier_block = unsafe { { let mut __init: notifier_block = core::mem::zeroed();
__init.notifier_call = Some(ipa3_rmnet_mem_notifier);
__init.priority = (((2147483647 as u32)) as i32);
__init } };
}
pub use __globals::g_lan_rx_notify;
use __globals::ipa3_collect_default_coal_recycle_stats_wq_work;
use __globals::ipa3_collect_low_lat_data_recycle_stats_wq_work;
use __globals::ipa3_rmnet_mem_blk;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_setup_sys_pipe: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_setup_sys_pipe ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_teardown_sys_pipe: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_teardown_sys_pipe ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_tx_dp: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_tx_dp ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_register_notifier: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_register_notifier ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_unregister_notifier: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_unregister_notifier ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_free_skb: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_free_skb ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_sys_setup: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_sys_setup ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_sys_teardown: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_sys_teardown ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_sys_update_gsi_hdls: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_sys_update_gsi_hdls ; .previous");

// source line 170
unsafe extern "C" fn ipa3_collect_default_coal_recycle_stats_wq(mut work: *mut work_struct) {
    let mut sys: *mut ipa3_sys_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_sys_context);
    let mut stat_interval_index: i32 = 0 as i32;
    let mut ep_idx: i32 = ((1 as i32)).wrapping_neg();
    ep_idx = ipa_get_ep_mapping((((95 as i32)) as u32));
    if ((ep_idx) == (((1 as i32)).wrapping_neg())) {
        ep_idx = ipa_get_ep_mapping((((35 as i32)) as u32));
    }
    if ((ep_idx) == (((1 as i32)).wrapping_neg())) {
        sys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_sys_context);
    } else {
        sys = ((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ep_idx) as isize))).sys;
    }
    mutex_lock((((&raw mut (*(ipa3_ctx)).recycle_stats_collection_lock)) as *mut mutex));
    stat_interval_index = ((((*(ipa3_ctx)).recycle_stats).default_coal_stats_index) as i32);
    ((*(ipa3_ctx)).recycle_stats).interval_time_in_ms = (((10 as i32)) as u32);
    ((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((0 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).total_cumulative = ((*((((&raw mut ((*(ipa3_ctx)).stats).page_recycle_stats)) as *mut ipa3_page_recycle_stats)).wrapping_offset(((0 as i32)) as isize))).total_replenished;
    ((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((0 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).recycle_cumulative = ((*((((&raw mut ((*(ipa3_ctx)).stats).page_recycle_stats)) as *mut ipa3_page_recycle_stats)).wrapping_offset(((0 as i32)) as isize))).page_recycled;
    ((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((0 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).temp_cumulative = ((*((((&raw mut ((*(ipa3_ctx)).stats).page_recycle_stats)) as *mut ipa3_page_recycle_stats)).wrapping_offset(((0 as i32)) as isize))).tmp_alloc;
    ((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((0 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).total_diff = ((((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((0 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).total_cumulative).wrapping_sub(((*(ipa3_ctx)).prev_coal_recycle_stats).total_replenished));
    ((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((0 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).recycle_diff = ((((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((0 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).recycle_cumulative).wrapping_sub(((*(ipa3_ctx)).prev_coal_recycle_stats).page_recycled));
    ((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((0 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).temp_diff = ((((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((0 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).temp_cumulative).wrapping_sub(((*(ipa3_ctx)).prev_coal_recycle_stats).tmp_alloc));
    ((*(ipa3_ctx)).prev_coal_recycle_stats).total_replenished = ((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((0 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).total_cumulative;
    ((*(ipa3_ctx)).prev_coal_recycle_stats).page_recycled = ((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((0 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).recycle_cumulative;
    ((*(ipa3_ctx)).prev_coal_recycle_stats).tmp_alloc = ((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((0 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).temp_cumulative;
    ((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((1 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).total_cumulative = ((*((((&raw mut ((*(ipa3_ctx)).stats).page_recycle_stats)) as *mut ipa3_page_recycle_stats)).wrapping_offset(((1 as i32)) as isize))).total_replenished;
    ((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((1 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).recycle_cumulative = ((*((((&raw mut ((*(ipa3_ctx)).stats).page_recycle_stats)) as *mut ipa3_page_recycle_stats)).wrapping_offset(((1 as i32)) as isize))).page_recycled;
    ((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((1 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).temp_cumulative = ((*((((&raw mut ((*(ipa3_ctx)).stats).page_recycle_stats)) as *mut ipa3_page_recycle_stats)).wrapping_offset(((1 as i32)) as isize))).tmp_alloc;
    ((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((1 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).total_diff = ((((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((1 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).total_cumulative).wrapping_sub(((*(ipa3_ctx)).prev_default_recycle_stats).total_replenished));
    ((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((1 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).recycle_diff = ((((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((1 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).recycle_cumulative).wrapping_sub(((*(ipa3_ctx)).prev_default_recycle_stats).page_recycled));
    ((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((1 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).temp_diff = ((((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((1 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).temp_cumulative).wrapping_sub(((*(ipa3_ctx)).prev_default_recycle_stats).tmp_alloc));
    ((*(ipa3_ctx)).prev_default_recycle_stats).total_replenished = ((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((1 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).total_cumulative;
    ((*(ipa3_ctx)).prev_default_recycle_stats).page_recycled = ((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((1 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).recycle_cumulative;
    ((*(ipa3_ctx)).prev_default_recycle_stats).tmp_alloc = ((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((1 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).temp_cumulative;
    ((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((0 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).valid = (((1 as i32)) as u64);
    ((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((1 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).valid = (((1 as i32)) as u64);
    ((*(ipa3_ctx)).recycle_stats).default_coal_stats_index = { let __a: u32 = ((((*(ipa3_ctx)).recycle_stats).default_coal_stats_index).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((5 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
    if ((!(sys).is_null()) && ((atomic_read((((((&raw mut (*(sys)).curr_polling_state)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        queue_delayed_work((*(ipa3_ctx)).collect_recycle_stats_wq, (((&raw mut (ipa3_collect_default_coal_recycle_stats_wq_work))) as *mut delayed_work), msecs_to_jiffies((((10 as i32)) as u32)));
    }
    mutex_unlock((((&raw mut (*(ipa3_ctx)).recycle_stats_collection_lock)) as *mut mutex));
    return;
}

// source line 257
unsafe extern "C" fn ipa3_collect_low_lat_data_recycle_stats_wq(mut work: *mut work_struct) {
    let mut sys: *mut ipa3_sys_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_sys_context);
    let mut stat_interval_index: i32 = 0 as i32;
    let mut ep_idx: i32 = ipa_get_ep_mapping((((121 as i32)) as u32));
    if ((ep_idx) == (((1 as i32)).wrapping_neg())) {
        sys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_sys_context);
    } else {
        sys = ((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ep_idx) as isize))).sys;
    }
    mutex_lock((((&raw mut (*(ipa3_ctx)).recycle_stats_collection_lock)) as *mut mutex));
    stat_interval_index = ((((*(ipa3_ctx)).recycle_stats).low_lat_stats_index) as i32);
    ((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((2 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).total_cumulative = ((*((((&raw mut ((*(ipa3_ctx)).stats).page_recycle_stats)) as *mut ipa3_page_recycle_stats)).wrapping_offset(((2 as i32)) as isize))).total_replenished;
    ((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((2 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).recycle_cumulative = ((*((((&raw mut ((*(ipa3_ctx)).stats).page_recycle_stats)) as *mut ipa3_page_recycle_stats)).wrapping_offset(((2 as i32)) as isize))).page_recycled;
    ((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((2 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).temp_cumulative = ((*((((&raw mut ((*(ipa3_ctx)).stats).page_recycle_stats)) as *mut ipa3_page_recycle_stats)).wrapping_offset(((2 as i32)) as isize))).tmp_alloc;
    ((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((2 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).total_diff = ((((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((2 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).total_cumulative).wrapping_sub(((*(ipa3_ctx)).prev_low_lat_data_recycle_stats).total_replenished));
    ((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((2 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).recycle_diff = ((((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((2 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).recycle_cumulative).wrapping_sub(((*(ipa3_ctx)).prev_low_lat_data_recycle_stats).page_recycled));
    ((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((2 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).temp_diff = ((((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((2 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).temp_cumulative).wrapping_sub(((*(ipa3_ctx)).prev_low_lat_data_recycle_stats).tmp_alloc));
    ((*(ipa3_ctx)).prev_low_lat_data_recycle_stats).total_replenished = ((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((2 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).total_cumulative;
    ((*(ipa3_ctx)).prev_low_lat_data_recycle_stats).page_recycled = ((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((2 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).recycle_cumulative;
    ((*(ipa3_ctx)).prev_low_lat_data_recycle_stats).tmp_alloc = ((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((2 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).temp_cumulative;
    ((*((((((((&raw mut ((*(ipa3_ctx)).recycle_stats).rx_channel)) as *mut [ipa_lnx_recycling_stats; 5])).wrapping_offset(((2 as i32)) as isize))) as *mut ipa_lnx_recycling_stats)).wrapping_offset((stat_interval_index) as isize))).valid = (((1 as i32)) as u64);
    ((*(ipa3_ctx)).recycle_stats).low_lat_stats_index = { let __a: u32 = ((((*(ipa3_ctx)).recycle_stats).low_lat_stats_index).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((5 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
    if ((!(sys).is_null()) && ((atomic_read((((((&raw mut (*(sys)).curr_polling_state)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        queue_delayed_work((*(ipa3_ctx)).collect_recycle_stats_wq, (((&raw mut (ipa3_collect_low_lat_data_recycle_stats_wq_work))) as *mut delayed_work), msecs_to_jiffies((((10 as i32)) as u32)));
    }
    mutex_unlock((((&raw mut (*(ipa3_ctx)).recycle_stats_collection_lock)) as *mut mutex));
    return;
}

// source line 319
unsafe extern "C" fn ipa3_write_done_common(mut sys: *mut ipa3_sys_context, mut tx_pkt: *mut ipa3_tx_pkt_wrapper) -> i32 {
    let mut next_pkt: *mut ipa3_tx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_tx_pkt_wrapper);
    let mut i: i32 = 0 as i32;
    let mut cnt: i32 = 0 as i32;
    let mut user1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut user2: i32 = 0 as i32;
    let mut callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, i32)> = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, i32)>::None);
    if core::hint::unlikely(((tx_pkt) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_tx_pkt_wrapper)))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d tx_pkt is NULL\n\0".as_ptr()) as *const u8), ((b"ipa3_write_done_common\0".as_ptr()) as *const u8), (329 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d tx_pkt is NULL\n\0".as_ptr()) as *const u8), ((b"ipa3_write_done_common\0".as_ptr()) as *const u8), (329 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d tx_pkt is NULL\n\0".as_ptr()) as *const u8), ((b"ipa3_write_done_common\0".as_ptr()) as *const u8), (329 as i32));
                    }
                }
            }
        }
        return (0 as i32);
    }
    cnt = (((*(tx_pkt)).cnt) as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (cnt))) { break '__kf_loop_1; }
            spin_lock_bh((((&raw mut (*(sys)).spinlock)) as *mut spinlock));
            if core::hint::unlikely((list_empty((((((&raw mut (*(sys)).head_desc_list)) as *mut list_head)) as *const list_head))) != 0) {
                spin_unlock_bh((((&raw mut (*(sys)).spinlock)) as *mut spinlock));
                {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_write_done_common\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d list is empty missing descriptors\0".as_ptr()) as *const u8), ((b"ipa3_write_done_common\0".as_ptr()) as *const u8), (338 as i32)) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d list is empty missing descriptors\0".as_ptr()) as *const u8), ((b"ipa3_write_done_common\0".as_ptr()) as *const u8), (338 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d list is empty missing descriptors\0".as_ptr()) as *const u8), ((b"ipa3_write_done_common\0".as_ptr()) as *const u8), (338 as i32));
                            }
                        }
                    }
                }
                return i;
            }
            next_pkt = { {
}
(((((((((*(tx_pkt)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_tx_pkt_wrapper) };
            list_del((((&raw mut (*(tx_pkt)).link)) as *mut list_head));
            { let __lp = ((&raw mut (*(sys)).len)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            if (!((*(tx_pkt)).no_unmap_dma)) {
                if (((*(tx_pkt)).r#type) != ((((2 as i32)) as u32))) {
                    dma_unmap_single_attrs((*(ipa3_ctx)).pdev, ((*(tx_pkt)).mem).phys_base, ((((*(tx_pkt)).mem).size) as u64), (((1 as i32)) as u32), (0 as u64));
                } else {
                    dma_unmap_page_attrs((*(ipa3_ctx)).pdev, ((*(tx_pkt)).mem).phys_base, ((((*(tx_pkt)).mem).size) as u64), (((1 as i32)) as u32), (0 as u64));
                }
            }
            callback = (*(tx_pkt)).callback;
            user1 = (*(tx_pkt)).user1;
            user2 = (*(tx_pkt)).user2;
            if (((((*(sys)).avail_tx_wrapper) >= ((*(ipa3_ctx)).tx_wrapper_cache_max_size))) || ((((*((*(sys)).ep)).client) == ((((36 as i32)) as u32))))) {
                kmem_cache_free((*(ipa3_ctx)).tx_pkt_wrapper_cache, ((tx_pkt) as *mut core::ffi::c_void));
            } else {
                list_add_tail((((&raw mut (*(tx_pkt)).link)) as *mut list_head), (((&raw mut (*(sys)).avail_tx_wrapper_list)) as *mut list_head));
                { let __lp = ((&raw mut (*(sys)).avail_tx_wrapper)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
            spin_unlock_bh((((&raw mut (*(sys)).spinlock)) as *mut spinlock));
            if (callback).is_some() {
                ((callback).unwrap_unchecked())(user1, user2);
            }
            tx_pkt = next_pkt;
        }
    }
    return i;
}

// source line 378
unsafe extern "C" fn ipa3_wq_write_done_status(mut src_pipe: i32, mut tx_pkt: *mut ipa3_tx_pkt_wrapper) {
    let mut sys: *mut ipa3_sys_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_sys_context);
    { let mut __ret_warn_on: i32 = (((!((!(((((src_pipe) as u32)) >= ((*(ipa3_ctx)).ipa_num_pipes))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_dp_22();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    if (!((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((src_pipe) as isize))).status).status_en)) {
        return;
    }
    sys = ((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((src_pipe) as isize))).sys;
    if (!(!(sys).is_null())) {
        return;
    }
    ipa3_write_done_common(sys, tx_pkt);
}

// source line 407
unsafe extern "C" fn ipa3_tasklet_write_done(mut data: u64) {
    let mut sys: *mut ipa3_sys_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_sys_context);
    let mut this_pkt: *mut ipa3_tx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_tx_pkt_wrapper);
    let mut xmit_done: bool = ((0 as i32)) != 0;
    sys = ((data) as *mut ipa3_sys_context);
    spin_lock_bh((((&raw mut (*(sys)).spinlock)) as *mut spinlock));
    '__kf_loop_1: while atomic_add_unless((((&raw mut (*(sys)).xmit_eot_cnt)) as *mut atomic_t), ((1 as i32)).wrapping_neg(), (0 as i32)) {
        '__kf_loop_2: while (!((list_empty((((((&raw mut (*(sys)).head_desc_list)) as *mut list_head)) as *const list_head))) != 0)) {
            this_pkt = { {
}
((((((((*((((&raw mut (*(sys)).head_desc_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_tx_pkt_wrapper) };
            xmit_done = (*(this_pkt)).xmit_done;
            spin_unlock_bh((((&raw mut (*(sys)).spinlock)) as *mut spinlock));
            ipa3_write_done_common(sys, this_pkt);
            spin_lock_bh((((&raw mut (*(sys)).spinlock)) as *mut spinlock));
            if xmit_done {
                break '__kf_loop_2;
            }
        }
    }
    spin_unlock_bh((((&raw mut (*(sys)).spinlock)) as *mut spinlock));
}

// source line 430
unsafe extern "C" fn ipa3_napi_poll_tx_complete(mut sys: *mut ipa3_sys_context, mut budget: i32) -> i32 {
    let mut this_pkt: *mut ipa3_tx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_tx_pkt_wrapper);
    let mut entry_budget: i32 = budget;
    let mut poll_status: i32 = (0 as i32);
    let mut num_of_desc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut notify: [gsi_chan_xfer_notify; 64] = core::mem::zeroed::<[gsi_chan_xfer_notify; 64]>();
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            poll_status = ipa_poll_gsi_n_pkt(sys, (((&raw mut (notify))) as *mut gsi_chan_xfer_notify), budget, (((&raw mut (num_of_desc))) as *mut i32));
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (num_of_desc))) { break '__kf_loop_2; }
                    this_pkt = ((((*((((&raw mut (notify))) as *mut gsi_chan_xfer_notify)).wrapping_offset((i) as isize))).xfer_user_data) as *mut ipa3_tx_pkt_wrapper);
                    sys = (*(this_pkt)).sys;
                    ipa3_write_done_common(sys, this_pkt);
                    { let __old = budget; let __nv = (__old).wrapping_sub(1); budget = __nv; __old };
                }
            }
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Number of desc polled %d\0".as_ptr()) as *const u8), ((b"ipa3_napi_poll_tx_complete\0".as_ptr()) as *const u8), (449 as i32), num_of_desc);
                    }
                }
            }
        }
        if !(((((budget) > ((0 as i32)))) && ((!((poll_status) != 0))))) { break '__kf_loop_1; }
    }
    return ((entry_budget).wrapping_sub(budget));
}

// source line 454
unsafe extern "C" fn ipa3_aux_napi_poll_tx_complete(mut napi_tx: *mut napi_struct, mut budget: i32) -> i32 {
    let mut sys: *mut ipa3_sys_context = { {
}
(((((((napi_tx) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((688 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_sys_context) };
    let mut napi_rescheduled: bool = ((0 as i32)) != 0;
    let mut tx_done: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    { let __old = tx_done; let __nv = __old.wrapping_add(ipa3_napi_poll_tx_complete(sys, ((budget).wrapping_sub(tx_done)))); tx_done = __nv; __nv };
    gsi_ring_evt_doorbell_polling_mode((*((*(sys)).ep)).gsi_chan_hdl);
    if ((tx_done) < (budget)) {
        napi_complete(napi_tx);
        ret = ipa3_tx_switch_to_intr_mode(sys);
        if ((((ret) == (((13 as i32)).wrapping_neg()))) && ((((napi_schedule(napi_tx)) as i32)) != 0)) {
            napi_rescheduled = ((1 as i32)) != 0;
        }
        if (!(napi_rescheduled)) {
            let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (486 as i32);
            (log_info).r#type = (0 as u32);
            (log_info).id_string = (if (((((*((*(sys)).ep)).client) < ((0 as u32)))) || ((((*((*(sys)).ep)).client) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset(((*((*(sys)).ep)).client) as isize)) });
            ipa3_dec_client_disable_clks_no_block((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d the number of tx completions is: %d\0".as_ptr()) as *const u8), ((b"ipa3_aux_napi_poll_tx_complete\0".as_ptr()) as *const u8), (488 as i32), tx_done);
            }
        }
    }
    return { let mut __UNIQUE_ID_x__1004: i32 = tx_done;
let mut __UNIQUE_ID_y__1005: i32 = budget;
{
    {
    }
}
(if ((__UNIQUE_ID_x__1004) < (__UNIQUE_ID_y__1005)) { __UNIQUE_ID_x__1004 } else { __UNIQUE_ID_y__1005 }) };
}

// source line 492
unsafe extern "C" fn ipa3_napi_tx_complete(mut sys: *mut ipa3_sys_context, mut budget: i32) -> i32 {
    let mut this_pkt: *mut ipa3_tx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_tx_pkt_wrapper);
    let mut xmit_done: bool = ((0 as i32)) != 0;
    let mut entry_budget: i32 = budget;
    spin_lock_bh((((&raw mut (*(sys)).spinlock)) as *mut spinlock));
    '__kf_loop_1: while ((((budget) > ((0 as i32)))) && (((atomic_read((((((&raw mut (*(sys)).xmit_eot_cnt)) as *mut atomic_t)) as *const atomic_t))) > ((0 as i32))))) {
        if core::hint::unlikely((list_empty((((((&raw mut (*(sys)).head_desc_list)) as *mut list_head)) as *const list_head))) != 0) {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d list is empty\0".as_ptr()) as *const u8), ((b"ipa3_napi_tx_complete\0".as_ptr()) as *const u8), (501 as i32));
                    }
                }
            }
            break '__kf_loop_1;
        }
        this_pkt = { {
}
((((((((*((((&raw mut (*(sys)).head_desc_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_tx_pkt_wrapper) };
        xmit_done = (*(this_pkt)).xmit_done;
        spin_unlock_bh((((&raw mut (*(sys)).spinlock)) as *mut spinlock));
        { let __old = budget; let __nv = __old.wrapping_sub(ipa3_write_done_common(sys, this_pkt)); budget = __nv; __nv };
        spin_lock_bh((((&raw mut (*(sys)).spinlock)) as *mut spinlock));
        if xmit_done {
            atomic_add_unless((((&raw mut (*(sys)).xmit_eot_cnt)) as *mut atomic_t), ((1 as i32)).wrapping_neg(), (0 as i32));
        }
    }
    spin_unlock_bh((((&raw mut (*(sys)).spinlock)) as *mut spinlock));
    return ((entry_budget).wrapping_sub(budget));
}

// source line 517
unsafe extern "C" fn ipa3_aux_napi_tx_complete(mut napi_tx: *mut napi_struct, mut budget: i32) -> i32 {
    let mut sys: *mut ipa3_sys_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_sys_context);
    let mut tx_done: i32 = 0 as i32;
    let mut __UNIQUE_ID_x__1007: i32 = 0 as i32;
    let mut __UNIQUE_ID_y__1008: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                sys = { {
}
(((((((napi_tx) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((688 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_sys_context) };
                tx_done = (0 as i32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: poll_tx
            1 => {
                { let __old = tx_done; let __nv = __old.wrapping_add(ipa3_napi_tx_complete(sys, ((budget).wrapping_sub(tx_done)))); tx_done = __nv; __nv };
                if ((tx_done) < (budget)) {
                    napi_complete(napi_tx);
                    atomic_set((((&raw mut (*(sys)).in_napi_context)) as *mut atomic_t), (0 as i32));
                    if ((((((atomic_read((((((&raw mut (*(sys)).xmit_eot_cnt)) as *mut atomic_t)) as *const atomic_t))) > ((0 as i32)))) && ((!((atomic_cmpxchg((((&raw mut (*(sys)).in_napi_context)) as *mut atomic_t), (0 as i32), (1 as i32))) != 0))))) && ((((napi_schedule(napi_tx)) as i32)) != 0)) {
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                }
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d the number of tx completions is: %d\0".as_ptr()) as *const u8), ((b"ipa3_aux_napi_tx_complete\0".as_ptr()) as *const u8), (544 as i32), tx_done);
                        }
                    }
                }
                return { let mut __UNIQUE_ID_x__1007: i32 = tx_done;
let mut __UNIQUE_ID_y__1008: i32 = budget;
{
    {
    }
}
(if ((__UNIQUE_ID_x__1007) < (__UNIQUE_ID_y__1008)) { __UNIQUE_ID_x__1007 } else { __UNIQUE_ID_y__1008 }) };
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 548
unsafe extern "C" fn ipa3_send_nop_desc(mut work: *mut work_struct) {
    let mut sys: *mut ipa3_sys_context = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((176 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_sys_context) };
    let mut nop_xfer: gsi_xfer_elem = core::mem::zeroed::<gsi_xfer_elem>();
    let mut tx_pkt: *mut ipa3_tx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_tx_pkt_wrapper);
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d gsi send NOP for ch: %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_send_nop_desc\0".as_ptr()) as *const u8), (555 as i32), (*((*(sys)).ep)).gsi_chan_hdl);
            }
        }
    }
    if (atomic_read((((((&raw mut (*(sys)).workqueue_flushed)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        return;
    }
    spin_lock_bh((((&raw mut (*(sys)).spinlock)) as *mut spinlock));
    if (!((list_empty((((((&raw mut (*(sys)).avail_tx_wrapper_list)) as *mut list_head)) as *const list_head))) != 0)) {
        tx_pkt = { {
}
((((((((*((((&raw mut (*(sys)).avail_tx_wrapper_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_tx_pkt_wrapper) };
        list_del((((&raw mut (*(tx_pkt)).link)) as *mut list_head));
        { let __lp = ((&raw mut (*(sys)).avail_tx_wrapper)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        memset(((tx_pkt) as *mut core::ffi::c_void), (0 as i32), (104u64));
    } else {
        spin_unlock_bh((((&raw mut (*(sys)).spinlock)) as *mut spinlock));
        tx_pkt = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmem_cache_alloc_noprof((*(ipa3_ctx)).tx_pkt_wrapper_cache, (3520 as u32));
    {
    }
} else {
    _res = kmem_cache_alloc_noprof((*(ipa3_ctx)).tx_pkt_wrapper_cache, (3520 as u32));
}
_res } }) as *mut ipa3_tx_pkt_wrapper);
        spin_lock_bh((((&raw mut (*(sys)).spinlock)) as *mut spinlock));
    }
    if (!(!(tx_pkt).is_null())) {
        spin_unlock_bh((((&raw mut (*(sys)).spinlock)) as *mut spinlock));
        queue_work((*(sys)).wq, (((&raw mut (*(sys)).work)) as *mut work_struct));
        return;
    }
    INIT_LIST_HEAD((((&raw mut (*(tx_pkt)).link)) as *mut list_head));
    (*(tx_pkt)).cnt = (((1 as i32)) as u32);
    (*(tx_pkt)).no_unmap_dma = ((1 as i32)) != 0;
    (*(tx_pkt)).sys = sys;
    if core::hint::unlikely((!((*(sys)).nop_pending))) {
        spin_unlock_bh((((&raw mut (*(sys)).spinlock)) as *mut spinlock));
        kmem_cache_free((*(ipa3_ctx)).tx_pkt_wrapper_cache, ((tx_pkt) as *mut core::ffi::c_void));
        return;
    }
    list_add_tail((((&raw mut (*(tx_pkt)).link)) as *mut list_head), (((&raw mut (*(sys)).head_desc_list)) as *mut list_head));
    memset((((((&raw mut (nop_xfer))) as *mut gsi_xfer_elem)) as *mut core::ffi::c_void), (0 as i32), (24u64));
    (nop_xfer).r#type = (((2 as i32)) as u32);
    (nop_xfer).flags = (((512 as i32)) as u16);
    (nop_xfer).xfer_user_data = ((tx_pkt) as *mut core::ffi::c_void);
    if (gsi_queue_xfer((*((*(sys)).ep)).gsi_chan_hdl, (((1 as i32)) as u16), (((&raw mut (nop_xfer))) as *mut gsi_xfer_elem), ((1 as i32)) != 0)) != 0 {
        list_del((((&raw mut (*(tx_pkt)).link)) as *mut list_head));
        kmem_cache_free((*(ipa3_ctx)).tx_pkt_wrapper_cache, ((tx_pkt) as *mut core::ffi::c_void));
        spin_unlock_bh((((&raw mut (*(sys)).spinlock)) as *mut spinlock));
        {
            { {
}
_printk(((b"\x013ipa %s:%d gsi_queue_xfer for ch:%lu failed\n\0".as_ptr()) as *const u8), ((b"ipa3_send_nop_desc\0".as_ptr()) as *const u8), (598 as i32), (*((*(sys)).ep)).gsi_chan_hdl) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d gsi_queue_xfer for ch:%lu failed\n\0".as_ptr()) as *const u8), ((b"ipa3_send_nop_desc\0".as_ptr()) as *const u8), (598 as i32), (*((*(sys)).ep)).gsi_chan_hdl);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d gsi_queue_xfer for ch:%lu failed\n\0".as_ptr()) as *const u8), ((b"ipa3_send_nop_desc\0".as_ptr()) as *const u8), (598 as i32), (*((*(sys)).ep)).gsi_chan_hdl);
                    }
                }
            }
        }
        queue_work((*(sys)).wq, (((&raw mut (*(sys)).work)) as *mut work_struct));
        return;
    }
    { let __lp = ((&raw mut (*(sys)).len)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    (*(sys)).nop_pending = ((0 as i32)) != 0;
    spin_unlock_bh((((&raw mut (*(sys)).spinlock)) as *mut spinlock));
    (*(ipa3_ctx)).tag_process_before_gating = ((1 as i32)) != 0;
}

// source line 628
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_send(mut sys: *mut ipa3_sys_context, mut num_desc: u32, mut desc: *mut ipa3_desc, mut in_atomic: bool) -> i32 {
    let mut tx_pkt: *mut ipa3_tx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_tx_pkt_wrapper);
    let mut tx_pkt_first: *mut ipa3_tx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_tx_pkt_wrapper);
    let mut tag_pyld_ret: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut next_pkt: *mut ipa3_tx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_tx_pkt_wrapper);
    let mut gsi_xfer: [gsi_xfer_elem; 20] = core::mem::zeroed::<[gsi_xfer_elem; 20]>();
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    let mut gsi_ep_cfg: *const ipa_gsi_ep_config = (core::ptr::null_mut::<core::ffi::c_void>() as *const ipa_gsi_ep_config);
    let mut send_nop: bool = false;
    let mut max_desc: u32 = 0 as u32;
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut __ret_warn_on__1: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut time: i64 = 0 as i64;
    '__lbl_failure: {
        '__lbl_failure_dma_map: {
            tx_pkt_first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_tx_pkt_wrapper);
            tag_pyld_ret = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
            i = (0 as i32);
            send_nop = ((0 as i32)) != 0;
            gsi_ep_cfg = ipa_get_gsi_ep_info((*((*(sys)).ep)).client);
            if core::hint::unlikely((!(!(gsi_ep_cfg).is_null()))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed to get gsi EP config for client=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_send\0".as_ptr()) as *const u8), (647 as i32), (*((*(sys)).ep)).client) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to get gsi EP config for client=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_send\0".as_ptr()) as *const u8), (647 as i32), (*((*(sys)).ep)).client);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to get gsi EP config for client=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_send\0".as_ptr()) as *const u8), (647 as i32), (*((*(sys)).ep)).client);
                            }
                        }
                    }
                }
                return ((14 as i32)).wrapping_neg();
            }
            if core::hint::unlikely(((num_desc) > ((((20 as i32)) as u32)))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d max descriptors reached need=%d max=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_send\0".as_ptr()) as *const u8), (652 as i32), num_desc, (20 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d max descriptors reached need=%d max=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_send\0".as_ptr()) as *const u8), (652 as i32), num_desc, (20 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d max descriptors reached need=%d max=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_send\0".as_ptr()) as *const u8), (652 as i32), num_desc, (20 as i32));
                            }
                        }
                    }
                }
                { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_dp_23();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                return ((1 as i32)).wrapping_neg();
            }
            max_desc = (((*(gsi_ep_cfg)).ipa_if_tlv) as u32);
            if (((((*(gsi_ep_cfg)).prefetch_mode) == ((((2 as i32)) as u32)))) || ((((*(gsi_ep_cfg)).prefetch_mode) == ((((3 as i32)) as u32))))) {
                { let __old = max_desc; let __nv = __old.wrapping_sub((((*(gsi_ep_cfg)).prefetch_threshold) as u32)); max_desc = __nv; __nv };
            }
            if core::hint::unlikely(((num_desc) > (max_desc))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Too many chained descriptors need=%d max=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_send\0".as_ptr()) as *const u8), (664 as i32), num_desc, max_desc) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Too many chained descriptors need=%d max=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_send\0".as_ptr()) as *const u8), (664 as i32), num_desc, max_desc);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Too many chained descriptors need=%d max=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_send\0".as_ptr()) as *const u8), (664 as i32), num_desc, max_desc);
                            }
                        }
                    }
                }
                { let mut __ret_warn_on__1: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__1) != 0) {
    __kabi_asm_ipam_ipa_dp_24();
}
((core::hint::unlikely((__ret_warn_on__1) != 0)) as i64) };
                return ((1 as i32)).wrapping_neg();
            }
            memset((((((&raw mut (gsi_xfer))) as *mut gsi_xfer_elem)) as *mut core::ffi::c_void), (0 as i32), (((24u64)).wrapping_mul(((num_desc) as u64))));
            spin_lock_bh((((&raw mut (*(sys)).spinlock)) as *mut spinlock));
            if core::hint::unlikely((atomic_read((((((&raw mut (*((*(sys)).ep)).disconnect_in_progress)) as *mut atomic_t)) as *const atomic_t))) != 0) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Pipe disconnect in progress dropping the packet\n\0".as_ptr()) as *const u8), ((b"ipa3_send\0".as_ptr()) as *const u8), (675 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Pipe disconnect in progress dropping the packet\n\0".as_ptr()) as *const u8), ((b"ipa3_send\0".as_ptr()) as *const u8), (675 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Pipe disconnect in progress dropping the packet\n\0".as_ptr()) as *const u8), ((b"ipa3_send\0".as_ptr()) as *const u8), (675 as i32));
                            }
                        }
                    }
                }
                spin_unlock_bh((((&raw mut (*(sys)).spinlock)) as *mut spinlock));
                return ((14 as i32)).wrapping_neg();
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < (num_desc))) { break '__kf_loop_1; }
                    if (!((list_empty((((((&raw mut (*(sys)).avail_tx_wrapper_list)) as *mut list_head)) as *const list_head))) != 0)) {
                        tx_pkt = { {
}
((((((((*((((&raw mut (*(sys)).avail_tx_wrapper_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_tx_pkt_wrapper) };
                        list_del((((&raw mut (*(tx_pkt)).link)) as *mut list_head));
                        { let __lp = ((&raw mut (*(sys)).avail_tx_wrapper)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                        memset(((tx_pkt) as *mut core::ffi::c_void), (0 as i32), (104u64));
                    } else {
                        tx_pkt = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmem_cache_alloc_noprof((*(ipa3_ctx)).tx_pkt_wrapper_cache, (2336 as u32));
    {
    }
} else {
    _res = kmem_cache_alloc_noprof((*(ipa3_ctx)).tx_pkt_wrapper_cache, (2336 as u32));
}
_res } }) as *mut ipa3_tx_pkt_wrapper);
                    }
                    if (!(!(tx_pkt).is_null())) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d failed to alloc tx wrapper\n\0".as_ptr()) as *const u8), ((b"ipa3_send\0".as_ptr()) as *const u8), (694 as i32)) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to alloc tx wrapper\n\0".as_ptr()) as *const u8), ((b"ipa3_send\0".as_ptr()) as *const u8), (694 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to alloc tx wrapper\n\0".as_ptr()) as *const u8), ((b"ipa3_send\0".as_ptr()) as *const u8), (694 as i32));
                                    }
                                }
                            }
                        }
                        result = ((12 as i32)).wrapping_neg();
                        break '__lbl_failure;
                    }
                    INIT_LIST_HEAD((((&raw mut (*(tx_pkt)).link)) as *mut list_head));
                    if ((i) == ((0 as i32))) {
                        tx_pkt_first = tx_pkt;
                        (*(tx_pkt)).cnt = num_desc;
                    }
                    if ((*(desc).wrapping_offset((i) as isize))).is_tag_status {
                        if (ipa_populate_tag_field(((((desc).wrapping_offset((i) as isize))) as *mut ipa3_desc), tx_pkt, (((&raw mut (tag_pyld_ret))) as *mut *mut ipahal_imm_cmd_pyld))) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d Failed to populate tag field\n\0".as_ptr()) as *const u8), ((b"ipa3_send\0".as_ptr()) as *const u8), (709 as i32)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to populate tag field\n\0".as_ptr()) as *const u8), ((b"ipa3_send\0".as_ptr()) as *const u8), (709 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to populate tag field\n\0".as_ptr()) as *const u8), ((b"ipa3_send\0".as_ptr()) as *const u8), (709 as i32));
                                        }
                                    }
                                }
                            }
                            result = ((14 as i32)).wrapping_neg();
                            break '__lbl_failure_dma_map;
                        }
                    }
                    (*(tx_pkt)).r#type = ((*(desc).wrapping_offset((i) as isize))).r#type;
                    if ((((*(desc).wrapping_offset((i) as isize))).r#type) != ((((2 as i32)) as u32))) {
                        ((*(tx_pkt)).mem).base = ((*(desc).wrapping_offset((i) as isize))).pyld;
                        ((*(tx_pkt)).mem).size = ((((*(desc).wrapping_offset((i) as isize))).len) as u32);
                        if (!(((*(desc).wrapping_offset((i) as isize))).dma_address_valid)) {
                            ((*(tx_pkt)).mem).phys_base = dma_map_single_attrs((*(ipa3_ctx)).pdev, ((*(tx_pkt)).mem).base, ((((*(tx_pkt)).mem).size) as u64), (((1 as i32)) as u32), (0 as u64));
                        } else {
                            ((*(tx_pkt)).mem).phys_base = ((*(desc).wrapping_offset((i) as isize))).dma_address;
                            (*(tx_pkt)).no_unmap_dma = ((1 as i32)) != 0;
                        }
                    } else {
                        ((*(tx_pkt)).mem).base = ((((*(desc).wrapping_offset((i) as isize))).frag) as *mut core::ffi::c_void);
                        ((*(tx_pkt)).mem).size = ((((*(desc).wrapping_offset((i) as isize))).len) as u32);
                        if (!(((*(desc).wrapping_offset((i) as isize))).dma_address_valid)) {
                            ((*(tx_pkt)).mem).phys_base = __skb_frag_dma_map((*(ipa3_ctx)).pdev, ((((*(desc).wrapping_offset((i) as isize))).frag) as *const skb_frag), (0 as u64), ((((*(tx_pkt)).mem).size) as u64), (((1 as i32)) as u32));
                        } else {
                            ((*(tx_pkt)).mem).phys_base = ((*(desc).wrapping_offset((i) as isize))).dma_address;
                            (*(tx_pkt)).no_unmap_dma = ((1 as i32)) != 0;
                        }
                    }
                    if (dma_mapping_error((*(ipa3_ctx)).pdev, ((*(tx_pkt)).mem).phys_base)) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d failed to do dma map.\n\0".as_ptr()) as *const u8), ((b"ipa3_send\0".as_ptr()) as *const u8), (749 as i32)) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to do dma map.\n\0".as_ptr()) as *const u8), ((b"ipa3_send\0".as_ptr()) as *const u8), (749 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to do dma map.\n\0".as_ptr()) as *const u8), ((b"ipa3_send\0".as_ptr()) as *const u8), (749 as i32));
                                    }
                                }
                            }
                        }
                        result = ((14 as i32)).wrapping_neg();
                        break '__lbl_failure_dma_map;
                    }
                    (*(tx_pkt)).sys = sys;
                    (*(tx_pkt)).callback = ((*(desc).wrapping_offset((i) as isize))).callback;
                    (*(tx_pkt)).user1 = ((*(desc).wrapping_offset((i) as isize))).user1;
                    (*(tx_pkt)).user2 = ((*(desc).wrapping_offset((i) as isize))).user2;
                    (*(tx_pkt)).xmit_done = ((0 as i32)) != 0;
                    list_add_tail((((&raw mut (*(tx_pkt)).link)) as *mut list_head), (((&raw mut (*(sys)).head_desc_list)) as *mut list_head));
                    { let __lp = ((&raw mut (*(sys)).len)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    ((*((((&raw mut (gsi_xfer))) as *mut gsi_xfer_elem)).wrapping_offset((i) as isize))).addr = ((*(tx_pkt)).mem).phys_base;
                    if ((((*(desc).wrapping_offset((i) as isize))).r#type) == ((((3 as i32)) as u32))) {
                        ((*((((&raw mut (gsi_xfer))) as *mut gsi_xfer_elem)).wrapping_offset((i) as isize))).len = ((*(desc).wrapping_offset((i) as isize))).opcode;
                        ((*((((&raw mut (gsi_xfer))) as *mut gsi_xfer_elem)).wrapping_offset((i) as isize))).r#type = (((1 as i32)) as u32);
                    } else {
                        ((*((((&raw mut (gsi_xfer))) as *mut gsi_xfer_elem)).wrapping_offset((i) as isize))).len = ((*(desc).wrapping_offset((i) as isize))).len;
                        ((*((((&raw mut (gsi_xfer))) as *mut gsi_xfer_elem)).wrapping_offset((i) as isize))).r#type = (0 as u32);
                    }
                    if ((((i) as u32)) == (((num_desc).wrapping_sub((((1 as i32)) as u32))))) {
                        if ((((((((*(ipa3_ctx)).tx_poll) as i32)) != 0) || ((!((*(sys)).use_comm_evt_ring))))) || ((({ let __a: u32 = (*(sys)).pkt_sent; let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as u32))))) {
                            { let __lp = ((&raw mut ((*((((&raw mut (gsi_xfer))) as *mut gsi_xfer_elem)).wrapping_offset((i) as isize))).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((512 as i32)) as u16))); *__lp = __nv; __nv };
                            { let __lp = ((&raw mut ((*((((&raw mut (gsi_xfer))) as *mut gsi_xfer_elem)).wrapping_offset((i) as isize))).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((1024 as i32)) as u16))); *__lp = __nv; __nv };
                            hrtimer_try_to_cancel((((&raw mut (*(sys)).db_timer)) as *mut hrtimer));
                            (*(sys)).nop_pending = ((0 as i32)) != 0;
                        } else {
                            send_nop = ((1 as i32)) != 0;
                        }
                        ((*((((&raw mut (gsi_xfer))) as *mut gsi_xfer_elem)).wrapping_offset((i) as isize))).xfer_user_data = ((tx_pkt_first) as *mut core::ffi::c_void);
                    } else {
                        { let __lp = ((&raw mut ((*((((&raw mut (gsi_xfer))) as *mut gsi_xfer_elem)).wrapping_offset((i) as isize))).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u16))); *__lp = __nv; __nv };
                    }
                }
            }
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ch:%lu queue xfer\n\0".as_ptr()) as *const u8), ((b"ipa3_send\0".as_ptr()) as *const u8), (799 as i32), (*((*(sys)).ep)).gsi_chan_hdl);
                    }
                }
            }
            result = gsi_queue_xfer((*((*(sys)).ep)).gsi_chan_hdl, ((num_desc) as u16), (((&raw mut (gsi_xfer))) as *mut gsi_xfer_elem), ((1 as i32)) != 0);
            if ((result) != ((0 as i32))) {
                {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_send\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d GSI xfer failed.\n\0".as_ptr()) as *const u8), ((b"ipa3_send\0".as_ptr()) as *const u8), (803 as i32)) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d GSI xfer failed.\n\0".as_ptr()) as *const u8), ((b"ipa3_send\0".as_ptr()) as *const u8), (803 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d GSI xfer failed.\n\0".as_ptr()) as *const u8), ((b"ipa3_send\0".as_ptr()) as *const u8), (803 as i32));
                            }
                        }
                    }
                }
                result = ((14 as i32)).wrapping_neg();
                break '__lbl_failure;
            }
            if (((((send_nop) as i32)) != 0) && ((!((*(sys)).nop_pending)))) {
                (*(sys)).nop_pending = ((1 as i32)) != 0;
            } else {
                send_nop = ((0 as i32)) != 0;
            }
            { let __lp = ((&raw mut (*(sys)).pkt_sent)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            spin_unlock_bh((((&raw mut (*(sys)).spinlock)) as *mut spinlock));
            if send_nop {
                time = ktime_set((0 as i64), (((2000000 as i32)) as u64));
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d scheduling timer for ch %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_send\0".as_ptr()) as *const u8), (821 as i32), (*((*(sys)).ep)).gsi_chan_hdl);
                        }
                    }
                }
                hrtimer_start((((&raw mut (*(sys)).db_timer)) as *mut hrtimer), time, (((1 as i32)) as u32));
            }
            (*(ipa3_ctx)).tag_process_before_gating = ((1 as i32)) != 0;
            return (0 as i32);
        } // label: failure_dma_map
        kmem_cache_free((*(ipa3_ctx)).tx_pkt_wrapper_cache, ((tx_pkt) as *mut core::ffi::c_void));
    } // label: failure
    ipahal_destroy_imm_cmd(tag_pyld_ret);
    tx_pkt = tx_pkt_first;
    {
        j = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < (i))) { break '__kf_loop_2; }
            next_pkt = { {
}
(((((((((*(tx_pkt)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_tx_pkt_wrapper) };
            list_del((((&raw mut (*(tx_pkt)).link)) as *mut list_head));
            { let __lp = ((&raw mut (*(sys)).len)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            if (!((*(tx_pkt)).no_unmap_dma)) {
                if ((((*(desc).wrapping_offset((j) as isize))).r#type) != ((((2 as i32)) as u32))) {
                    dma_unmap_single_attrs((*(ipa3_ctx)).pdev, ((*(tx_pkt)).mem).phys_base, ((((*(tx_pkt)).mem).size) as u64), (((1 as i32)) as u32), (0 as u64));
                } else {
                    dma_unmap_page_attrs((*(ipa3_ctx)).pdev, ((*(tx_pkt)).mem).phys_base, ((((*(tx_pkt)).mem).size) as u64), (((1 as i32)) as u32), (0 as u64));
                }
            }
            kmem_cache_free((*(ipa3_ctx)).tx_pkt_wrapper_cache, ((tx_pkt) as *mut core::ffi::c_void));
            tx_pkt = next_pkt;
        }
    }
    spin_unlock_bh((((&raw mut (*(sys)).spinlock)) as *mut spinlock));
    return result;
    0 as i32
}

// source line 874
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_send_one(mut sys: *mut ipa3_sys_context, mut desc: *mut ipa3_desc, mut in_atomic: bool) -> i32 {
    return ipa3_send(sys, (((1 as i32)) as u32), desc, in_atomic);
}

// source line 889
unsafe extern "C" fn ipa3_transport_irq_cmd_ack(mut user1: *mut core::ffi::c_void, mut user2: i32) {
    let mut desc: *mut ipa3_desc = ((user1) as *mut ipa3_desc);
    if ({ let mut __ret_warn_on: i32 = (((!((!((!(!(desc).is_null()))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"desc is NULL\0".as_ptr()) as *const u8));
    __kabi_asm_ipam_ipa_dp_25();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return;
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d got ack for cmd=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_transport_irq_cmd_ack\0".as_ptr()) as *const u8), (896 as i32), (((*(desc)).opcode) as i32));
            }
        }
    }
    complete((((&raw mut (*(desc)).xfer_done)) as *mut completion));
}

// source line 910
unsafe extern "C" fn ipa3_transport_irq_cmd_ack_free(mut tag_comp: *mut core::ffi::c_void, mut ignored: i32) {
    let mut comp: *mut ipa3_tag_completion = ((tag_comp) as *mut ipa3_tag_completion);
    if (!(!(comp).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d comp is NULL\n\0".as_ptr()) as *const u8), ((b"ipa3_transport_irq_cmd_ack_free\0".as_ptr()) as *const u8), (915 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d comp is NULL\n\0".as_ptr()) as *const u8), ((b"ipa3_transport_irq_cmd_ack_free\0".as_ptr()) as *const u8), (915 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d comp is NULL\n\0".as_ptr()) as *const u8), ((b"ipa3_transport_irq_cmd_ack_free\0".as_ptr()) as *const u8), (915 as i32));
                    }
                }
            }
        }
        return;
    }
    complete((((&raw mut (*(comp)).comp)) as *mut completion));
    if ((atomic_dec_return((((&raw mut (*(comp)).cnt)) as *mut atomic_t))) == ((0 as i32))) {
        kfree(((comp) as *const core::ffi::c_void));
    }
}

// source line 934
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_send_cmd(mut num_desc: u16, mut descr: *mut ipa3_desc) -> i32 {
    let mut desc: *mut ipa3_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_desc);
    let mut i: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    let mut sys: *mut ipa3_sys_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_sys_context);
    let mut ep_idx: i32 = 0 as i32;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut __ret_warn_on__1: i32 = 0 as i32;
    let mut log_info__2: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_bail: {
        result = (0 as i32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((num_desc) as i32)))) { break '__kf_loop_1; }
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d sending imm cmd %d\n\0".as_ptr()) as *const u8), ((b"ipa3_send_cmd\0".as_ptr()) as *const u8), (942 as i32), ((((*(descr).wrapping_offset((i) as isize))).opcode) as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d sending imm cmd %d\n\0".as_ptr()) as *const u8), ((b"ipa3_send_cmd\0".as_ptr()) as *const u8), (942 as i32), ((((*(descr).wrapping_offset((i) as isize))).opcode) as i32));
                        }
                    }
                }
            }
        }
        ep_idx = ipa_get_ep_mapping((((36 as i32)) as u32));
        if ((((1 as i32)).wrapping_neg()) == (ep_idx)) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Client %u is not mapped\n\0".as_ptr()) as *const u8), ((b"ipa3_send_cmd\0".as_ptr()) as *const u8), (947 as i32), (36 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Client %u is not mapped\n\0".as_ptr()) as *const u8), ((b"ipa3_send_cmd\0".as_ptr()) as *const u8), (947 as i32), (36 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Client %u is not mapped\n\0".as_ptr()) as *const u8), ((b"ipa3_send_cmd\0".as_ptr()) as *const u8), (947 as i32), (36 as i32));
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        sys = ((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ep_idx) as isize))).sys;
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (952 as i32);
            (log_info).r#type = (((1 as i32)) as u32);
            (log_info).id_string = ((b"ipa3_send_cmd\0".as_ptr()) as *const u8);
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        if ((((num_desc) as i32)) == ((1 as i32))) {
            init_completion((((&raw mut (*(descr)).xfer_done)) as *mut completion));
            if ((((*(descr)).callback).is_some()) || (!((*(descr)).user1).is_null())) {
                { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_dp_26();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
            }
            (*(descr)).callback = Some(ipa3_transport_irq_cmd_ack);
            (*(descr)).user1 = ((descr) as *mut core::ffi::c_void);
            if (ipa3_send_one(sys, descr, ((1 as i32)) != 0)) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d fail to send immediate command\n\0".as_ptr()) as *const u8), ((b"ipa3_send_cmd\0".as_ptr()) as *const u8), (963 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to send immediate command\n\0".as_ptr()) as *const u8), ((b"ipa3_send_cmd\0".as_ptr()) as *const u8), (963 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to send immediate command\n\0".as_ptr()) as *const u8), ((b"ipa3_send_cmd\0".as_ptr()) as *const u8), (963 as i32));
                            }
                        }
                    }
                }
                result = ((14 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
            wait_for_completion((((&raw mut (*(descr)).xfer_done)) as *mut completion));
        } else {
            desc = ((((descr).wrapping_offset((((((num_desc) as i32)).wrapping_sub((1 as i32)))) as isize))) as *mut ipa3_desc);
            init_completion((((&raw mut (*(desc)).xfer_done)) as *mut completion));
            if ((((*(desc)).callback).is_some()) || (!((*(desc)).user1).is_null())) {
                { let mut __ret_warn_on__1: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__1) != 0) {
    __kabi_asm_ipam_ipa_dp_27();
}
((core::hint::unlikely((__ret_warn_on__1) != 0)) as i64) };
            }
            (*(desc)).callback = Some(ipa3_transport_irq_cmd_ack);
            (*(desc)).user1 = ((desc) as *mut core::ffi::c_void);
            if (ipa3_send(sys, ((num_desc) as u32), descr, ((1 as i32)) != 0)) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d fail to send multiple immediate command set\n\0".as_ptr()) as *const u8), ((b"ipa3_send_cmd\0".as_ptr()) as *const u8), (978 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to send multiple immediate command set\n\0".as_ptr()) as *const u8), ((b"ipa3_send_cmd\0".as_ptr()) as *const u8), (978 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to send multiple immediate command set\n\0".as_ptr()) as *const u8), ((b"ipa3_send_cmd\0".as_ptr()) as *const u8), (978 as i32));
                            }
                        }
                    }
                }
                result = ((14 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
            wait_for_completion((((&raw mut (*(desc)).xfer_done)) as *mut completion));
        }
    } // label: bail
    {
        (log_info__2).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
        (log_info__2).line = (986 as i32);
        (log_info__2).r#type = (((1 as i32)) as u32);
        (log_info__2).id_string = ((b"ipa3_send_cmd\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info__2))) as *mut ipa_active_client_logging_info));
    }
    return result;
    0 as i32
}

// source line 1002
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_send_cmd_timeout(mut num_desc: u16, mut descr: *mut ipa3_desc, mut timeout: u32) -> i32 {
    let mut desc: *mut ipa3_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_desc);
    let mut i: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    let mut sys: *mut ipa3_sys_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_sys_context);
    let mut ep_idx: i32 = 0 as i32;
    let mut completed: i32 = 0 as i32;
    let mut comp: *mut ipa3_tag_completion = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_tag_completion);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut __ret_warn_on__1: i32 = 0 as i32;
    '__lbl_bail: {
        result = (0 as i32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((num_desc) as i32)))) { break '__kf_loop_1; }
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d sending imm cmd %d\n\0".as_ptr()) as *const u8), ((b"ipa3_send_cmd_timeout\0".as_ptr()) as *const u8), (1012 as i32), ((((*(descr).wrapping_offset((i) as isize))).opcode) as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d sending imm cmd %d\n\0".as_ptr()) as *const u8), ((b"ipa3_send_cmd_timeout\0".as_ptr()) as *const u8), (1012 as i32), ((((*(descr).wrapping_offset((i) as isize))).opcode) as i32));
                        }
                    }
                }
            }
        }
        ep_idx = ipa_get_ep_mapping((((36 as i32)) as u32));
        if ((((1 as i32)).wrapping_neg()) == (ep_idx)) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Client %u is not mapped\n\0".as_ptr()) as *const u8), ((b"ipa3_send_cmd_timeout\0".as_ptr()) as *const u8), (1017 as i32), (36 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Client %u is not mapped\n\0".as_ptr()) as *const u8), ((b"ipa3_send_cmd_timeout\0".as_ptr()) as *const u8), (1017 as i32), (36 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Client %u is not mapped\n\0".as_ptr()) as *const u8), ((b"ipa3_send_cmd_timeout\0".as_ptr()) as *const u8), (1017 as i32), (36 as i32));
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        comp = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa3_tag_completion);
        if (!(!(comp).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        init_completion((((&raw mut (*(comp)).comp)) as *mut completion));
        atomic_set((((&raw mut (*(comp)).cnt)) as *mut atomic_t), (2 as i32));
        sys = ((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ep_idx) as isize))).sys;
        if ((((num_desc) as i32)) == ((1 as i32))) {
            if ((((*(descr)).callback).is_some()) || (!((*(descr)).user1).is_null())) {
                { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_dp_28();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
            }
            (*(descr)).callback = Some(ipa3_transport_irq_cmd_ack_free);
            (*(descr)).user1 = ((comp) as *mut core::ffi::c_void);
            if (ipa3_send_one(sys, descr, ((1 as i32)) != 0)) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d fail to send immediate command\n\0".as_ptr()) as *const u8), ((b"ipa3_send_cmd_timeout\0".as_ptr()) as *const u8), (1039 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to send immediate command\n\0".as_ptr()) as *const u8), ((b"ipa3_send_cmd_timeout\0".as_ptr()) as *const u8), (1039 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to send immediate command\n\0".as_ptr()) as *const u8), ((b"ipa3_send_cmd_timeout\0".as_ptr()) as *const u8), (1039 as i32));
                            }
                        }
                    }
                }
                kfree(((comp) as *const core::ffi::c_void));
                result = ((14 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
        } else {
            desc = ((((descr).wrapping_offset((((((num_desc) as i32)).wrapping_sub((1 as i32)))) as isize))) as *mut ipa3_desc);
            if ((((*(desc)).callback).is_some()) || (!((*(desc)).user1).is_null())) {
                { let mut __ret_warn_on__1: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__1) != 0) {
    __kabi_asm_ipam_ipa_dp_29();
}
((core::hint::unlikely((__ret_warn_on__1) != 0)) as i64) };
            }
            (*(desc)).callback = Some(ipa3_transport_irq_cmd_ack_free);
            (*(desc)).user1 = ((comp) as *mut core::ffi::c_void);
            if (ipa3_send(sys, ((num_desc) as u32), descr, ((1 as i32)) != 0)) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d fail to send multiple immediate command set\n\0".as_ptr()) as *const u8), ((b"ipa3_send_cmd_timeout\0".as_ptr()) as *const u8), (1053 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to send multiple immediate command set\n\0".as_ptr()) as *const u8), ((b"ipa3_send_cmd_timeout\0".as_ptr()) as *const u8), (1053 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to send multiple immediate command set\n\0".as_ptr()) as *const u8), ((b"ipa3_send_cmd_timeout\0".as_ptr()) as *const u8), (1053 as i32));
                            }
                        }
                    }
                }
                kfree(((comp) as *const core::ffi::c_void));
                result = ((14 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
        }
        completed = ((wait_for_completion_timeout((((&raw mut (*(comp)).comp)) as *mut completion), msecs_to_jiffies(timeout))) as i32);
        if (!((completed) != 0)) {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d timeout waiting for imm-cmd ACK\n\0".as_ptr()) as *const u8), ((b"ipa3_send_cmd_timeout\0".as_ptr()) as *const u8), (1063 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d timeout waiting for imm-cmd ACK\n\0".as_ptr()) as *const u8), ((b"ipa3_send_cmd_timeout\0".as_ptr()) as *const u8), (1063 as i32));
                        }
                    }
                }
            }
            result = ((16 as i32)).wrapping_neg();
        }
        if ((atomic_dec_return((((&raw mut (*(comp)).cnt)) as *mut atomic_t))) == ((0 as i32))) {
            kfree(((comp) as *const core::ffi::c_void));
        }
    } // label: bail
    return result;
    0 as i32
}

// source line 1088
unsafe extern "C" fn ipa3_handle_rx_core(mut sys: *mut ipa3_sys_context, mut process_all: bool, mut in_poll_state: bool) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut cnt: i32 = (0 as i32);
    let mut notify: gsi_chan_xfer_notify = { let mut __init: gsi_chan_xfer_notify = core::mem::zeroed();
__init.chan_user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
    '__kf_loop_1: while ((if (((in_poll_state) as i32)) != 0 { atomic_read((((((&raw mut (*(sys)).curr_polling_state)) as *mut atomic_t)) as *const atomic_t)) } else { (((!((atomic_read((((((&raw mut (*(sys)).curr_polling_state)) as *mut atomic_t)) as *const atomic_t))) != 0))) as i32) })) != 0 {
        if (((cnt) != 0) && ((!(process_all)))) {
            break '__kf_loop_1;
        }
        ret = ipa_poll_gsi_pkt(sys, (((&raw mut (notify))) as *mut gsi_chan_xfer_notify));
        if (ret) != 0 {
            break '__kf_loop_1;
        }
        if (((((*((*(sys)).ep)).client) == ((((45 as i32)) as u32)))) || ((((*((*(sys)).ep)).client) == ((((47 as i32)) as u32))))) {
            ipa3_dma_memcpy_notify(sys);
        } else {
            if (((((((((((*((*(sys)).ep)).client) == ((((11 as i32)) as u32)))) || ((((*((*(sys)).ep)).client) == ((((13 as i32)) as u32)))))) || ((((*((*(sys)).ep)).client) == ((((15 as i32)) as u32)))))) || ((((*((*(sys)).ep)).client) == ((((119 as i32)) as u32)))))) || ((((*((*(sys)).ep)).client) == ((((17 as i32)) as u32))))) {
                ipa3_wlan_wq_rx_common(sys, (((&raw mut (notify))) as *mut gsi_chan_xfer_notify));
            } else {
                ipa3_wq_rx_common(sys, (((&raw mut (notify))) as *mut gsi_chan_xfer_notify));
            }
        }
        { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv };
    }
    return cnt;
}

// source line 1122
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __ipa3_update_curr_poll_state(mut client: u32, mut state: i32) {
    let mut ep_idx: i32 = ((1 as i32)).wrapping_neg();
    match ((client) as i128) {
        95 => '__kf_sw_1: {
            ep_idx = ipa_get_ep_mapping((((35 as i32)) as u32));
            break '__kf_sw_1;
        },
        35 => '__kf_sw_1: {
            ep_idx = ipa_get_ep_mapping((((95 as i32)) as u32));
            break '__kf_sw_1;
        },
        127 => '__kf_sw_1: {
            ep_idx = ipa_get_ep_mapping((((33 as i32)) as u32));
            break '__kf_sw_1;
        },
        33 => '__kf_sw_1: {
            ep_idx = ipa_get_ep_mapping((((127 as i32)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    if ((((ep_idx) != (((1 as i32)).wrapping_neg()))) && (!(((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ep_idx) as isize))).sys).is_null())) {
        atomic_set((((&raw mut (*(((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ep_idx) as isize))).sys)).curr_polling_state)) as *mut atomic_t), state);
    }
}

// source line 1148
unsafe extern "C" fn ipa3_tx_switch_to_intr_mode(mut sys: *mut ipa3_sys_context) -> i32 {
    let mut ret: i32 = 0 as i32;
    atomic_set((((&raw mut (*(sys)).curr_polling_state)) as *mut atomic_t), (0 as i32));
    __ipa3_update_curr_poll_state((*((*(sys)).ep)).client, (0 as i32));
    ret = gsi_config_channel_mode((*((*(sys)).ep)).gsi_chan_hdl, (0 as u32));
    if ((((ret) != ((0 as i32)))) && ((!((atomic_read((((((&raw mut (*(sys)).curr_polling_state)) as *mut atomic_t)) as *const atomic_t))) != 0)))) {
        if ((ret) == (((13 as i32)).wrapping_neg())) {
            atomic_set((((&raw mut (*(sys)).curr_polling_state)) as *mut atomic_t), (1 as i32));
            __ipa3_update_curr_poll_state((*((*(sys)).ep)).client, (1 as i32));
        } else {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Failed to switch to intr mode %d ch_id %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_tx_switch_to_intr_mode\0".as_ptr()) as *const u8), (1162 as i32), atomic_read((((((&raw mut (*(sys)).curr_polling_state)) as *mut atomic_t)) as *const atomic_t)), (*((*(sys)).ep)).gsi_chan_hdl) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to switch to intr mode %d ch_id %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_tx_switch_to_intr_mode\0".as_ptr()) as *const u8), (1162 as i32), atomic_read((((((&raw mut (*(sys)).curr_polling_state)) as *mut atomic_t)) as *const atomic_t)), (*((*(sys)).ep)).gsi_chan_hdl);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to switch to intr mode %d ch_id %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_tx_switch_to_intr_mode\0".as_ptr()) as *const u8), (1162 as i32), atomic_read((((((&raw mut (*(sys)).curr_polling_state)) as *mut atomic_t)) as *const atomic_t)), (*((*(sys)).ep)).gsi_chan_hdl);
                        }
                    }
                }
            }
        }
    }
    return ret;
}

// source line 1171
unsafe extern "C" fn ipa3_rx_switch_to_intr_mode(mut sys: *mut ipa3_sys_context) -> i32 {
    let mut ret: i32 = 0 as i32;
    atomic_set((((&raw mut (*(sys)).curr_polling_state)) as *mut atomic_t), (0 as i32));
    __ipa3_update_curr_poll_state((*((*(sys)).ep)).client, (0 as i32));
    ipa_pm_deferred_deactivate((*(sys)).pm_hdl);
    ipa3_dec_release_wakelock();
    ret = gsi_config_channel_mode((*((*(sys)).ep)).gsi_chan_hdl, (0 as u32));
    if ((((ret) != ((0 as i32)))) && ((!((atomic_read((((((&raw mut (*(sys)).curr_polling_state)) as *mut atomic_t)) as *const atomic_t))) != 0)))) {
        if ((ret) == (((13 as i32)).wrapping_neg())) {
            ipa3_inc_acquire_wakelock();
            atomic_set((((&raw mut (*(sys)).curr_polling_state)) as *mut atomic_t), (1 as i32));
            __ipa3_update_curr_poll_state((*((*(sys)).ep)).client, (1 as i32));
        } else {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Failed to switch to intr mode %d ch_id %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_rx_switch_to_intr_mode\0".as_ptr()) as *const u8), (1189 as i32), atomic_read((((((&raw mut (*(sys)).curr_polling_state)) as *mut atomic_t)) as *const atomic_t)), (*((*(sys)).ep)).gsi_chan_hdl) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to switch to intr mode %d ch_id %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_rx_switch_to_intr_mode\0".as_ptr()) as *const u8), (1189 as i32), atomic_read((((((&raw mut (*(sys)).curr_polling_state)) as *mut atomic_t)) as *const atomic_t)), (*((*(sys)).ep)).gsi_chan_hdl);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to switch to intr mode %d ch_id %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_rx_switch_to_intr_mode\0".as_ptr()) as *const u8), (1189 as i32), atomic_read((((((&raw mut (*(sys)).curr_polling_state)) as *mut atomic_t)) as *const atomic_t)), (*((*(sys)).ep)).gsi_chan_hdl);
                        }
                    }
                }
            }
        }
    }
    return ret;
}

// source line 1204
unsafe extern "C" fn ipa3_handle_rx(mut sys: *mut ipa3_sys_context) {
    let mut client_type: u32 = 0 as u32;
    let mut inactive_cycles: i32 = 0 as i32;
    let mut cnt: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: start_poll
            1 => {
                ipa_pm_activate_sync((*(sys)).pm_hdl);
                inactive_cycles = (0 as i32);
                '__kf_loop_1: loop {
                    '__kf_dw_1: {
                        cnt = ipa3_handle_rx_core(sys, ((1 as i32)) != 0, ((1 as i32)) != 0);
                        if ((cnt) == ((0 as i32))) {
                            { let __old = inactive_cycles; let __nv = (__old).wrapping_add(1); inactive_cycles = __nv; __old };
                        } else {
                            inactive_cycles = (0 as i32);
                        }
                        trace_idle_sleep_enter3((((*((*(sys)).ep)).client) as u64));
                        usleep_range((((1010 as i32)) as u64), (((1050 as i32)) as u64));
                        trace_idle_sleep_exit3((((*((*(sys)).ep)).client) as u64));
                        if (((*(sys)).len) == ((0 as u32))) {
                            break '__kf_loop_1;
                        }
                    }
                    if !(((inactive_cycles) <= ((40 as i32)))) { break '__kf_loop_1; }
                }
                trace_poll_to_intr3((((*((*(sys)).ep)).client) as u64));
                ret = ipa3_rx_switch_to_intr_mode(sys);
                if ((ret) == (((13 as i32)).wrapping_neg())) {
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                if (((((*((*(sys)).ep)).client) == ((((35 as i32)) as u32)))) || ((((*((*(sys)).ep)).client) == ((((95 as i32)) as u32))))) {
                    client_type = (((95 as i32)) as u32);
                } else {
                    if (((((*((*(sys)).ep)).client) == ((((33 as i32)) as u32)))) || ((((*((*(sys)).ep)).client) == ((((127 as i32)) as u32))))) {
                        client_type = (((127 as i32)) as u32);
                    } else {
                        client_type = (*((*(sys)).ep)).client;
                    }
                }
                {
                    (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
                    (log_info).line = (1247 as i32);
                    (log_info).r#type = (0 as u32);
                    (log_info).id_string = (if ((((client_type) < ((0 as u32)))) || (((client_type) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((client_type) as isize)) });
                    ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                }
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 1250
unsafe extern "C" fn ipa3_switch_to_intr_rx_work_func(mut work: *mut work_struct) {
    let mut dwork: *mut delayed_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut delayed_work);
    let mut sys: *mut ipa3_sys_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_sys_context);
    dwork = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut delayed_work) };
    sys = { {
}
(((((((dwork) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_sys_context) };
    if ((!((*(sys)).napi_obj).is_null()) || ((((*((*(sys)).ep)).client) == ((((105 as i32)) as u32))))) {
        ipa_assert();
    } else {
        ipa3_handle_rx(sys);
    }
}

// source line 1265
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_ring_doorbell_timer_fn(mut param: *mut hrtimer) -> u32 {
    let mut sys: *mut ipa3_sys_context = { {
}
(((((((param) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1816 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_sys_context) };
    queue_work((*(sys)).wq, (((&raw mut (*(sys)).work)) as *mut work_struct));
    return (0 as u32);
}

// source line 1274
unsafe extern "C" fn ipa_pm_sys_pipe_cb(mut p: *mut core::ffi::c_void, mut event: u32) {
    let mut sys: *mut ipa3_sys_context = ((p) as *mut ipa3_sys_context);
    match ((event) as i128) {
        0 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d calling wakeup for client %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_sys_pipe_cb\0".as_ptr()) as *const u8), (1290 as i32), (*((*(sys)).ep)).client);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d calling wakeup for client %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_sys_pipe_cb\0".as_ptr()) as *const u8), (1290 as i32), (*((*(sys)).ep)).client);
                        }
                    }
                }
            }
            if (((*((*(sys)).ep)).client) == ((((35 as i32)) as u32))) {
                {
                    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
                    (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
                    (log_info).line = (1292 as i32);
                    (log_info).r#type = (((3 as i32)) as u32);
                    (log_info).id_string = ((b"PIPE_SUSPEND_WAN\0".as_ptr()) as *const u8);
                    ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                }
                usleep_range((((1000 as i32)) as u64), (((1005 as i32)) as u64));
                {
                    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
                    (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
                    (log_info).line = (1295 as i32);
                    (log_info).r#type = (((3 as i32)) as u32);
                    (log_info).id_string = ((b"PIPE_SUSPEND_WAN\0".as_ptr()) as *const u8);
                    ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                }
            } else {
                if (((*((*(sys)).ep)).client) == ((((33 as i32)) as u32))) {
                    {
                        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
                        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
                        (log_info).line = (1297 as i32);
                        (log_info).r#type = (((3 as i32)) as u32);
                        (log_info).id_string = ((b"PIPE_SUSPEND_LAN\0".as_ptr()) as *const u8);
                        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                    }
                    usleep_range((((1000 as i32)) as u64), (((1005 as i32)) as u64));
                    {
                        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
                        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
                        (log_info).line = (1300 as i32);
                        (log_info).r#type = (((3 as i32)) as u32);
                        (log_info).id_string = ((b"PIPE_SUSPEND_LAN\0".as_ptr()) as *const u8);
                        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                    }
                } else {
                    if (((*((*(sys)).ep)).client) == ((((83 as i32)) as u32))) {
                        {
                            let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
                            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
                            (log_info).line = (1302 as i32);
                            (log_info).r#type = (((3 as i32)) as u32);
                            (log_info).id_string = ((b"PIPE_SUSPEND_ODL\0".as_ptr()) as *const u8);
                            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                        }
                        usleep_range((((1000 as i32)) as u64), (((1005 as i32)) as u64));
                        {
                            let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
                            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
                            (log_info).line = (1305 as i32);
                            (log_info).r#type = (((3 as i32)) as u32);
                            (log_info).id_string = ((b"PIPE_SUSPEND_ODL\0".as_ptr()) as *const u8);
                            ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                        }
                    } else {
                        if (((*((*(sys)).ep)).client) == ((((95 as i32)) as u32))) {
                            {
                                let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
                                (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
                                (log_info).line = (1307 as i32);
                                (log_info).r#type = (((3 as i32)) as u32);
                                (log_info).id_string = ((b"PIPE_SUSPEND_COAL\0".as_ptr()) as *const u8);
                                ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                            }
                            usleep_range((((1000 as i32)) as u64), (((1005 as i32)) as u64));
                            {
                                let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
                                (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
                                (log_info).line = (1310 as i32);
                                (log_info).r#type = (((3 as i32)) as u32);
                                (log_info).id_string = ((b"PIPE_SUSPEND_COAL\0".as_ptr()) as *const u8);
                                ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                            }
                        } else {
                            if (((*((*(sys)).ep)).client) == ((((127 as i32)) as u32))) {
                                {
                                    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
                                    (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
                                    (log_info).line = (1312 as i32);
                                    (log_info).r#type = (((3 as i32)) as u32);
                                    (log_info).id_string = ((b"PIPE_SUSPEND_LAN_COAL\0".as_ptr()) as *const u8);
                                    ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                                }
                                usleep_range((((1000 as i32)) as u64), (((1005 as i32)) as u64));
                                {
                                    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
                                    (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
                                    (log_info).line = (1315 as i32);
                                    (log_info).r#type = (((3 as i32)) as u32);
                                    (log_info).id_string = ((b"PIPE_SUSPEND_LAN_COAL\0".as_ptr()) as *const u8);
                                    ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                                }
                            } else {
                                if (((*((*(sys)).ep)).client) == ((((105 as i32)) as u32))) {
                                    {
                                        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
                                        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
                                        (log_info).line = (1317 as i32);
                                        (log_info).r#type = (((3 as i32)) as u32);
                                        (log_info).id_string = ((b"PIPE_SUSPEND_LOW_LAT\0".as_ptr()) as *const u8);
                                        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                                    }
                                    usleep_range((((1000 as i32)) as u64), (((1005 as i32)) as u64));
                                    {
                                        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
                                        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
                                        (log_info).line = (1320 as i32);
                                        (log_info).r#type = (((3 as i32)) as u32);
                                        (log_info).id_string = ((b"PIPE_SUSPEND_LOW_LAT\0".as_ptr()) as *const u8);
                                        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                                    }
                                } else {
                                    if (((*((*(sys)).ep)).client) == ((((121 as i32)) as u32))) {
                                        {
                                            let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
                                            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
                                            (log_info).line = (1322 as i32);
                                            (log_info).r#type = (((3 as i32)) as u32);
                                            (log_info).id_string = ((b"PIPE_SUSPEND_LOW_LAT_DATA\0".as_ptr()) as *const u8);
                                            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                                        }
                                        usleep_range((((1000 as i32)) as u64), (((1005 as i32)) as u64));
                                        {
                                            let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
                                            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
                                            (log_info).line = (1325 as i32);
                                            (log_info).r#type = (((3 as i32)) as u32);
                                            (log_info).id_string = ((b"PIPE_SUSPEND_LOW_LAT_DATA\0".as_ptr()) as *const u8);
                                            ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                                        }
                                    } else {
                                        { {
}
_printk(((b"\x013ipa %s:%d Unexpected event %d\n for client %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_sys_pipe_cb\0".as_ptr()) as *const u8), (1328 as i32), event, (*((*(sys)).ep)).client) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Unexpected event %d\n for client %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_sys_pipe_cb\0".as_ptr()) as *const u8), (1328 as i32), event, (*((*(sys)).ep)).client);
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Unexpected event %d\n for client %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_sys_pipe_cb\0".as_ptr()) as *const u8), (1328 as i32), event, (*((*(sys)).ep)).client);
                                                }
                                            }
                                        }
                                    }
                                }
                            }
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
_printk(((b"\x013ipa %s:%d Unexpected event %d\n for client %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_sys_pipe_cb\0".as_ptr()) as *const u8), (1332 as i32), event, (*((*(sys)).ep)).client) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Unexpected event %d\n for client %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_sys_pipe_cb\0".as_ptr()) as *const u8), (1332 as i32), event, (*((*(sys)).ep)).client);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Unexpected event %d\n for client %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_sys_pipe_cb\0".as_ptr()) as *const u8), (1332 as i32), event, (*((*(sys)).ep)).client);
                        }
                    }
                }
            }
            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_dp_30();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
            return;
        },
    }
}

// source line 1338
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_setup_tput_pipe() -> i32 {
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut ipa_ep_idx: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    let mut sys_in: ipa_sys_connect_params = core::mem::zeroed::<ipa_sys_connect_params>();
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__2: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_fail_setup: {
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((125 as i32)) as u32);
        (sys_in).desc_fifo_sz = (((16 as i32)) as u32);
        ipa_ep_idx = ipa_get_ep_mapping((sys_in).client);
        if ((ipa_ep_idx) == (((1 as i32)).wrapping_neg())) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_tput_pipe\0".as_ptr()) as *const u8), (1350 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_tput_pipe\0".as_ptr()) as *const u8), (1350 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_tput_pipe\0".as_ptr()) as *const u8), (1350 as i32));
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_ep_context);
        if (((*(ep)).valid) == ((1 as i32))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d EP %d already allocated.\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_tput_pipe\0".as_ptr()) as *const u8), (1355 as i32), ipa_ep_idx) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d EP %d already allocated.\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_tput_pipe\0".as_ptr()) as *const u8), (1355 as i32), ipa_ep_idx);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d EP %d already allocated.\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_tput_pipe\0".as_ptr()) as *const u8), (1355 as i32), ipa_ep_idx);
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (1358 as i32);
            (log_info).r#type = (0 as u32);
            (log_info).id_string = (if (((((sys_in).client) < ((0 as u32)))) || ((((sys_in).client) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset(((sys_in).client) as isize)) });
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        memset(((ep) as *mut core::ffi::c_void), (0 as i32), (472 as u64));
        (*(ep)).valid = (1 as i32);
        (*(ep)).client = (sys_in).client;
        result = ipa_gsi_setup_channel((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), ep);
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Failed to setup GSI channel\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_tput_pipe\0".as_ptr()) as *const u8), (1365 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to setup GSI channel\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_tput_pipe\0".as_ptr()) as *const u8), (1365 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to setup GSI channel\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_tput_pipe\0".as_ptr()) as *const u8), (1365 as i32));
                        }
                    }
                }
            }
            break '__lbl_fail_setup;
        }
        result = ipa3_enable_data_path(((ipa_ep_idx) as u32));
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d enable data path failed res=%d ep=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_tput_pipe\0".as_ptr()) as *const u8), (1372 as i32), result, ipa_ep_idx) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d enable data path failed res=%d ep=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_tput_pipe\0".as_ptr()) as *const u8), (1372 as i32), result, ipa_ep_idx);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d enable data path failed res=%d ep=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_tput_pipe\0".as_ptr()) as *const u8), (1372 as i32), result, ipa_ep_idx);
                        }
                    }
                }
            }
            break '__lbl_fail_setup;
        }
        {
            (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
            (log_info__1).line = (1375 as i32);
            (log_info__1).r#type = (0 as u32);
            (log_info__1).id_string = (if (((((sys_in).client) < ((0 as u32)))) || ((((sys_in).client) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset(((sys_in).client) as isize)) });
            ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
        }
        return (0 as i32);
    } // label: fail_setup
    memset((((((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_ep_context)) as *mut core::ffi::c_void), (0 as i32), (480u64));
    {
        (log_info__2).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
        (log_info__2).line = (1380 as i32);
        (log_info__2).r#type = (0 as u32);
        (log_info__2).id_string = (if (((((sys_in).client) < ((0 as u32)))) || ((((sys_in).client) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset(((sys_in).client) as isize)) });
        ipa3_dec_client_disable_clks((((&raw mut (log_info__2))) as *mut ipa_active_client_logging_info));
    }
    return result;
    0 as i32
}

// source line 1384
unsafe extern "C" fn ipa3_schd_freepage_work(mut work: *mut work_struct) {
    let mut dwork: *mut delayed_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut delayed_work);
    let mut sys: *mut ipa3_sys_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_sys_context);
    dwork = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut delayed_work) };
    sys = { {
}
(((((((dwork) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1944 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_sys_context) };
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d WQ scheduled, reschedule sort tasklet\n\0".as_ptr()) as *const u8), ((b"ipa3_schd_freepage_work\0".as_ptr()) as *const u8), (1392 as i32));
            }
        }
    }
    tasklet_schedule((((&raw mut (*(sys)).tasklet_find_freepage)) as *mut tasklet_struct));
}

// source line 1397
unsafe extern "C" fn ipa3_tasklet_find_freepage(mut data: u64) {
    let mut sys: *mut ipa3_sys_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_sys_context);
    let mut rx_pkt: *mut ipa3_rx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rx_pkt_wrapper);
    let mut tmp: *mut ipa3_rx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rx_pkt_wrapper);
    let mut cur_page: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    let mut found_free_page: i32 = (0 as i32);
    let mut temp_head: list_head = core::mem::zeroed::<list_head>();
    sys = ((data) as *mut ipa3_sys_context);
    if (((*(sys)).page_recycle_repl) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_page_repl_ctx))) {
        return;
    }
    INIT_LIST_HEAD((((&raw mut (temp_head))) as *mut list_head));
    spin_lock_bh((((&raw mut (*((*(sys)).common_sys)).spinlock)) as *mut spinlock));
    {
        { { let __v: *mut ipa3_rx_pkt_wrapper = { {
}
((((((((*((((&raw mut (*((*(sys)).page_recycle_repl)).page_repl_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rx_pkt_wrapper) }; rx_pkt = __v; __v }; { let __v: *mut ipa3_rx_pkt_wrapper = { {
}
(((((((((*(rx_pkt)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rx_pkt_wrapper) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut ipa3_rx_pkt_wrapper = tmp; rx_pkt = __v; __v }; { let __v: *mut ipa3_rx_pkt_wrapper = { {
}
(((((((((*(tmp)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rx_pkt_wrapper) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(rx_pkt)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*((*(sys)).page_recycle_repl)).page_repl_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            cur_page = ((*(rx_pkt)).page_data).page;
            if ((page_ref_count(((cur_page) as *const page))) == ((1 as i32))) {
                list_del_init((((&raw mut (*(rx_pkt)).link)) as *mut list_head));
                list_add((((&raw mut (*(rx_pkt)).link)) as *mut list_head), (((&raw mut (temp_head))) as *mut list_head));
                { let __old = found_free_page; let __nv = (__old).wrapping_add(1); found_free_page = __nv; __old };
            }
        }
    }
    if (!((found_free_page) != 0)) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Scheduling WQ not found free pages\n\0".as_ptr()) as *const u8), ((b"ipa3_tasklet_find_freepage\0".as_ptr()) as *const u8), (1424 as i32));
                }
            }
        }
        { let __lp = ((&raw mut ((*(ipa3_ctx)).stats).num_of_times_wq_reschd)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
        queue_delayed_work((*(sys)).freepage_wq, (((&raw mut (*(sys)).freepage_work)) as *mut delayed_work), msecs_to_jiffies((*(ipa3_ctx)).page_wq_reschd_time));
    } else {
        list_splice((((((&raw mut (temp_head))) as *mut list_head)) as *const list_head), (((&raw mut (*((*(sys)).page_recycle_repl)).page_repl_head)) as *mut list_head));
        { let __lp = ((&raw mut ((*(ipa3_ctx)).stats).page_recycle_cnt_in_tasklet)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((found_free_page) as u64)); *__lp = __nv; __nv };
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d found free pages count = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_tasklet_find_freepage\0".as_ptr()) as *const u8), (1433 as i32), found_free_page);
                }
            }
        }
        (*(ipa3_ctx)).free_page_task_scheduled = ((0 as i32)) != 0;
        atomic_set((((&raw mut (*((*(sys)).common_sys)).page_avilable)) as *mut atomic_t), (1 as i32));
    }
    spin_unlock_bh((((&raw mut (*((*(sys)).common_sys)).spinlock)) as *mut spinlock));
}

// source line 1441
unsafe extern "C" fn ipa3_rmnet_mem_notifier(mut this: *mut notifier_block, mut pool_size: u64, mut ptr: *mut core::ffi::c_void) -> i32 {
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d New pool size: %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_mem_notifier\0".as_ptr()) as *const u8), (1444 as i32), pool_size);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d New pool size: %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_mem_notifier\0".as_ptr()) as *const u8), (1444 as i32), pool_size);
                }
            }
        }
    }
    atomic_set((((&raw mut (*(ipa3_ctx)).ipa_temp_pool_capacity)) as *mut atomic_t), ((pool_size) as i32));
    return (0 as i32);
}

// source line 1467
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_setup_sys_pipe(mut sys_in: *mut ipa_sys_connect_params, mut clnt_hdl: *mut u32) -> i32 {
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut i: i32 = 0 as i32;
    let mut ipa_ep_idx: i32 = 0 as i32;
    let mut wan_handle: i32 = 0 as i32;
    let mut lan_handle: i32 = 0 as i32;
    let mut wan_coal_ep_id: i32 = 0 as i32;
    let mut lan_coal_ep_id: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    let mut qmap_cfg: ipahal_reg_coal_qmap_cfg = core::mem::zeroed::<ipahal_reg_coal_qmap_cfg>();
    let mut buff: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut ep_cfg_copy: ipa_ep_cfg = core::mem::zeroed::<ipa_ep_cfg>();
    let mut tx_completion_func: Option<unsafe extern "C" fn(*mut napi_struct, i32) -> i32> = (Option::<unsafe extern "C" fn(*mut napi_struct, i32) -> i32>::None);
    let mut pool_capacity: i32 = 0 as i32;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut pm_reg: ipa_pm_register_params = core::mem::zeroed::<ipa_pm_register_params>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__5: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__8: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__9: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__10: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__11: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__12: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__13: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__14: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__15: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__16: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut temp_pool_capacity: i32 = 0 as i32;
    let mut _res__17: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__18: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut str: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut log_info__19: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__20: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_fail_gen: {
        '__lbl_fail_and_disable_clocks: {
            '__lbl_fail_wq: {
                '__lbl_fail_wq2: {
                    '__lbl_fail_wq3: {
                        '__lbl_fail_pm: {
                            '__lbl_fail_gen2: {
                                '__lbl_fail_napi: {
                                    '__lbl_fail_page_recycle_repl: {
                                        '__lbl_fail_repl: {
                                            '__lbl_fail_gen3: {
                                                result = ((22 as i32)).wrapping_neg();
                                                pool_capacity = (0 as i32);
                                                if ((((sys_in) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_sys_connect_params)))) || (((clnt_hdl) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))))) {
                                                    {
                                                        { {
}
_printk(((b"\x013ipa %s:%d NULL args: sys_in(%p) and/or clnt_hdl(%p)\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1483 as i32), sys_in, clnt_hdl) };
                                                        if !(ipa3_ctx).is_null() {
                                                            {
                                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d NULL args: sys_in(%p) and/or clnt_hdl(%p)\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1483 as i32), sys_in, clnt_hdl);
                                                                }
                                                            }
                                                            {
                                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d NULL args: sys_in(%p) and/or clnt_hdl(%p)\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1483 as i32), sys_in, clnt_hdl);
                                                                }
                                                            }
                                                        }
                                                    }
                                                    break '__lbl_fail_gen;
                                                }
                                                if (((((*(sys_in)).client) >= ((((134 as i32)) as u32)))) || ((((*(sys_in)).desc_fifo_sz) == ((0 as u32))))) {
                                                    {
                                                        { {
}
_printk(((b"\x013ipa %s:%d bad parm client:%d fifo_sz:%d\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1489 as i32), (*(sys_in)).client, (*(sys_in)).desc_fifo_sz) };
                                                        if !(ipa3_ctx).is_null() {
                                                            {
                                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm client:%d fifo_sz:%d\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1489 as i32), (*(sys_in)).client, (*(sys_in)).desc_fifo_sz);
                                                                }
                                                            }
                                                            {
                                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm client:%d fifo_sz:%d\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1489 as i32), (*(sys_in)).client, (*(sys_in)).desc_fifo_sz);
                                                                }
                                                            }
                                                        }
                                                    }
                                                    break '__lbl_fail_gen;
                                                }
                                                if (!((({ let __v: i32 = ipa_get_ep_mapping((*(sys_in)).client); ipa_ep_idx = __v; __v }) != (((1 as i32)).wrapping_neg())))) {
                                                    {
                                                        { {
}
_printk(((b"\x013ipa %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1494 as i32)) };
                                                        if !(ipa3_ctx).is_null() {
                                                            {
                                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1494 as i32));
                                                                }
                                                            }
                                                            {
                                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1494 as i32));
                                                                }
                                                            }
                                                        }
                                                    }
                                                    break '__lbl_fail_gen;
                                                }
                                                ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_ep_context);
                                                if (((*(ep)).valid) == ((1 as i32))) {
                                                    {
                                                        { {
}
_printk(((b"\x013ipa %s:%d EP %d already allocated.\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1500 as i32), ipa_ep_idx) };
                                                        if !(ipa3_ctx).is_null() {
                                                            {
                                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d EP %d already allocated.\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1500 as i32), ipa_ep_idx);
                                                                }
                                                            }
                                                            {
                                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d EP %d already allocated.\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1500 as i32), ipa_ep_idx);
                                                                }
                                                            }
                                                        }
                                                    }
                                                    break '__lbl_fail_gen;
                                                }
                                                (*(clnt_hdl)) = (0 as u32);
                                                wan_coal_ep_id = ipa_get_ep_mapping((((95 as i32)) as u32));
                                                lan_coal_ep_id = ipa_get_ep_mapping((((127 as i32)) as u32));
                                                if (((((*(sys_in)).client) == ((((127 as i32)) as u32)))) || ((((*(sys_in)).client) == ((((95 as i32)) as u32))))) {
                                                    ep_cfg_copy = (*(sys_in)).ipa_ep_cfg;
                                                }
                                                {
                                                    (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
                                                    (log_info).line = (1512 as i32);
                                                    (log_info).r#type = (0 as u32);
                                                    (log_info).id_string = (if (((((*(sys_in)).client) < ((0 as u32)))) || ((((*(sys_in)).client) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset(((*(sys_in)).client) as isize)) });
                                                    ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                                                }
                                                memset(((ep) as *mut core::ffi::c_void), (0 as i32), (472 as u64));
                                                if (!(!((*(ep)).sys).is_null())) {
                                                    memset((((((&raw mut (pm_reg))) as *mut ipa_pm_register_params)) as *mut core::ffi::c_void), (0 as i32), (32u64));
                                                    (*(ep)).sys = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((2080u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((2080u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa3_sys_context);
                                                    if (!(!((*(ep)).sys).is_null())) {
                                                        {
                                                            { {
}
_printk(((b"\x013ipa %s:%d failed to sys ctx for client %d\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1522 as i32), (*(sys_in)).client) };
                                                            if !(ipa3_ctx).is_null() {
                                                                {
                                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to sys ctx for client %d\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1522 as i32), (*(sys_in)).client);
                                                                    }
                                                                }
                                                                {
                                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to sys ctx for client %d\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1522 as i32), (*(sys_in)).client);
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        result = ((12 as i32)).wrapping_neg();
                                                        break '__lbl_fail_and_disable_clocks;
                                                    }
                                                    (*((*(ep)).sys)).ep = ep;
                                                    snprintf((((&raw mut (buff))) as *mut u8), (((32 as i32)) as u64), ((b"ipawq%d\0".as_ptr()) as *const u8), (*(sys_in)).client);
                                                    (*((*(ep)).sys)).wq = { { let mut _res__1: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = alloc_workqueue_noprof((((((&raw mut (buff))) as *mut u8)) as *const u8), (((74 as i32)) as u32), (1 as i32));
    {
    }
} else {
    _res__1 = alloc_workqueue_noprof((((((&raw mut (buff))) as *mut u8)) as *const u8), (((74 as i32)) as u32), (1 as i32));
}
_res__1 } };
                                                    if (!(!((*((*(ep)).sys)).wq).is_null())) {
                                                        {
                                                            { {
}
_printk(((b"\x013ipa %s:%d failed to create wq for client %d\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1535 as i32), (*(sys_in)).client) };
                                                            if !(ipa3_ctx).is_null() {
                                                                {
                                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to create wq for client %d\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1535 as i32), (*(sys_in)).client);
                                                                    }
                                                                }
                                                                {
                                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to create wq for client %d\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1535 as i32), (*(sys_in)).client);
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        result = ((14 as i32)).wrapping_neg();
                                                        break '__lbl_fail_wq;
                                                    }
                                                    snprintf((((&raw mut (buff))) as *mut u8), (((32 as i32)) as u64), ((b"iparepwq%d\0".as_ptr()) as *const u8), (*(sys_in)).client);
                                                    (*((*(ep)).sys)).repl_wq = { { let mut _res__3: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = alloc_workqueue_noprof((((((&raw mut (buff))) as *mut u8)) as *const u8), (((90 as i32)) as u32), (1 as i32));
    {
    }
} else {
    _res__3 = alloc_workqueue_noprof((((((&raw mut (buff))) as *mut u8)) as *const u8), (((90 as i32)) as u32), (1 as i32));
}
_res__3 } };
                                                    if (!(!((*((*(ep)).sys)).repl_wq).is_null())) {
                                                        {
                                                            { {
}
_printk(((b"\x013ipa %s:%d failed to create rep wq for client %d\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1547 as i32), (*(sys_in)).client) };
                                                            if !(ipa3_ctx).is_null() {
                                                                {
                                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to create rep wq for client %d\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1547 as i32), (*(sys_in)).client);
                                                                    }
                                                                }
                                                                {
                                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to create rep wq for client %d\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1547 as i32), (*(sys_in)).client);
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        result = ((14 as i32)).wrapping_neg();
                                                        break '__lbl_fail_wq2;
                                                    }
                                                    snprintf((((&raw mut (buff))) as *mut u8), (((32 as i32)) as u64), ((b"ipafreepagewq%d\0".as_ptr()) as *const u8), (*(sys_in)).client);
                                                    INIT_LIST_HEAD((((&raw mut (*((*(ep)).sys)).head_desc_list)) as *mut list_head));
                                                    INIT_LIST_HEAD((((&raw mut (*((*(ep)).sys)).rcycl_list)) as *mut list_head));
                                                    INIT_LIST_HEAD((((&raw mut (*((*(ep)).sys)).avail_tx_wrapper_list)) as *mut list_head));
                                                    (*((*(ep)).sys)).avail_tx_wrapper = (0 as u32);
                                                    {
                                                        spinlock_check((((&raw mut (*((*(ep)).sys)).spinlock)) as *mut spinlock));
                                                        (*((((&raw mut (*((*(ep)).sys)).spinlock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                                                    }
                                                    hrtimer_setup((((&raw mut (*((*(ep)).sys)).db_timer)) as *mut hrtimer), Some(ipa3_ring_doorbell_timer_fn), (1 as i32), (((1 as i32)) as u32));
                                                    if (((((((*(sys_in)).client) == ((((35 as i32)) as u32)))) && (((wan_coal_ep_id) != (((1 as i32)).wrapping_neg()))))) && (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((wan_coal_ep_id) as isize))).valid) == ((1 as i32))))) {
                                                        (*((*(ep)).sys)).pm_hdl = (*(((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((wan_coal_ep_id) as isize))).sys)).pm_hdl;
                                                    } else {
                                                        if (((((((*(sys_in)).client) == ((((33 as i32)) as u32)))) && (((lan_coal_ep_id) != (((1 as i32)).wrapping_neg()))))) && (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((lan_coal_ep_id) as isize))).valid) == ((1 as i32))))) {
                                                            (*((*(ep)).sys)).pm_hdl = (*(((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((lan_coal_ep_id) as isize))).sys)).pm_hdl;
                                                        } else {
                                                            if (((((*(sys_in)).client) < ((((134 as i32)) as u32)))) && ((((((*(sys_in)).client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))) {
                                                                (*((*(ep)).sys)).freepage_wq = { { let mut _res__5: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = alloc_workqueue_noprof((((((&raw mut (buff))) as *mut u8)) as *const u8), (((90 as i32)) as u32), (1 as i32));
    {
    }
} else {
    _res__5 = alloc_workqueue_noprof((((((&raw mut (buff))) as *mut u8)) as *const u8), (((90 as i32)) as u32), (1 as i32));
}
_res__5 } };
                                                                if (!(!((*((*(ep)).sys)).freepage_wq).is_null())) {
                                                                    {
                                                                        { {
}
_printk(((b"\x013ipa %s:%d failed to create freepage wq for client %d\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1580 as i32), (*(sys_in)).client) };
                                                                        if !(ipa3_ctx).is_null() {
                                                                            {
                                                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to create freepage wq for client %d\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1580 as i32), (*(sys_in)).client);
                                                                                }
                                                                            }
                                                                            {
                                                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to create freepage wq for client %d\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1580 as i32), (*(sys_in)).client);
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                    result = ((14 as i32)).wrapping_neg();
                                                                    break '__lbl_fail_wq3;
                                                                }
                                                                (pm_reg).name = (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset(((*(sys_in)).client) as isize));
                                                                (pm_reg).callback = Some(ipa_pm_sys_pipe_cb);
                                                                (pm_reg).user_data = (((*(ep)).sys) as *mut core::ffi::c_void);
                                                                (pm_reg).group = (((1 as i32)) as u32);
                                                                result = ipa_pm_register((((&raw mut (pm_reg))) as *mut ipa_pm_register_params), (((&raw mut (*((*(ep)).sys)).pm_hdl)) as *mut u32));
                                                                if (result) != 0 {
                                                                    {
                                                                        { {
}
_printk(((b"\x013ipa %s:%d failed to create IPA PM client %d\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1592 as i32), result) };
                                                                        if !(ipa3_ctx).is_null() {
                                                                            {
                                                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to create IPA PM client %d\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1592 as i32), result);
                                                                                }
                                                                            }
                                                                            {
                                                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to create IPA PM client %d\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1592 as i32), result);
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                    break '__lbl_fail_pm;
                                                                }
                                                                if (((((((((((((*(sys_in)).client) == ((((33 as i32)) as u32)))) || ((((*(sys_in)).client) == ((((127 as i32)) as u32)))))) || ((((*(sys_in)).client) == ((((35 as i32)) as u32)))))) || ((((*(sys_in)).client) == ((((95 as i32)) as u32)))))) || ((((*(sys_in)).client) == ((((105 as i32)) as u32)))))) || ((((*(sys_in)).client) == ((((121 as i32)) as u32))))) {
                                                                    result = ipa_pm_associate_ipa_cons_to_client((*((*(ep)).sys)).pm_hdl, (*(sys_in)).client);
                                                                    if (result) != 0 {
                                                                        {
                                                                            { {
}
_printk(((b"\x013ipa %s:%d failed to associate\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1600 as i32)) };
                                                                            if !(ipa3_ctx).is_null() {
                                                                                {
                                                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to associate\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1600 as i32));
                                                                                    }
                                                                                }
                                                                                {
                                                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to associate\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1600 as i32));
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                        break '__lbl_fail_gen2;
                                                                    }
                                                                }
                                                                result = ipa_pm_set_throughput((*((*(ep)).sys)).pm_hdl, (700 as i32));
                                                                if (result) != 0 {
                                                                    {
                                                                        { {
}
_printk(((b"\x013ipa %s:%d failed to set profile IPA PM client\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1608 as i32)) };
                                                                        if !(ipa3_ctx).is_null() {
                                                                            {
                                                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to set profile IPA PM client\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1608 as i32));
                                                                                }
                                                                            }
                                                                            {
                                                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to set profile IPA PM client\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1608 as i32));
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                    break '__lbl_fail_gen2;
                                                                }
                                                            }
                                                        }
                                                    }
                                                } else {
                                                    memset((((*(ep)).sys) as *mut core::ffi::c_void), (0 as i32), (1752 as u64));
                                                }
                                                if (*(ipa3_ctx)).tx_poll {
                                                    tx_completion_func = Some(ipa3_aux_napi_poll_tx_complete);
                                                } else {
                                                    tx_completion_func = Some(ipa3_aux_napi_tx_complete);
                                                }
                                                atomic_set((((&raw mut (*((*(ep)).sys)).xmit_eot_cnt)) as *mut atomic_t), (0 as i32));
                                                if (((((*(sys_in)).client) < ((((134 as i32)) as u32)))) && ((((((*(sys_in)).client) & ((((1 as i32)) as u32)))) == ((0 as u32))))) {
                                                    tasklet_init((((&raw mut (*((*(ep)).sys)).tasklet)) as *mut tasklet_struct), Some(ipa3_tasklet_write_done), (((*(ep)).sys) as u64));
                                                }
                                                if (((*(sys_in)).client) == ((((105 as i32)) as u32))) {
                                                    tasklet_init((((&raw mut (*((*(ep)).sys)).tasklet)) as *mut tasklet_struct), Some(ipa3_tasklet_rx_notify), (((*(ep)).sys) as u64));
                                                }
                                                if (((((((*(sys_in)).client) < ((((134 as i32)) as u32)))) && ((((((*(sys_in)).client) & ((((1 as i32)) as u32)))) == ((0 as u32)))))) && (((((*(ipa3_ctx)).tx_napi_enable) as i32)) != 0)) {
                                                    if (((*(sys_in)).client) == ((((32 as i32)) as u32))) {
                                                        netif_napi_add_tx_weight((*(ipa3_ctx)).generic_ndev, (((&raw mut (*((*(ep)).sys)).napi_tx)) as *mut napi_struct), tx_completion_func, (64 as i32));
                                                        (*((*(ep)).sys)).napi_tx_enable = (*(ipa3_ctx)).tx_napi_enable;
                                                        (*((*(ep)).sys)).tx_poll = (*(ipa3_ctx)).tx_poll;
                                                    } else {
                                                        if (((((*(sys_in)).client) == ((((34 as i32)) as u32)))) || ((((*(sys_in)).client) == ((((120 as i32)) as u32))))) {
                                                            netif_napi_add_tx_weight((((*(sys_in)).r#priv) as *mut net_device), (((&raw mut (*((*(ep)).sys)).napi_tx)) as *mut napi_struct), tx_completion_func, (64 as i32));
                                                            (*((*(ep)).sys)).napi_tx_enable = (*(ipa3_ctx)).tx_napi_enable;
                                                            (*((*(ep)).sys)).tx_poll = (*(ipa3_ctx)).tx_poll;
                                                        } else {
                                                            (*((*(ep)).sys)).tx_poll = ((0 as i32)) != 0;
                                                            (*((*(ep)).sys)).napi_tx_enable = ((0 as i32)) != 0;
                                                        }
                                                    }
                                                    if (*((*(ep)).sys)).napi_tx_enable {
                                                        napi_enable((((&raw mut (*((*(ep)).sys)).napi_tx)) as *mut napi_struct));
                                                        {
                                                            (0 as i32);
                                                            if !(ipa3_ctx).is_null() {
                                                                {
                                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d napi_enable on producer client %d completed\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1665 as i32), (*(sys_in)).client);
                                                                    }
                                                                }
                                                                {
                                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d napi_enable on producer client %d completed\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1665 as i32), (*(sys_in)).client);
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                                if (((*(sys_in)).client) == ((((121 as i32)) as u32))) {
                                                    netif_napi_add((((*(sys_in)).r#priv) as *mut net_device), (((&raw mut (*((*(ep)).sys)).napi_rx)) as *mut napi_struct), Some(ipa3_rmnet_ll_rx_poll));
                                                    napi_enable((((&raw mut (*((*(ep)).sys)).napi_rx)) as *mut napi_struct));
                                                }
                                                (*(ep)).client = (*(sys_in)).client;
                                                (*((*(ep)).sys)).ext_ioctl_v2 = (*(sys_in)).ext_ioctl_v2;
                                                (*((*(ep)).sys)).int_modt = (*(sys_in)).int_modt;
                                                (*((*(ep)).sys)).int_modc = (*(sys_in)).int_modc;
                                                (*((*(ep)).sys)).buff_size = (*(sys_in)).buff_size;
                                                (*((*(ep)).sys)).page_order = (((if ((((*(sys_in)).ext_ioctl_v2) as i32)) != 0 { get_order((((*(sys_in)).buff_size) as u64)) } else { (3 as i32) })) as u32);
                                                (*(ep)).skip_ep_cfg = (*(sys_in)).skip_ep_cfg;
                                                if (ipa3_assign_policy(sys_in, (*(ep)).sys)) != 0 {
                                                    {
                                                        { {
}
_printk(((b"\x013ipa %s:%d failed to sys ctx for client %d\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1689 as i32), (*(sys_in)).client) };
                                                        if !(ipa3_ctx).is_null() {
                                                            {
                                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to sys ctx for client %d\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1689 as i32), (*(sys_in)).client);
                                                                }
                                                            }
                                                            {
                                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to sys ctx for client %d\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1689 as i32), (*(sys_in)).client);
                                                                }
                                                            }
                                                        }
                                                    }
                                                    result = ((12 as i32)).wrapping_neg();
                                                    break '__lbl_fail_napi;
                                                }
                                                (*(ep)).valid = (1 as i32);
                                                (*(ep)).client_notify = (*(sys_in)).notify;
                                                (*((*(ep)).sys)).napi_obj = (*(sys_in)).napi_obj;
                                                (*(ep)).r#priv = (*(sys_in)).r#priv;
                                                (*(ep)).keep_ipa_awake = (*(sys_in)).keep_ipa_awake;
                                                atomic_set((((&raw mut (*(ep)).avail_fifo_desc)) as *mut atomic_t), (((({ let __a: u32 = (*(sys_in)).desc_fifo_sz; let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_sub((((1 as i32)) as u32)))) as i32));
                                                if (((((((((*(ep)).status).status_en) as i32)) != 0) && ((((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32)))))))) && ((((*((*(ep)).sys)).status_stat) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_status_stats))))) {
                                                    (*((*(ep)).sys)).status_stat = (({ { let mut _res__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__8: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__7 = _kzalloc_noprof((2888u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__7 = _kzalloc_noprof((2888u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__7 } }) as *mut ipa3_status_stats);
                                                    if (!(!((*((*(ep)).sys)).status_stat).is_null())) {
                                                        break '__lbl_fail_napi;
                                                    }
                                                }
                                                if (!((*(ep)).skip_ep_cfg)) {
                                                    if (ipa3_cfg_ep(((ipa_ep_idx) as u32), (((((&raw mut (*(sys_in)).ipa_ep_cfg)) as *mut ipa_ep_cfg)) as *const ipa_ep_cfg))) != 0 {
                                                        {
                                                            { {
}
_printk(((b"\x013ipa %s:%d fail to configure EP.\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1712 as i32)) };
                                                            if !(ipa3_ctx).is_null() {
                                                                {
                                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to configure EP.\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1712 as i32));
                                                                    }
                                                                }
                                                                {
                                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to configure EP.\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1712 as i32));
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        break '__lbl_fail_napi;
                                                    }
                                                    if (ipa3_cfg_ep_status(((ipa_ep_idx) as u32), (((((&raw mut (*(ep)).status)) as *mut ipahal_reg_ep_cfg_status)) as *const ipahal_reg_ep_cfg_status))) != 0 {
                                                        {
                                                            { {
}
_printk(((b"\x013ipa %s:%d fail to configure status of EP.\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1716 as i32)) };
                                                            if !(ipa3_ctx).is_null() {
                                                                {
                                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to configure status of EP.\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1716 as i32));
                                                                    }
                                                                }
                                                                {
                                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to configure status of EP.\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1716 as i32));
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        break '__lbl_fail_napi;
                                                    }
                                                    {
                                                        (0 as i32);
                                                        if !(ipa3_ctx).is_null() {
                                                            {
                                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ep %d configuration successful\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1719 as i32), ipa_ep_idx);
                                                                }
                                                            }
                                                            {
                                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ep %d configuration successful\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1719 as i32), ipa_ep_idx);
                                                                }
                                                            }
                                                        }
                                                    }
                                                } else {
                                                    {
                                                        (0 as i32);
                                                        if !(ipa3_ctx).is_null() {
                                                            {
                                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d skipping ep %d configuration\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1721 as i32), ipa_ep_idx);
                                                                }
                                                            }
                                                            {
                                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d skipping ep %d configuration\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1721 as i32), ipa_ep_idx);
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                                result = ipa_gsi_setup_channel(sys_in, ep);
                                                if (result) != 0 {
                                                    {
                                                        { {
}
_printk(((b"\x013ipa %s:%d Failed to setup GSI channel\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1726 as i32)) };
                                                        if !(ipa3_ctx).is_null() {
                                                            {
                                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to setup GSI channel\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1726 as i32));
                                                                }
                                                            }
                                                            {
                                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to setup GSI channel\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1726 as i32));
                                                                }
                                                            }
                                                        }
                                                    }
                                                    break '__lbl_fail_napi;
                                                }
                                                (*(clnt_hdl)) = ((ipa_ep_idx) as u32);
                                                (*((*(ep)).sys)).common_sys = ((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))).sys;
                                                if ((((match ((*((*(ep)).sys)).repl_hdlr) { Some(__f) => __f as usize, None => 0usize }) as u64)) == (((ipa3_fast_replenish_rx_cache as *const () as usize) as u64))) {
                                                    (*((*(ep)).sys)).repl = (({ { let mut _res__9: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__10: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__9 = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__9 = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__9 } }) as *mut ipa3_repl_ctx);
                                                    if (!(!((*((*(ep)).sys)).repl).is_null())) {
                                                        {
                                                            { {
}
_printk(((b"\x013ipa %s:%d failed to alloc repl for client %d\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1737 as i32), (*(sys_in)).client) };
                                                            if !(ipa3_ctx).is_null() {
                                                                {
                                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to alloc repl for client %d\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1737 as i32), (*(sys_in)).client);
                                                                    }
                                                                }
                                                                {
                                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to alloc repl for client %d\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1737 as i32), (*(sys_in)).client);
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        result = ((12 as i32)).wrapping_neg();
                                                        break '__lbl_fail_napi;
                                                    }
                                                    atomic_set((((&raw mut (*((*((*(ep)).sys)).repl)).pending)) as *mut atomic_t), (0 as i32));
                                                    (*((*((*(ep)).sys)).repl)).capacity = (((*((*(ep)).sys)).rx_pool_sz).wrapping_add((((1 as i32)) as u32)));
                                                    (*((*((*(ep)).sys)).repl)).cache = (({ { let mut _res__11: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__12: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__11 = _kmalloc_array_noprof((((*((*((*(ep)).sys)).repl)).capacity) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__11 = _kmalloc_array_noprof((((*((*((*(ep)).sys)).repl)).capacity) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__11 } }) as *mut *mut ipa3_rx_pkt_wrapper);
                                                    if (!(!((*((*((*(ep)).sys)).repl)).cache).is_null())) {
                                                        {
                                                            { {
}
_printk(((b"\x013ipa %s:%d ep=%d fail to alloc repl cache\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1747 as i32), ipa_ep_idx) };
                                                            if !(ipa3_ctx).is_null() {
                                                                {
                                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ep=%d fail to alloc repl cache\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1747 as i32), ipa_ep_idx);
                                                                    }
                                                                }
                                                                {
                                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ep=%d fail to alloc repl cache\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1747 as i32), ipa_ep_idx);
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        (*((*(ep)).sys)).repl_hdlr = Some(ipa3_replenish_rx_cache);
                                                        (*((*((*(ep)).sys)).repl)).capacity = (0 as u32);
                                                    } else {
                                                        atomic_set((((&raw mut (*((*((*(ep)).sys)).repl)).head_idx)) as *mut atomic_t), (0 as i32));
                                                        atomic_set((((&raw mut (*((*((*(ep)).sys)).repl)).tail_idx)) as *mut atomic_t), (0 as i32));
                                                        ipa3_wq_repl_rx((((&raw mut (*((*(ep)).sys)).repl_work)) as *mut work_struct));
                                                    }
                                                }
                                                if ((((match ((*((*(ep)).sys)).repl_hdlr) { Some(__f) => __f as usize, None => 0usize }) as u64)) == (((ipa3_replenish_rx_page_recycle as *const () as usize) as u64))) {
                                                    if (!(((((((((((*(ipa3_ctx)).wan_common_page_pool) as i32)) != 0) && ((((*(sys_in)).client) == ((((35 as i32)) as u32)))))) && (((wan_coal_ep_id) != (((1 as i32)).wrapping_neg()))))) && (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((wan_coal_ep_id) as isize))).valid) == ((1 as i32))))))) {
                                                        if (!(!((*((*(ep)).sys)).page_recycle_repl).is_null())) {
                                                            (*((*(ep)).sys)).page_recycle_repl = (({ { let mut _res__13: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__14: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__13 = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__13 = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__13 } }) as *mut ipa3_page_repl_ctx);
                                                            if (!(!((*((*(ep)).sys)).page_recycle_repl).is_null())) {
                                                                {
                                                                    { {
}
_printk(((b"\x013ipa %s:%d failed to alloc repl for client %d\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1769 as i32), (*(sys_in)).client) };
                                                                    if !(ipa3_ctx).is_null() {
                                                                        {
                                                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to alloc repl for client %d\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1769 as i32), (*(sys_in)).client);
                                                                            }
                                                                        }
                                                                        {
                                                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to alloc repl for client %d\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1769 as i32), (*(sys_in)).client);
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                                result = ((12 as i32)).wrapping_neg();
                                                                break '__lbl_fail_napi;
                                                            }
                                                            atomic_set((((&raw mut (*((*((*(ep)).sys)).page_recycle_repl)).pending)) as *mut atomic_t), (0 as i32));
                                                            if ((((((*(ipa3_ctx)).wan_common_page_pool) as i32)) != 0) && ((((*(sys_in)).client) == ((((95 as i32)) as u32))))) {
                                                                (*((*((*(ep)).sys)).page_recycle_repl)).capacity = (((((*((*(ep)).sys)).rx_pool_sz).wrapping_add((((1 as i32)) as u32)))).wrapping_mul((*(ipa3_ctx)).ipa_gen_rx_cmn_page_pool_sz_factor));
                                                            } else {
                                                                if (((*(sys_in)).client) == ((((121 as i32)) as u32))) {
                                                                    (*((*((*(ep)).sys)).page_recycle_repl)).capacity = (((((*((*(ep)).sys)).rx_pool_sz).wrapping_add((((1 as i32)) as u32)))).wrapping_mul((*(ipa3_ctx)).ipa_gen_rx_ll_pool_sz_factor));
                                                                } else {
                                                                    (*((*((*(ep)).sys)).page_recycle_repl)).capacity = (((((*((*(ep)).sys)).rx_pool_sz).wrapping_add((((1 as i32)) as u32)))).wrapping_mul((((2 as i32)) as u32)));
                                                                }
                                                            }
                                                            {
                                                                (0 as i32);
                                                                if !(ipa3_ctx).is_null() {
                                                                    {
                                                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Page repl capacity for client:%d, value:%d\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1789 as i32), (*(sys_in)).client, (*((*((*(ep)).sys)).page_recycle_repl)).capacity);
                                                                        }
                                                                    }
                                                                    {
                                                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Page repl capacity for client:%d, value:%d\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1789 as i32), (*(sys_in)).client, (*((*((*(ep)).sys)).page_recycle_repl)).capacity);
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                            INIT_LIST_HEAD((((&raw mut (*((*((*(ep)).sys)).page_recycle_repl)).page_repl_head)) as *mut list_head));
                                                            {
                                                                {
                                                                    {
                                                                        __init_work((((&raw mut (*((((&raw mut (*((*(ep)).sys)).freepage_work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                                                                        (*((((&raw mut (*((((&raw mut (*((*(ep)).sys)).freepage_work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                                                        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*((*(ep)).sys)).freepage_work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                                                                        (*((((&raw mut (*((((&raw mut (*((*(ep)).sys)).freepage_work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(ipa3_schd_freepage_work);
                                                                    }
                                                                }
                                                                timer_init_key((((&raw mut (*((((&raw mut (*((*(ep)).sys)).freepage_work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
                                                            }
                                                            tasklet_init((((&raw mut (*((*(ep)).sys)).tasklet_find_freepage)) as *mut tasklet_struct), Some(ipa3_tasklet_find_freepage), (((*(ep)).sys) as u64));
                                                            ipa3_replenish_rx_page_cache((*(ep)).sys);
                                                        } else {
                                                            (*((*(ep)).sys)).napi_sort_page_thrshld_cnt = (0 as u32);
                                                            ipa3_tasklet_find_freepage((((*(ep)).sys) as u64));
                                                        }
                                                        (*((*(ep)).sys)).repl = (({ { let mut _res__15: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__16: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__15 = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__15 = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__15 } }) as *mut ipa3_repl_ctx);
                                                        if (!(!((*((*(ep)).sys)).repl).is_null())) {
                                                            {
                                                                { {
}
_printk(((b"\x013ipa %s:%d failed to alloc repl for client %d\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1804 as i32), (*(sys_in)).client) };
                                                                if !(ipa3_ctx).is_null() {
                                                                    {
                                                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to alloc repl for client %d\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1804 as i32), (*(sys_in)).client);
                                                                        }
                                                                    }
                                                                    {
                                                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to alloc repl for client %d\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1804 as i32), (*(sys_in)).client);
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                            result = ((12 as i32)).wrapping_neg();
                                                            break '__lbl_fail_page_recycle_repl;
                                                        }
                                                        if ((((((*(ipa3_ctx)).wan_common_page_pool) as i32)) != 0) && ((((*(sys_in)).client) == ((((95 as i32)) as u32))))) {
                                                            (*((*((*(ep)).sys)).repl)).capacity = (((((*((*(ep)).sys)).rx_pool_sz).wrapping_add((((1 as i32)) as u32)))).wrapping_mul((*(ipa3_ctx)).ipa_gen_rx_cmn_temp_pool_sz_factor));
                                                        } else {
                                                            (*((*((*(ep)).sys)).repl)).capacity = (((*((*(ep)).sys)).rx_pool_sz).wrapping_add((((1 as i32)) as u32)));
                                                        }
                                                        {
                                                            (0 as i32);
                                                            if !(ipa3_ctx).is_null() {
                                                                {
                                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Repl capacity for client:%d, value:%d\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1816 as i32), (*(sys_in)).client, (*((*((*(ep)).sys)).repl)).capacity);
                                                                    }
                                                                }
                                                                {
                                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Repl capacity for client:%d, value:%d\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1816 as i32), (*(sys_in)).client, (*((*((*(ep)).sys)).repl)).capacity);
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        if (((((*(sys_in)).client) == ((((95 as i32)) as u32)))) || ((((*(sys_in)).client) == ((((35 as i32)) as u32))))) {
                                                            pool_capacity = rmnet_mem_get_pool_size((*((*(ep)).sys)).page_order);
                                                            temp_pool_capacity = (((if ((pool_capacity) > ((0 as i32))) { ((pool_capacity) as u32) } else { { let __a: u32 = (*((*((*(ep)).sys)).repl)).capacity; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } })) as i32);
                                                            atomic_set((((&raw mut (*(ipa3_ctx)).ipa_temp_pool_capacity)) as *mut atomic_t), temp_pool_capacity);
                                                            {
                                                                (0 as i32);
                                                                if !(ipa3_ctx).is_null() {
                                                                    {
                                                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Temp pool capacity for client:%d, value:%u\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1826 as i32), (*(sys_in)).client, atomic_read((((((&raw mut (*(ipa3_ctx)).ipa_temp_pool_capacity)) as *mut atomic_t)) as *const atomic_t)));
                                                                        }
                                                                    }
                                                                    {
                                                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Temp pool capacity for client:%d, value:%u\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1826 as i32), (*(sys_in)).client, atomic_read((((((&raw mut (*(ipa3_ctx)).ipa_temp_pool_capacity)) as *mut atomic_t)) as *const atomic_t)));
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                            rmnet_mem_register_notifier((((&raw mut (ipa3_rmnet_mem_blk))) as *mut notifier_block));
                                                        }
                                                        atomic_set((((&raw mut (*((*((*(ep)).sys)).repl)).pending)) as *mut atomic_t), (0 as i32));
                                                        (*((*((*(ep)).sys)).repl)).cache = (({ { let mut _res__17: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__18: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__17 = _kmalloc_array_noprof((((*((*((*(ep)).sys)).repl)).capacity) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__17 = _kmalloc_array_noprof((((*((*((*(ep)).sys)).repl)).capacity) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__17 } }) as *mut *mut ipa3_rx_pkt_wrapper);
                                                        atomic_set((((&raw mut (*((*((*(ep)).sys)).repl)).head_idx)) as *mut atomic_t), (0 as i32));
                                                        atomic_set((((&raw mut (*((*((*(ep)).sys)).repl)).tail_idx)) as *mut atomic_t), (0 as i32));
                                                        ipa3_wq_page_repl((((&raw mut (*((*(ep)).sys)).repl_work)) as *mut work_struct));
                                                    } else {
                                                        (*((*(ep)).sys)).common_buff_pool = ((1 as i32)) != 0;
                                                        (*((*(ep)).sys)).common_sys = ((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((wan_coal_ep_id) as isize))).sys;
                                                        (*((*(ep)).sys)).repl = (*(((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((wan_coal_ep_id) as isize))).sys)).repl;
                                                        (*((*(ep)).sys)).page_recycle_repl = (*(((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((wan_coal_ep_id) as isize))).sys)).page_recycle_repl;
                                                    }
                                                }
                                                if (((((*(sys_in)).client) < ((((134 as i32)) as u32)))) && ((((((*(sys_in)).client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))) {
                                                    if (((((((((*(sys_in)).client) == ((((35 as i32)) as u32)))) || ((((*(sys_in)).client) == ((((95 as i32)) as u32)))))) || ((((*(sys_in)).client) == ((((121 as i32)) as u32)))))) && (((((*(ipa3_ctx)).ipa_wan_skb_page) as i32)) != 0)) {
                                                        ipa3_replenish_rx_page_recycle((*(ep)).sys);
                                                    } else {
                                                        ipa3_first_replenish_rx_cache((*(ep)).sys);
                                                    }
                                                    {
                                                        i = (0 as i32);
                                                        let mut __kf_first_1: bool = true;
                                                        '__kf_loop_1: loop {
                                                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                                            if !(((i) < ((17 as i32)))) { break '__kf_loop_1; }
                                                            INIT_LIST_HEAD((((((((&raw mut (*((*(ep)).sys)).pending_pkts)) as *mut list_head)).wrapping_offset((i) as isize))) as *mut list_head));
                                                        }
                                                    }
                                                }
                                                if (((((((((((*(sys_in)).client) == ((((11 as i32)) as u32)))) || ((((*(sys_in)).client) == ((((13 as i32)) as u32)))))) || ((((*(sys_in)).client) == ((((15 as i32)) as u32)))))) || ((((*(sys_in)).client) == ((((119 as i32)) as u32)))))) || ((((*(sys_in)).client) == ((((17 as i32)) as u32))))) {
                                                    ipa3_alloc_wlan_rx_common_cache((((100 as i32)) as u32));
                                                    atomic_inc((((&raw mut ((*(ipa3_ctx)).wc_memb).active_clnt_cnt)) as *mut atomic_t));
                                                }
                                                (*((((&raw mut (*(ipa3_ctx)).skip_ep_cfg_shadow)) as *mut bool)).wrapping_offset((ipa_ep_idx) as isize)) = (*(ep)).skip_ep_cfg;
                                                if (((!((*(ep)).skip_ep_cfg))) && ((((((*(sys_in)).client) < ((((134 as i32)) as u32)))) && ((((((*(sys_in)).client) & ((((1 as i32)) as u32)))) == ((0 as u32))))))) {
                                                    if ((((((*(ipa3_ctx)).modem_cfg_emb_pipe_flt) as i32)) != 0) && ((((((*(sys_in)).client) == ((((34 as i32)) as u32)))) || ((((*(sys_in)).client) == ((((120 as i32)) as u32))))))) {
                                                        (0 as i32);
                                                        if !(ipa3_ctx).is_null() {
                                                            {
                                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d modem cfg emb pipe flt\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1869 as i32));
                                                                }
                                                            }
                                                            {
                                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d modem cfg emb pipe flt\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1869 as i32));
                                                                }
                                                            }
                                                        }
                                                    } else {
                                                        ipa3_install_dflt_flt_rules(((ipa_ep_idx) as u32));
                                                    }
                                                }
                                                result = ipa3_enable_data_path(((ipa_ep_idx) as u32));
                                                if (result) != 0 {
                                                    {
                                                        { {
}
_printk(((b"\x013ipa %s:%d enable data path failed res=%d ep=%d.\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1877 as i32), result, ipa_ep_idx) };
                                                        if !(ipa3_ctx).is_null() {
                                                            {
                                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d enable data path failed res=%d ep=%d.\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1877 as i32), result, ipa_ep_idx);
                                                                }
                                                            }
                                                            {
                                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d enable data path failed res=%d ep=%d.\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1877 as i32), result, ipa_ep_idx);
                                                                }
                                                            }
                                                        }
                                                    }
                                                    break '__lbl_fail_repl;
                                                }
                                                result = gsi_start_channel((*(ep)).gsi_chan_hdl);
                                                if ((result) != ((0 as i32))) {
                                                    {
                                                        { {
}
_printk(((b"\x013ipa %s:%d gsi_start_channel failed res=%d ep=%d.\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1884 as i32), result, ipa_ep_idx) };
                                                        if !(ipa3_ctx).is_null() {
                                                            {
                                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d gsi_start_channel failed res=%d ep=%d.\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1884 as i32), result, ipa_ep_idx);
                                                                }
                                                            }
                                                            {
                                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d gsi_start_channel failed res=%d ep=%d.\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1884 as i32), result, ipa_ep_idx);
                                                                }
                                                            }
                                                        }
                                                    }
                                                    break '__lbl_fail_gen3;
                                                }
                                                {
                                                    (0 as i32);
                                                    if !(ipa3_ctx).is_null() {
                                                        {
                                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client %d (ep: %d) connected sys=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1889 as i32), (*(sys_in)).client, ipa_ep_idx, (*(ep)).sys);
                                                            }
                                                        }
                                                        {
                                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client %d (ep: %d) connected sys=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1889 as i32), (*(sys_in)).client, ipa_ep_idx, (*(ep)).sys);
                                                            }
                                                        }
                                                    }
                                                }
                                                if (((((*(sys_in)).client) == ((((127 as i32)) as u32)))) || ((((*(sys_in)).client) == ((((95 as i32)) as u32))))) {
                                                    str = ((b"\0".as_ptr()) as *const u8);
                                                    if (((*(sys_in)).client) == ((((95 as i32)) as u32))) {
                                                        str = ((b"wan\0".as_ptr()) as *const u8);
                                                        (qmap_cfg).mux_id_byte_sel = (0 as u32);
                                                        ipahal_write_reg_fields((((129 as i32)) as u32), (((((&raw mut (qmap_cfg))) as *mut ipahal_reg_coal_qmap_cfg)) as *const core::ffi::c_void));
                                                        if (!((*(sys_in)).ext_ioctl_v2)) {
                                                            (*(sys_in)).client = (((35 as i32)) as u32);
                                                            (*(sys_in)).ipa_ep_cfg = ep_cfg_copy;
                                                            result = ipa_setup_sys_pipe(sys_in, (((((&raw mut (wan_handle))) as *mut i32)) as *mut u32));
                                                        }
                                                    } else {
                                                        str = ((b"lan\0".as_ptr()) as *const u8);
                                                        if (!((*(sys_in)).ext_ioctl_v2)) {
                                                            (*(sys_in)).client = (((33 as i32)) as u32);
                                                            (*(sys_in)).ipa_ep_cfg = ep_cfg_copy;
                                                            (*(sys_in)).notify = Some(ipa3_lan_rx_cb);
                                                            result = ipa_setup_sys_pipe(sys_in, (((((&raw mut (lan_handle))) as *mut i32)) as *mut u32));
                                                        }
                                                    }
                                                    if (result) != 0 {
                                                        {
                                                            { {
}
_printk(((b"\x013ipa %s:%d Failed to setup default %s coalescing pipe\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1927 as i32), str) };
                                                            if !(ipa3_ctx).is_null() {
                                                                {
                                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to setup default %s coalescing pipe\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1927 as i32), str);
                                                                    }
                                                                }
                                                                {
                                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to setup default %s coalescing pipe\n\0".as_ptr()) as *const u8), ((b"ipa_setup_sys_pipe\0".as_ptr()) as *const u8), (1927 as i32), str);
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        break '__lbl_fail_repl;
                                                    }
                                                    ipa3_default_evict_register();
                                                }
                                                if (!((*(ep)).keep_ipa_awake)) {
                                                    (log_info__19).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
                                                    (log_info__19).line = (1935 as i32);
                                                    (log_info__19).r#type = (0 as u32);
                                                    (log_info__19).id_string = (if (((((*(ep)).client) < ((0 as u32)))) || ((((*(ep)).client) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset(((*(ep)).client) as isize)) });
                                                    ipa3_dec_client_disable_clks((((&raw mut (log_info__19))) as *mut ipa_active_client_logging_info));
                                                }
                                                return (0 as i32);
                                            } // label: fail_gen3
                                            ipa3_disable_data_path(((ipa_ep_idx) as u32));
                                        } // label: fail_repl
                                        if (((((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32)))))) && ((!((*((*(ep)).sys)).common_buff_pool)))) {
                                            ipa3_cleanup_rx((*(ep)).sys);
                                        }
                                        (*((*(ep)).sys)).repl_hdlr = Some(ipa3_replenish_rx_cache);
                                        if ((!((*((*(ep)).sys)).repl).is_null()) && ((!((*((*(ep)).sys)).common_buff_pool)))) {
                                            kfree((((*((*(ep)).sys)).repl) as *const core::ffi::c_void));
                                            (*((*(ep)).sys)).repl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_repl_ctx);
                                        }
                                    } // label: fail_page_recycle_repl
                                    if ((!((*((*(ep)).sys)).page_recycle_repl).is_null()) && ((!((*((*(ep)).sys)).common_buff_pool)))) {
                                        kfree((((*((*(ep)).sys)).page_recycle_repl) as *const core::ffi::c_void));
                                        (*((*(ep)).sys)).page_recycle_repl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_page_repl_ctx);
                                    }
                                } // label: fail_napi
                                if (((*(sys_in)).client) == ((((121 as i32)) as u32))) {
                                    napi_disable((((&raw mut (*((*(ep)).sys)).napi_rx)) as *mut napi_struct));
                                    netif_napi_del((((&raw mut (*((*(ep)).sys)).napi_rx)) as *mut napi_struct));
                                }
                                if ((((((*(ipa3_ctx)).tx_napi_enable) as i32)) != 0) && ((((((*(sys_in)).client) < ((((134 as i32)) as u32)))) && ((((((*(sys_in)).client) & ((((1 as i32)) as u32)))) == ((0 as u32))))))) {
                                    netif_napi_del((((&raw mut (*((*(ep)).sys)).napi_tx)) as *mut napi_struct));
                                }
                            } // label: fail_gen2
                            ipa_pm_deregister((*((*(ep)).sys)).pm_hdl);
                        } // label: fail_pm
                        if !((*((*(ep)).sys)).freepage_wq).is_null() {
                            destroy_workqueue((*((*(ep)).sys)).freepage_wq);
                        }
                    } // label: fail_wq3
                    destroy_workqueue((*((*(ep)).sys)).repl_wq);
                } // label: fail_wq2
                destroy_workqueue((*((*(ep)).sys)).wq);
            } // label: fail_wq
            kfree((((*(ep)).sys) as *const core::ffi::c_void));
            memset((((((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_ep_context)) as *mut core::ffi::c_void), (0 as i32), (480u64));
        } // label: fail_and_disable_clocks
        {
            (log_info__20).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
            (log_info__20).line = (1977 as i32);
            (log_info__20).r#type = (0 as u32);
            (log_info__20).id_string = (if (((((*(sys_in)).client) < ((0 as u32)))) || ((((*(sys_in)).client) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset(((*(sys_in)).client) as isize)) });
            ipa3_dec_client_disable_clks((((&raw mut (log_info__20))) as *mut ipa_active_client_logging_info));
        }
        (*(clnt_hdl)) = ((((1 as i32)).wrapping_neg()) as u32);
    } // label: fail_gen
    { let __lp = ((&raw mut ((*(ipa3_ctx)).stats).pipe_setup_fail_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    return result;
    0 as i32
}

// source line 1985
unsafe extern "C" fn delete_avail_tx_wrapper_list(mut ep: *mut ipa3_ep_context) {
    let mut tx_pkt_iterator: *mut ipa3_tx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_tx_pkt_wrapper);
    let mut tx_pkt_temp: *mut ipa3_tx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_tx_pkt_wrapper);
    spin_lock_bh((((&raw mut (*((*(ep)).sys)).spinlock)) as *mut spinlock));
    {
        { { let __v: *mut ipa3_tx_pkt_wrapper = { {
}
((((((((*((((&raw mut (*((*(ep)).sys)).avail_tx_wrapper_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_tx_pkt_wrapper) }; tx_pkt_iterator = __v; __v }; { let __v: *mut ipa3_tx_pkt_wrapper = { {
}
(((((((((*(tx_pkt_iterator)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_tx_pkt_wrapper) }; tx_pkt_temp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut ipa3_tx_pkt_wrapper = tx_pkt_temp; tx_pkt_iterator = __v; __v }; { let __v: *mut ipa3_tx_pkt_wrapper = { {
}
(((((((((*(tx_pkt_temp)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_tx_pkt_wrapper) }; tx_pkt_temp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(tx_pkt_iterator)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*((*(ep)).sys)).avail_tx_wrapper_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del((((&raw mut (*(tx_pkt_iterator)).link)) as *mut list_head));
            kmem_cache_free((*(ipa3_ctx)).tx_pkt_wrapper_cache, ((tx_pkt_iterator) as *mut core::ffi::c_void));
            { let __lp = ((&raw mut (*((*(ep)).sys)).avail_tx_wrapper)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        }
    }
    (*((*(ep)).sys)).avail_tx_wrapper = (0 as u32);
    spin_unlock_bh((((&raw mut (*((*(ep)).sys)).spinlock)) as *mut spinlock));
}

// source line 2007
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_teardown_sys_pipe(mut clnt_hdl: u32) -> i32 {
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut empty: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    if ((((clnt_hdl) >= ((*(ipa3_ctx)).ipa_num_pipes))) || (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))).valid) == ((0 as i32))))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d bad parm.\n\0".as_ptr()) as *const u8), ((b"ipa_teardown_sys_pipe\0".as_ptr()) as *const u8), (2016 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm.\n\0".as_ptr()) as *const u8), ((b"ipa_teardown_sys_pipe\0".as_ptr()) as *const u8), (2016 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm.\n\0".as_ptr()) as *const u8), ((b"ipa_teardown_sys_pipe\0".as_ptr()) as *const u8), (2016 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))) as *mut ipa3_ep_context);
    if (!((*(ep)).keep_ipa_awake)) {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (2023 as i32);
        (log_info).r#type = (0 as u32);
        (log_info).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    ipa3_disable_data_path(clnt_hdl);
    if (((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((0 as u32))))) {
        '__kf_loop_1: loop {
            '__kf_dw_1: {
                spin_lock_bh((((&raw mut (*((*(ep)).sys)).spinlock)) as *mut spinlock));
                atomic_set((((&raw mut (*(ep)).disconnect_in_progress)) as *mut atomic_t), (1 as i32));
                empty = list_empty((((((&raw mut (*((*(ep)).sys)).head_desc_list)) as *mut list_head)) as *const list_head));
                spin_unlock_bh((((&raw mut (*((*(ep)).sys)).spinlock)) as *mut spinlock));
                if (!((empty) != 0)) {
                    usleep_range((((95 as i32)) as u64), (((105 as i32)) as u64));
                } else {
                    break '__kf_loop_1;
                }
            }
            if !(((1 as i32)) != 0) { break '__kf_loop_1; }
        }
        delete_avail_tx_wrapper_list(ep);
        if ((((((*((*(ep)).sys)).napi_tx_enable) as i32)) != 0) && ((((*(ep)).client) != ((((34 as i32)) as u32))))) {
            napi_disable((((&raw mut (*((*(ep)).sys)).napi_tx)) as *mut napi_struct));
            netif_napi_del((((&raw mut (*((*(ep)).sys)).napi_tx)) as *mut napi_struct));
        }
    }
    if (((*(ep)).client) == ((((95 as i32)) as u32))) {
        stop_coalescing();
        ipa3_force_close_coal(((0 as i32)) != 0, ((1 as i32)) != 0);
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((10 as i32)))) { break '__kf_loop_2; }
            result = ipa_stop_gsi_channel(clnt_hdl);
            if ((result) == ((0 as i32))) {
                break '__kf_loop_2;
            }
            if ((((result) != (((12 as i32)).wrapping_neg()))) && (((result) != (((11 as i32)).wrapping_neg())))) {
                break '__kf_loop_2;
            }
        }
    }
    if (((*(ep)).client) == ((((95 as i32)) as u32))) {
        start_coalescing();
    }
    if ((result) != ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d GSI stop chan err: %d.\n\0".as_ptr()) as *const u8), ((b"ipa_teardown_sys_pipe\0".as_ptr()) as *const u8), (2071 as i32), result) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d GSI stop chan err: %d.\n\0".as_ptr()) as *const u8), ((b"ipa_teardown_sys_pipe\0".as_ptr()) as *const u8), (2071 as i32), result);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d GSI stop chan err: %d.\n\0".as_ptr()) as *const u8), ((b"ipa_teardown_sys_pipe\0".as_ptr()) as *const u8), (2071 as i32), result);
                    }
                }
            }
        }
        ipa_assert();
        return result;
    }
    '__kf_loop_3: loop {
        '__kf_dw_3: {
            usleep_range((((95 as i32)) as u64), (((105 as i32)) as u64));
        }
        if !((atomic_read((((((&raw mut (*((*(ep)).sys)).curr_polling_state)) as *mut atomic_t)) as *const atomic_t))) != 0) { break '__kf_loop_3; }
    }
    if (((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))) {
        cancel_delayed_work_sync((((&raw mut (*((*(ep)).sys)).replenish_rx_work)) as *mut delayed_work));
    }
    { let mut _wq: *mut workqueue_struct = (*((*(ep)).sys)).wq;
__flush_workqueue(_wq);
 };
    if (((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((0 as u32))))) {
        atomic_set((((&raw mut (*((*(ep)).sys)).workqueue_flushed)) as *mut atomic_t), (1 as i32));
    }
    if (((*(ep)).client) == ((((121 as i32)) as u32))) {
        napi_disable((((&raw mut (*((*(ep)).sys)).napi_rx)) as *mut napi_struct));
        netif_napi_del((((&raw mut (*((*(ep)).sys)).napi_rx)) as *mut napi_struct));
    }
    if (((((*(ep)).client) == ((((105 as i32)) as u32)))) && (!((*(ep)).sys).is_null())) {
        tasklet_kill((((&raw mut (*((*(ep)).sys)).tasklet)) as *mut tasklet_struct));
    }
    if (((*(ep)).client) == ((((95 as i32)) as u32))) {
        if (!((({ let __v: i32 = ipa_get_ep_mapping((((35 as i32)) as u32)); i = __v; __v }) != (((1 as i32)).wrapping_neg())))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Failed to get idx for IPA_CLIENT_APPS_WAN_CONS\0".as_ptr()) as *const u8), ((b"ipa_teardown_sys_pipe\0".as_ptr()) as *const u8), (2101 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to get idx for IPA_CLIENT_APPS_WAN_CONS\0".as_ptr()) as *const u8), ((b"ipa_teardown_sys_pipe\0".as_ptr()) as *const u8), (2101 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to get idx for IPA_CLIENT_APPS_WAN_CONS\0".as_ptr()) as *const u8), ((b"ipa_teardown_sys_pipe\0".as_ptr()) as *const u8), (2101 as i32));
                        }
                    }
                }
            }
            if (!((*(ep)).keep_ipa_awake)) {
                let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
                (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
                (log_info).line = (2103 as i32);
                (log_info).r#type = (0 as u32);
                (log_info).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
                ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
            }
            return i;
        }
        if (((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((i) as isize))).valid) != 0 {
            result = ipa3_teardown_pipe(((i) as u32));
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed to teardown default coal pipe\n\0".as_ptr()) as *const u8), ((b"ipa_teardown_sys_pipe\0".as_ptr()) as *const u8), (2113 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to teardown default coal pipe\n\0".as_ptr()) as *const u8), ((b"ipa_teardown_sys_pipe\0".as_ptr()) as *const u8), (2113 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to teardown default coal pipe\n\0".as_ptr()) as *const u8), ((b"ipa_teardown_sys_pipe\0".as_ptr()) as *const u8), (2113 as i32));
                            }
                        }
                    }
                }
                if (!((*(ep)).keep_ipa_awake)) {
                    {
                        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
                        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
                        (log_info).line = (2116 as i32);
                        (log_info).r#type = (0 as u32);
                        (log_info).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
                        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                    }
                }
                return result;
            }
        } else {
            napi_disable((*((*(ep)).sys)).napi_obj);
            netif_napi_del((*((*(ep)).sys)).napi_obj);
        }
    }
    if (((*(ep)).client) == ((((127 as i32)) as u32))) {
        if (!((({ let __v: i32 = ipa_get_ep_mapping((((33 as i32)) as u32)); i = __v; __v }) != (((1 as i32)).wrapping_neg())))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Failed to get idx for IPA_CLIENT_APPS_LAN_CONS,\0".as_ptr()) as *const u8), ((b"ipa_teardown_sys_pipe\0".as_ptr()) as *const u8), (2132 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to get idx for IPA_CLIENT_APPS_LAN_CONS,\0".as_ptr()) as *const u8), ((b"ipa_teardown_sys_pipe\0".as_ptr()) as *const u8), (2132 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to get idx for IPA_CLIENT_APPS_LAN_CONS,\0".as_ptr()) as *const u8), ((b"ipa_teardown_sys_pipe\0".as_ptr()) as *const u8), (2132 as i32));
                        }
                    }
                }
            }
            if (!((*(ep)).keep_ipa_awake)) {
                let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
                (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
                (log_info).line = (2134 as i32);
                (log_info).r#type = (0 as u32);
                (log_info).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
                ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
            }
            return i;
        }
        if (((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((i) as isize))).valid) != 0 {
            result = ipa3_teardown_pipe(((i) as u32));
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed to teardown default coal pipe\n\0".as_ptr()) as *const u8), ((b"ipa_teardown_sys_pipe\0".as_ptr()) as *const u8), (2144 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to teardown default coal pipe\n\0".as_ptr()) as *const u8), ((b"ipa_teardown_sys_pipe\0".as_ptr()) as *const u8), (2144 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to teardown default coal pipe\n\0".as_ptr()) as *const u8), ((b"ipa_teardown_sys_pipe\0".as_ptr()) as *const u8), (2144 as i32));
                            }
                        }
                    }
                }
                if (!((*(ep)).keep_ipa_awake)) {
                    {
                        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
                        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
                        (log_info).line = (2147 as i32);
                        (log_info).r#type = (0 as u32);
                        (log_info).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
                        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                    }
                }
                return result;
            }
        }
    }
    result = ipa3_reset_gsi_channel(clnt_hdl);
    if ((result) != ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Failed to reset chan: %d.\n\0".as_ptr()) as *const u8), ((b"ipa_teardown_sys_pipe\0".as_ptr()) as *const u8), (2156 as i32), result) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to reset chan: %d.\n\0".as_ptr()) as *const u8), ((b"ipa_teardown_sys_pipe\0".as_ptr()) as *const u8), (2156 as i32), result);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to reset chan: %d.\n\0".as_ptr()) as *const u8), ((b"ipa_teardown_sys_pipe\0".as_ptr()) as *const u8), (2156 as i32), result);
                    }
                }
            }
        }
        ipa_assert();
        return result;
    }
    dma_free_coherent((*(ipa3_ctx)).pdev, ((((*(ep)).gsi_mem_info).chan_ring_len) as u64), ((*(ep)).gsi_mem_info).chan_ring_base_vaddr, ((*(ep)).gsi_mem_info).chan_ring_base_addr);
    result = gsi_dealloc_channel((*(ep)).gsi_chan_hdl);
    if ((result) != ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Failed to dealloc chan: %d.\n\0".as_ptr()) as *const u8), ((b"ipa_teardown_sys_pipe\0".as_ptr()) as *const u8), (2166 as i32), result) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to dealloc chan: %d.\n\0".as_ptr()) as *const u8), ((b"ipa_teardown_sys_pipe\0".as_ptr()) as *const u8), (2166 as i32), result);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to dealloc chan: %d.\n\0".as_ptr()) as *const u8), ((b"ipa_teardown_sys_pipe\0".as_ptr()) as *const u8), (2166 as i32), result);
                    }
                }
            }
        }
        ipa_assert();
        return result;
    }
    if (*((*(ep)).sys)).use_comm_evt_ring {
        { let __lp = ((&raw mut (*(ipa3_ctx)).gsi_evt_comm_ring_rem)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(ep)).gsi_mem_info).chan_ring_len); *__lp = __nv; __nv };
    } else {
        if (((*(ep)).gsi_evt_ring_hdl) != ((((!((0 as i32)))) as u64))) {
            result = gsi_reset_evt_ring((*(ep)).gsi_evt_ring_hdl);
            if ({ let mut __ret_warn_on: i32 = (((!((!(((result) != ((0 as i32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"reset evt %d\0".as_ptr()) as *const u8), result);
    __kabi_asm_ipam_ipa_dp_31();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
                ipa_assert();
                return result;
            }
            dma_free_coherent((*(ipa3_ctx)).pdev, ((((*(ep)).gsi_mem_info).evt_ring_len) as u64), ((*(ep)).gsi_mem_info).evt_ring_base_vaddr, ((*(ep)).gsi_mem_info).evt_ring_base_addr);
            if !(((*(ep)).gsi_mem_info).evt_ring_rp_vaddr).is_null() {
                dma_free_coherent((*(ipa3_ctx)).pdev, (((8 as i32)) as u64), ((*(ep)).gsi_mem_info).evt_ring_rp_vaddr, ((*(ep)).gsi_mem_info).evt_ring_rp_addr);
                ((*(ep)).gsi_mem_info).evt_ring_rp_addr = (0 as u64);
                ((*(ep)).gsi_mem_info).evt_ring_rp_vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            }
            result = gsi_dealloc_evt_ring((*(ep)).gsi_evt_ring_hdl);
            if ({ let mut __ret_warn_on: i32 = (((!((!(((result) != ((0 as i32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"deall evt %d\0".as_ptr()) as *const u8), result);
    __kabi_asm_ipam_ipa_dp_32();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
                ipa_assert();
                return result;
            }
        }
    }
    if !((*((*(ep)).sys)).repl_wq).is_null() {
        { let mut _wq: *mut workqueue_struct = (*((*(ep)).sys)).repl_wq;
__flush_workqueue(_wq);
 };
    }
    if ((((match ((*((*(ep)).sys)).repl_hdlr) { Some(__f) => __f as usize, None => 0usize }) as u64)) == (((ipa3_replenish_rx_page_recycle as *const () as usize) as u64))) {
        cancel_delayed_work_sync((((&raw mut (*((*((*(ep)).sys)).common_sys)).freepage_work)) as *mut delayed_work));
        if !((*((*(ep)).sys)).freepage_wq).is_null() {
            { let mut _wq: *mut workqueue_struct = (*((*(ep)).sys)).freepage_wq;
__flush_workqueue(_wq);
 };
        }
        tasklet_kill((((&raw mut (*((*((*(ep)).sys)).common_sys)).tasklet_find_freepage)) as *mut tasklet_struct));
    }
    if (((((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32)))))) && ((!((*((*(ep)).sys)).common_buff_pool)))) {
        ipa3_cleanup_rx((*(ep)).sys);
    }
    if (((!((*(ep)).skip_ep_cfg))) && ((((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((0 as u32))))))) {
        if ((((((*(ipa3_ctx)).modem_cfg_emb_pipe_flt) as i32)) != 0) && ((((((*(ep)).client) == ((((34 as i32)) as u32)))) || ((((*(ep)).client) == ((((120 as i32)) as u32))))))) {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d modem cfg emb pipe flt\n\0".as_ptr()) as *const u8), ((b"ipa_teardown_sys_pipe\0".as_ptr()) as *const u8), (2221 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d modem cfg emb pipe flt\n\0".as_ptr()) as *const u8), ((b"ipa_teardown_sys_pipe\0".as_ptr()) as *const u8), (2221 as i32));
                    }
                }
            }
        } else {
            ipa3_delete_dflt_flt_rules(clnt_hdl);
        }
    }
    if (((((((((((*(ep)).client) == ((((11 as i32)) as u32)))) || ((((*(ep)).client) == ((((13 as i32)) as u32)))))) || ((((*(ep)).client) == ((((15 as i32)) as u32)))))) || ((((*(ep)).client) == ((((119 as i32)) as u32)))))) || ((((*(ep)).client) == ((((17 as i32)) as u32))))) {
        atomic_dec((((&raw mut ((*(ipa3_ctx)).wc_memb).active_clnt_cnt)) as *mut atomic_t));
    }
    memset((((((&raw mut (*(ep)).wstats)) as *mut ipa3_wlan_stats)) as *mut core::ffi::c_void), (0 as i32), (40u64));
    if (!((atomic_read((((((&raw mut ((*(ipa3_ctx)).wc_memb).active_clnt_cnt)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        ipa3_cleanup_wlan_rx_common_cache();
    }
    (*(ep)).valid = (0 as i32);
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (2236 as i32);
        (log_info).r#type = (0 as u32);
        (log_info).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (ep: %d) disconnected\n\0".as_ptr()) as *const u8), ((b"ipa_teardown_sys_pipe\0".as_ptr()) as *const u8), (2238 as i32), clnt_hdl);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (ep: %d) disconnected\n\0".as_ptr()) as *const u8), ((b"ipa_teardown_sys_pipe\0".as_ptr()) as *const u8), (2238 as i32), clnt_hdl);
                }
            }
        }
    }
    return (0 as i32);
}

// source line 2256
unsafe extern "C" fn ipa3_teardown_pipe(mut clnt_hdl: u32) -> i32 {
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut result: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))) as *mut ipa3_ep_context);
    ipa3_disable_data_path(clnt_hdl);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((10 as i32)))) { break '__kf_loop_1; }
            result = ipa_stop_gsi_channel(clnt_hdl);
            if ((result) == ((0 as i32))) {
                break '__kf_loop_1;
            }
            if ((((result) != (((12 as i32)).wrapping_neg()))) && (((result) != (((11 as i32)).wrapping_neg())))) {
                break '__kf_loop_1;
            }
        }
    }
    if ((result) != ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d GSI stop chan err: %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_teardown_pipe\0".as_ptr()) as *const u8), (2278 as i32), result) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d GSI stop chan err: %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_teardown_pipe\0".as_ptr()) as *const u8), (2278 as i32), result);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d GSI stop chan err: %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_teardown_pipe\0".as_ptr()) as *const u8), (2278 as i32), result);
                    }
                }
            }
        }
        ipa_assert();
        return result;
    }
    if (((((*(ep)).client) == ((((35 as i32)) as u32)))) || ((((*(ep)).client) == ((((95 as i32)) as u32))))) {
        usleep_range((((1010 as i32)) as u64), (((1050 as i32)) as u64));
        '__kf_loop_2: loop {
            '__kf_dw_2: {
                usleep_range((((95 as i32)) as u64), (((105 as i32)) as u64));
            }
            if !((atomic_read((((((&raw mut (*((*(ep)).sys)).curr_polling_state)) as *mut atomic_t)) as *const atomic_t))) != 0) { break '__kf_loop_2; }
        }
        if (*(ipa3_ctx)).rmnet_napi_enable {
            napi_disable((*((*(ep)).sys)).napi_obj);
            netif_napi_del((*((*(ep)).sys)).napi_obj);
            (*(ipa3_ctx)).rmnet_napi_enable = ((0 as i32)) != 0;
        }
    }
    result = ipa3_reset_gsi_channel(clnt_hdl);
    if ((result) != ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Failed to reset chan: %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_teardown_pipe\0".as_ptr()) as *const u8), (2299 as i32), result) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to reset chan: %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_teardown_pipe\0".as_ptr()) as *const u8), (2299 as i32), result);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to reset chan: %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_teardown_pipe\0".as_ptr()) as *const u8), (2299 as i32), result);
                    }
                }
            }
        }
        ipa_assert();
        return result;
    }
    dma_free_coherent((*(ipa3_ctx)).pdev, ((((*(ep)).gsi_mem_info).chan_ring_len) as u64), ((*(ep)).gsi_mem_info).chan_ring_base_vaddr, ((*(ep)).gsi_mem_info).chan_ring_base_addr);
    result = gsi_dealloc_channel((*(ep)).gsi_chan_hdl);
    if ((result) != ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Failed to dealloc chan: %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_teardown_pipe\0".as_ptr()) as *const u8), (2309 as i32), result) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to dealloc chan: %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_teardown_pipe\0".as_ptr()) as *const u8), (2309 as i32), result);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to dealloc chan: %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_teardown_pipe\0".as_ptr()) as *const u8), (2309 as i32), result);
                    }
                }
            }
        }
        ipa_assert();
        return result;
    }
    if (((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))) {
        cancel_delayed_work_sync((((&raw mut (*((*(ep)).sys)).replenish_rx_work)) as *mut delayed_work));
    }
    { let mut _wq: *mut workqueue_struct = (*((*(ep)).sys)).wq;
__flush_workqueue(_wq);
 };
    if !((*((*(ep)).sys)).repl_wq).is_null() {
        { let mut _wq: *mut workqueue_struct = (*((*(ep)).sys)).repl_wq;
__flush_workqueue(_wq);
 };
    }
    if (((((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32)))))) && ((!((*((*(ep)).sys)).common_buff_pool)))) {
        ipa3_cleanup_rx((*(ep)).sys);
    }
    (*(ep)).valid = (0 as i32);
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (ep: %d) disconnected\n\0".as_ptr()) as *const u8), ((b"ipa3_teardown_pipe\0".as_ptr()) as *const u8), (2326 as i32), clnt_hdl);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (ep: %d) disconnected\n\0".as_ptr()) as *const u8), ((b"ipa3_teardown_pipe\0".as_ptr()) as *const u8), (2326 as i32), clnt_hdl);
                }
            }
        }
    }
    return (0 as i32);
}

// source line 2340
unsafe extern "C" fn ipa3_tx_comp_usr_notify_release(mut user1: *mut core::ffi::c_void, mut user2: i32) {
    let mut skb: *mut sk_buff = ((user1) as *mut sk_buff);
    let mut ep_idx: i32 = user2;
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d skb=%pK ep=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_tx_comp_usr_notify_release\0".as_ptr()) as *const u8), (2345 as i32), skb, ep_idx);
            }
        }
    }
    { let __lp = ((&raw mut ((*(ipa3_ctx)).stats).tx_pkts_compl)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    if (((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ep_idx) as isize))).client_notify).is_some() {
        ((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ep_idx) as isize))).client_notify).unwrap_unchecked())(((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ep_idx) as isize))).r#priv, (((1 as i32)) as u32), ((skb) as u64));
    } else {
        dev_kfree_skb_any(skb);
    }
}

// source line 2356
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_tx_cmd_comp(mut user1: *mut core::ffi::c_void, mut user2: i32) {
    ipahal_destroy_imm_cmd(((user1) as *mut ipahal_imm_cmd_pyld));
}

// source line 2385
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_tx_dp(mut dst: u32, mut skb: *mut sk_buff, mut meta: *mut ipa_tx_meta) -> i32 {
    let mut desc: *mut ipa3_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_desc);
    let mut _desc: [ipa3_desc; 3] = core::mem::zeroed::<[ipa3_desc; 3]>();
    let mut dst_ep_idx: i32 = 0 as i32;
    let mut sys: *mut ipa3_sys_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_sys_context);
    let mut src_ep_idx: i32 = 0 as i32;
    let mut num_frags: i32 = 0 as i32;
    let mut f: i32 = 0 as i32;
    let mut gsi_ep: *const ipa_gsi_ep_config = (core::ptr::null_mut::<core::ffi::c_void>() as *const ipa_gsi_ep_config);
    let mut data_idx: i32 = 0 as i32;
    let mut max_desc: u32 = 0 as u32;
    let mut r#type: u32 = 0 as u32;
    let mut devname: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut skb_idx: i32 = 0 as i32;
    let mut network_header: *mut iphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iphdr);
    '__lbl_fail_pipe_not_valid: {
        '__lbl_fail_gen: {
            '__lbl_fail_mem: {
                '__lbl_fail_send: {
                    devname = ((b"\0".as_ptr()) as *const u8);
                    if core::hint::unlikely((!(!(ipa3_ctx).is_null()))) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d IPA3 driver was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_tx_dp\0".as_ptr()) as *const u8), (2401 as i32)) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPA3 driver was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_tx_dp\0".as_ptr()) as *const u8), (2401 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPA3 driver was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_tx_dp\0".as_ptr()) as *const u8), (2401 as i32));
                                    }
                                }
                            }
                        }
                        return ((22 as i32)).wrapping_neg();
                    }
                    if (((*(skb)).len) == ((0 as u32))) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d packet size is 0\n\0".as_ptr()) as *const u8), ((b"ipa_tx_dp\0".as_ptr()) as *const u8), (2406 as i32)) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d packet size is 0\n\0".as_ptr()) as *const u8), ((b"ipa_tx_dp\0".as_ptr()) as *const u8), (2406 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d packet size is 0\n\0".as_ptr()) as *const u8), ((b"ipa_tx_dp\0".as_ptr()) as *const u8), (2406 as i32));
                                    }
                                }
                            }
                        }
                        return ((22 as i32)).wrapping_neg();
                    }
                    if ((((dst) < ((((134 as i32)) as u32)))) && (((((dst) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))) {
                        src_ep_idx = ipa_get_ep_mapping((((32 as i32)) as u32));
                        if ((((1 as i32)).wrapping_neg()) == (src_ep_idx)) {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d Client %u is not mapped\n\0".as_ptr()) as *const u8), ((b"ipa_tx_dp\0".as_ptr()) as *const u8), (2423 as i32), (32 as i32)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Client %u is not mapped\n\0".as_ptr()) as *const u8), ((b"ipa_tx_dp\0".as_ptr()) as *const u8), (2423 as i32), (32 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Client %u is not mapped\n\0".as_ptr()) as *const u8), ((b"ipa_tx_dp\0".as_ptr()) as *const u8), (2423 as i32), (32 as i32));
                                        }
                                    }
                                }
                            }
                            break '__lbl_fail_gen;
                        }
                        dst_ep_idx = ipa_get_ep_mapping(dst);
                    } else {
                        src_ep_idx = ipa_get_ep_mapping(dst);
                        if ((((1 as i32)).wrapping_neg()) == (src_ep_idx)) {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d Client %u is not mapped\n\0".as_ptr()) as *const u8), ((b"ipa_tx_dp\0".as_ptr()) as *const u8), (2430 as i32), dst) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Client %u is not mapped\n\0".as_ptr()) as *const u8), ((b"ipa_tx_dp\0".as_ptr()) as *const u8), (2430 as i32), dst);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Client %u is not mapped\n\0".as_ptr()) as *const u8), ((b"ipa_tx_dp\0".as_ptr()) as *const u8), (2430 as i32), dst);
                                        }
                                    }
                                }
                            }
                            break '__lbl_fail_gen;
                        }
                        if ((!(meta).is_null()) && (((((*(meta)).pkt_init_dst_ep_valid) as i32)) != 0)) {
                            dst_ep_idx = (((*(meta)).pkt_init_dst_ep) as i32);
                        } else {
                            dst_ep_idx = ((1 as i32)).wrapping_neg();
                        }
                    }
                    if (atomic_read((((((&raw mut (*(ipa3_ctx)).is_suspend_mode_enabled)) as *mut atomic_t)) as *const atomic_t))) != 0 {
                        atomic_set((((&raw mut (*(ipa3_ctx)).is_suspend_mode_enabled)) as *mut atomic_t), (0 as i32));
                        r#type = ipa3_get_client_by_pipe(src_ep_idx);
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d Client %s woke up the system\n\0".as_ptr()) as *const u8), ((b"ipa_tx_dp\0".as_ptr()) as *const u8), (2442 as i32), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((r#type) as isize))) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Client %s woke up the system\n\0".as_ptr()) as *const u8), ((b"ipa_tx_dp\0".as_ptr()) as *const u8), (2442 as i32), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((r#type) as isize)));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Client %s woke up the system\n\0".as_ptr()) as *const u8), ((b"ipa_tx_dp\0".as_ptr()) as *const u8), (2442 as i32), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((r#type) as isize)));
                                    }
                                }
                            }
                        }
                    }
                    sys = ((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((src_ep_idx) as isize))).sys;
                    if (((!(!(sys).is_null()))) || ((!(((*((*(sys)).ep)).valid) != 0)))) {
                        {
                            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_tx_dp\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d pipe %d not valid\n\0".as_ptr()) as *const u8), ((b"ipa_tx_dp\0".as_ptr()) as *const u8), (2448 as i32), src_ep_idx) };
}
 };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d pipe %d not valid\n\0".as_ptr()) as *const u8), ((b"ipa_tx_dp\0".as_ptr()) as *const u8), (2448 as i32), src_ep_idx);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d pipe %d not valid\n\0".as_ptr()) as *const u8), ((b"ipa_tx_dp\0".as_ptr()) as *const u8), (2448 as i32), src_ep_idx);
                                    }
                                }
                            }
                        }
                        break '__lbl_fail_pipe_not_valid;
                    }
                    if ((!(skb).is_null()) && (!((*(skb)).dev).is_null())) {
                        devname = (((((&raw mut (*((*(skb)).dev)).name)) as *mut u8)) as *const u8);
                    }
                    trace_ipa_tx_dp(((skb) as *const sk_buff), devname, (((*((*(sys)).ep)).client) as u64));
                    num_frags = (((*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).nr_frags) as i32);
                    gsi_ep = ipa_get_gsi_ep_info(((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((src_ep_idx) as isize))).client);
                    if core::hint::unlikely(((gsi_ep) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const ipa_gsi_ep_config)))) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d failed to get EP %d GSI info\n\0".as_ptr()) as *const u8), ((b"ipa_tx_dp\0".as_ptr()) as *const u8), (2464 as i32), src_ep_idx) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to get EP %d GSI info\n\0".as_ptr()) as *const u8), ((b"ipa_tx_dp\0".as_ptr()) as *const u8), (2464 as i32), src_ep_idx);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to get EP %d GSI info\n\0".as_ptr()) as *const u8), ((b"ipa_tx_dp\0".as_ptr()) as *const u8), (2464 as i32), src_ep_idx);
                                    }
                                }
                            }
                        }
                        break '__lbl_fail_gen;
                    }
                    max_desc = (((*(gsi_ep)).ipa_if_tlv) as u32);
                    if (((((*(gsi_ep)).prefetch_mode) == ((((2 as i32)) as u32)))) || ((((*(gsi_ep)).prefetch_mode) == ((((3 as i32)) as u32))))) {
                        { let __old = max_desc; let __nv = __old.wrapping_sub((((*(gsi_ep)).prefetch_threshold) as u32)); max_desc = __nv; __nv };
                    }
                    if ((((((num_frags).wrapping_add((3 as i32)))) as u32)) > (max_desc)) {
                        if (skb_linearize(skb)) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d Failed to linear skb with %d frags\n\0".as_ptr()) as *const u8), ((b"ipa_tx_dp\0".as_ptr()) as *const u8), (2474 as i32), num_frags) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to linear skb with %d frags\n\0".as_ptr()) as *const u8), ((b"ipa_tx_dp\0".as_ptr()) as *const u8), (2474 as i32), num_frags);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to linear skb with %d frags\n\0".as_ptr()) as *const u8), ((b"ipa_tx_dp\0".as_ptr()) as *const u8), (2474 as i32), num_frags);
                                        }
                                    }
                                }
                            }
                            break '__lbl_fail_gen;
                        }
                        num_frags = (0 as i32);
                    }
                    if (num_frags) != 0 {
                        desc = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((104u64)).wrapping_mul(((((num_frags).wrapping_add((3 as i32)))) as u64))), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((104u64)).wrapping_mul(((((num_frags).wrapping_add((3 as i32)))) as u64))), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa3_desc);
                        if (!(!(desc).is_null())) {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d failed to alloc desc array\n\0".as_ptr()) as *const u8), ((b"ipa_tx_dp\0".as_ptr()) as *const u8), (2487 as i32)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to alloc desc array\n\0".as_ptr()) as *const u8), ((b"ipa_tx_dp\0".as_ptr()) as *const u8), (2487 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to alloc desc array\n\0".as_ptr()) as *const u8), ((b"ipa_tx_dp\0".as_ptr()) as *const u8), (2487 as i32));
                                        }
                                    }
                                }
                            }
                            break '__lbl_fail_gen;
                        }
                    } else {
                        memset((((((&raw mut (_desc))) as *mut ipa3_desc)) as *mut core::ffi::c_void), (0 as i32), (312 as u64));
                        desc = (((((((&raw mut (_desc))) as *mut ipa3_desc)).wrapping_offset(((0 as i32)) as isize))) as *mut ipa3_desc);
                    }
                    if ((dst_ep_idx) != (((1 as i32)).wrapping_neg())) {
                        network_header = ((skb_network_header(((skb) as *const sk_buff))) as *mut iphdr);
                        data_idx = (0 as i32);
                        if (((*(sys)).policy) == ((((1 as i32)) as u32))) {
                            ((*(desc).wrapping_offset((data_idx) as isize))).is_tag_status = ((1 as i32)) != 0;
                            { let __old = data_idx; let __nv = (__old).wrapping_add(1); data_idx = __nv; __old };
                        }
                        if (((((*(ipa3_ctx)).ipa_hw_type) >= ((((21 as i32)) as u32)))) && (((((((((iphdr::__bf_get_version(((network_header) as *const iphdr))) as i32)) == ((4 as i32)))) && ((((((*(network_header)).protocol) as i32)) == ((1 as i32)))))) || (((((((ipv6hdr::__bf_get_version(((((network_header) as *mut ipv6hdr)) as *const ipv6hdr))) as i32)) == ((6 as i32)))) && ((((((*(((network_header) as *mut ipv6hdr))).nexthdr) as i32)) == ((58 as i32))))))))) {
                            ipa_imm_cmd_modify_ip_packet_init_ex_dest_pipe(((((*((((&raw mut (*(ipa3_ctx)).pkt_init_ex_imm)) as *mut ipa_mem_buffer)).wrapping_offset(((*(ipa3_ctx)).ipa_num_pipes) as isize))).base) as *const core::ffi::c_void), ((dst_ep_idx) as u64));
                            ((*(desc).wrapping_offset((data_idx) as isize))).opcode = (((*(ipa3_ctx)).pkt_init_ex_imm_opcode) as u16);
                            ((*(desc).wrapping_offset((data_idx) as isize))).dma_address = ((*((((&raw mut (*(ipa3_ctx)).pkt_init_ex_imm)) as *mut ipa_mem_buffer)).wrapping_offset(((*(ipa3_ctx)).ipa_num_pipes) as isize))).phys_base;
                        } else {
                            if (((((((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((dst_ep_idx) as isize))).cfg).ulso).is_ulso_pipe) as i32)) != 0) && ((((skb_is_gso(((skb) as *const sk_buff))) as i32)) != 0)) {
                                ((*(desc).wrapping_offset((data_idx) as isize))).opcode = (((*(ipa3_ctx)).pkt_init_ex_imm_opcode) as u16);
                                ((*(desc).wrapping_offset((data_idx) as isize))).dma_address = ((*((((&raw mut (*(ipa3_ctx)).pkt_init_ex_imm)) as *mut ipa_mem_buffer)).wrapping_offset((dst_ep_idx) as isize))).phys_base;
                            } else {
                                ((*(desc).wrapping_offset((data_idx) as isize))).opcode = (((*(ipa3_ctx)).pkt_init_imm_opcode) as u16);
                                ((*(desc).wrapping_offset((data_idx) as isize))).dma_address = (*((((&raw mut (*(ipa3_ctx)).pkt_init_imm)) as *mut u64)).wrapping_offset((dst_ep_idx) as isize));
                            }
                        }
                        ((*(desc).wrapping_offset((data_idx) as isize))).dma_address_valid = ((1 as i32)) != 0;
                        ((*(desc).wrapping_offset((data_idx) as isize))).r#type = (((3 as i32)) as u32);
                        ((*(desc).wrapping_offset((data_idx) as isize))).callback = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, i32)>::None);
                        { let __old = data_idx; let __nv = (__old).wrapping_add(1); data_idx = __nv; __old };
                        ((*(desc).wrapping_offset((data_idx) as isize))).pyld = (((*(skb)).data) as *mut core::ffi::c_void);
                        ((*(desc).wrapping_offset((data_idx) as isize))).len = ((skb_headlen(((skb) as *const sk_buff))) as u16);
                        ((*(desc).wrapping_offset((data_idx) as isize))).r#type = (((1 as i32)) as u32);
                        ((*(desc).wrapping_offset((data_idx) as isize))).callback = Some(ipa3_tx_comp_usr_notify_release);
                        ((*(desc).wrapping_offset((data_idx) as isize))).user1 = ((skb) as *mut core::ffi::c_void);
                        ((*(desc).wrapping_offset((data_idx) as isize))).user2 = (if ((((!(meta).is_null()) && (((((*(meta)).pkt_init_dst_ep_valid) as i32)) != 0))) && (((((*(meta)).pkt_init_dst_ep_remote) as i32)) != 0)) { src_ep_idx } else { dst_ep_idx });
                        if ((!(meta).is_null()) && (((((*(meta)).dma_address_valid) as i32)) != 0)) {
                            ((*(desc).wrapping_offset((data_idx) as isize))).dma_address_valid = ((1 as i32)) != 0;
                            ((*(desc).wrapping_offset((data_idx) as isize))).dma_address = (*(meta)).dma_address;
                        }
                        skb_idx = data_idx;
                        { let __old = data_idx; let __nv = (__old).wrapping_add(1); data_idx = __nv; __old };
                        {
                            f = (0 as i32);
                            let mut __kf_first_1: bool = true;
                            '__kf_loop_1: loop {
                                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = f; let __nv = (__old).wrapping_add(1); f = __nv; __old }; }
                                if !(((f) < (num_frags))) { break '__kf_loop_1; }
                                ((*(desc).wrapping_offset((((data_idx).wrapping_add(f))) as isize))).frag = (((((((&raw mut (*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).frags)) as *mut skb_frag)).wrapping_offset((f) as isize))) as *mut skb_frag);
                                ((*(desc).wrapping_offset((((data_idx).wrapping_add(f))) as isize))).r#type = (((2 as i32)) as u32);
                                ((*(desc).wrapping_offset((((data_idx).wrapping_add(f))) as isize))).len = ((skb_frag_size(((((*(desc).wrapping_offset((((data_idx).wrapping_add(f))) as isize))).frag) as *const skb_frag))) as u16);
                            }
                        }
                        if (num_frags) != 0 {
                            ((*(desc).wrapping_offset((((((data_idx).wrapping_add(f))).wrapping_sub((1 as i32)))) as isize))).callback = ((*(desc).wrapping_offset((skb_idx) as isize))).callback;
                            ((*(desc).wrapping_offset((((((data_idx).wrapping_add(f))).wrapping_sub((1 as i32)))) as isize))).user1 = ((*(desc).wrapping_offset((skb_idx) as isize))).user1;
                            ((*(desc).wrapping_offset((((((data_idx).wrapping_add(f))).wrapping_sub((1 as i32)))) as isize))).user2 = ((*(desc).wrapping_offset((skb_idx) as isize))).user2;
                            ((*(desc).wrapping_offset((skb_idx) as isize))).callback = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, i32)>::None);
                        }
                        if (ipa3_send(sys, ((((num_frags).wrapping_add(data_idx))) as u32), desc, ((1 as i32)) != 0)) != 0 {
                            {
                                { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa_tx_dp\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d fail to send skb %pK num_frags %u SWP\n\0".as_ptr()) as *const u8), ((b"ipa_tx_dp\0".as_ptr()) as *const u8), (2573 as i32), skb, num_frags) };
}
 };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to send skb %pK num_frags %u SWP\n\0".as_ptr()) as *const u8), ((b"ipa_tx_dp\0".as_ptr()) as *const u8), (2573 as i32), skb, num_frags);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to send skb %pK num_frags %u SWP\n\0".as_ptr()) as *const u8), ((b"ipa_tx_dp\0".as_ptr()) as *const u8), (2573 as i32), skb, num_frags);
                                        }
                                    }
                                }
                            }
                            break '__lbl_fail_send;
                        }
                        { let __lp = ((&raw mut ((*(ipa3_ctx)).stats).tx_sw_pkts)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                    } else {
                        data_idx = (0 as i32);
                        if (((*(sys)).policy) == ((((1 as i32)) as u32))) {
                            ((*(desc).wrapping_offset((data_idx) as isize))).is_tag_status = ((1 as i32)) != 0;
                            { let __old = data_idx; let __nv = (__old).wrapping_add(1); data_idx = __nv; __old };
                        }
                        ((*(desc).wrapping_offset((data_idx) as isize))).pyld = (((*(skb)).data) as *mut core::ffi::c_void);
                        ((*(desc).wrapping_offset((data_idx) as isize))).len = ((skb_headlen(((skb) as *const sk_buff))) as u16);
                        ((*(desc).wrapping_offset((data_idx) as isize))).r#type = (((1 as i32)) as u32);
                        ((*(desc).wrapping_offset((data_idx) as isize))).callback = Some(ipa3_tx_comp_usr_notify_release);
                        ((*(desc).wrapping_offset((data_idx) as isize))).user1 = ((skb) as *mut core::ffi::c_void);
                        ((*(desc).wrapping_offset((data_idx) as isize))).user2 = src_ep_idx;
                        if ((!(meta).is_null()) && (((((*(meta)).dma_address_valid) as i32)) != 0)) {
                            ((*(desc).wrapping_offset((data_idx) as isize))).dma_address_valid = ((1 as i32)) != 0;
                            ((*(desc).wrapping_offset((data_idx) as isize))).dma_address = (*(meta)).dma_address;
                        }
                        if ((num_frags) == ((0 as i32))) {
                            if (ipa3_send(sys, ((((data_idx).wrapping_add((1 as i32)))) as u32), desc, ((1 as i32)) != 0)) != 0 {
                                {
                                    { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"ipa_tx_dp\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d fail to send skb %pK HWP\n\0".as_ptr()) as *const u8), ((b"ipa_tx_dp\0".as_ptr()) as *const u8), (2603 as i32), skb) };
}
 };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to send skb %pK HWP\n\0".as_ptr()) as *const u8), ((b"ipa_tx_dp\0".as_ptr()) as *const u8), (2603 as i32), skb);
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to send skb %pK HWP\n\0".as_ptr()) as *const u8), ((b"ipa_tx_dp\0".as_ptr()) as *const u8), (2603 as i32), skb);
                                            }
                                        }
                                    }
                                }
                                break '__lbl_fail_mem;
                            }
                        } else {
                            {
                                f = (0 as i32);
                                let mut __kf_first_2: bool = true;
                                '__kf_loop_2: loop {
                                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = f; let __nv = (__old).wrapping_add(1); f = __nv; __old }; }
                                    if !(((f) < (num_frags))) { break '__kf_loop_2; }
                                    ((*(desc).wrapping_offset((((((data_idx).wrapping_add(f))).wrapping_add((1 as i32)))) as isize))).frag = (((((((&raw mut (*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).frags)) as *mut skb_frag)).wrapping_offset((f) as isize))) as *mut skb_frag);
                                    ((*(desc).wrapping_offset((((((data_idx).wrapping_add(f))).wrapping_add((1 as i32)))) as isize))).r#type = (((2 as i32)) as u32);
                                    ((*(desc).wrapping_offset((((((data_idx).wrapping_add(f))).wrapping_add((1 as i32)))) as isize))).len = ((skb_frag_size(((((*(desc).wrapping_offset((((((data_idx).wrapping_add(f))).wrapping_add((1 as i32)))) as isize))).frag) as *const skb_frag))) as u16);
                                }
                            }
                            ((*(desc).wrapping_offset((((data_idx).wrapping_add(f))) as isize))).callback = ((*(desc).wrapping_offset((data_idx) as isize))).callback;
                            ((*(desc).wrapping_offset((((data_idx).wrapping_add(f))) as isize))).user1 = ((*(desc).wrapping_offset((data_idx) as isize))).user1;
                            ((*(desc).wrapping_offset((((data_idx).wrapping_add(f))) as isize))).user2 = ((*(desc).wrapping_offset((data_idx) as isize))).user2;
                            ((*(desc).wrapping_offset((data_idx) as isize))).callback = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, i32)>::None);
                            if (ipa3_send(sys, ((((((num_frags).wrapping_add(data_idx))).wrapping_add((1 as i32)))) as u32), desc, ((1 as i32)) != 0)) != 0 {
                                {
                                    { static mut _rs__3: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"ipa_tx_dp\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d fail to send skb %pK num_frags %u\n\0".as_ptr()) as *const u8), ((b"ipa_tx_dp\0".as_ptr()) as *const u8), (2624 as i32), skb, num_frags) };
}
 };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to send skb %pK num_frags %u\n\0".as_ptr()) as *const u8), ((b"ipa_tx_dp\0".as_ptr()) as *const u8), (2624 as i32), skb, num_frags);
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to send skb %pK num_frags %u\n\0".as_ptr()) as *const u8), ((b"ipa_tx_dp\0".as_ptr()) as *const u8), (2624 as i32), skb, num_frags);
                                            }
                                        }
                                    }
                                }
                                break '__lbl_fail_mem;
                            }
                        }
                        { let __lp = ((&raw mut ((*(ipa3_ctx)).stats).tx_hw_pkts)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                    }
                    trace_ipa3_tx_done((((*((*(sys)).ep)).client) as u64));
                    if (num_frags) != 0 {
                        kfree(((desc) as *const core::ffi::c_void));
                        { let __lp = ((&raw mut ((*(ipa3_ctx)).stats).tx_non_linear)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                    }
                    return (0 as i32);
                } // label: fail_send
            } // label: fail_mem
            if (num_frags) != 0 {
                kfree(((desc) as *const core::ffi::c_void));
            }
        } // label: fail_gen
        return ((14 as i32)).wrapping_neg();
    } // label: fail_pipe_not_valid
    return ((32 as i32)).wrapping_neg();
    0 as i32
}

// source line 2649
unsafe extern "C" fn ipa3_wq_handle_rx(mut work: *mut work_struct) {
    let mut sys: *mut ipa3_sys_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_sys_context);
    let mut client_type: u32 = 0 as u32;
    sys = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((176 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_sys_context) };
    if (((((*((*(sys)).ep)).client) == ((((35 as i32)) as u32)))) || ((((*((*(sys)).ep)).client) == ((((95 as i32)) as u32))))) {
        client_type = (((95 as i32)) as u32);
    } else {
        if (((((*((*(sys)).ep)).client) == ((((33 as i32)) as u32)))) || ((((*((*(sys)).ep)).client) == ((((127 as i32)) as u32))))) {
            client_type = (((127 as i32)) as u32);
        } else {
            client_type = (*((*(sys)).ep)).client;
        }
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (2666 as i32);
        (log_info).r#type = (0 as u32);
        (log_info).id_string = (if ((((client_type) < ((0 as u32)))) || (((client_type) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((client_type) as isize)) });
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    if (((((ipa_net_initialized) as i32)) != 0) && (!((*(sys)).napi_obj).is_null())) {
        napi_schedule((*(sys)).napi_obj);
    } else {
        if (((((ipa_net_initialized) as i32)) != 0) && ((((*((*(sys)).ep)).client) == ((((121 as i32)) as u32))))) {
            napi_schedule((((&raw mut (*(sys)).napi_rx)) as *mut napi_struct));
        } else {
            if (((*((*(sys)).ep)).client) == ((((105 as i32)) as u32))) {
                tasklet_schedule((((&raw mut (*(sys)).tasklet)) as *mut tasklet_struct));
            } else {
                ipa3_handle_rx(sys);
            }
        }
    }
}

// source line 2678
unsafe extern "C" fn ipa3_wq_repl_rx(mut work: *mut work_struct) {
    let mut sys: *mut ipa3_sys_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_sys_context);
    let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut rx_pkt: *mut ipa3_rx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rx_pkt_wrapper);
    let mut flag: u32 = 0 as u32;
    let mut next: u32 = 0 as u32;
    let mut curr: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                flag = (3264 as u32);
                sys = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((296 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_sys_context) };
                atomic_set((((&raw mut (*((*(sys)).repl)).pending)) as *mut atomic_t), (0 as i32));
                curr = ((atomic_read((((((&raw mut (*((*(sys)).repl)).tail_idx)) as *mut atomic_t)) as *const atomic_t))) as u32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: begin
            1 => {
                '__kf_loop_1: while ((1 as i32)) != 0 {
                    next = { let __a: u32 = ((curr).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (*((*(sys)).repl)).capacity; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
                    if ((next) == (((atomic_read((((((&raw mut (*((*(sys)).repl)).head_idx)) as *mut atomic_t)) as *const atomic_t))) as u32))) {
                        __kforge_lbl = 4; continue '__kforge_sm;
                    }
                    rx_pkt = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmem_cache_alloc_noprof((*(ipa3_ctx)).rx_pkt_wrapper_cache, ((flag) | ((((256 as u64)) as u32))));
    {
    }
} else {
    _res = kmem_cache_alloc_noprof((*(ipa3_ctx)).rx_pkt_wrapper_cache, ((flag) | ((((256 as u64)) as u32))));
}
_res } }) as *mut ipa3_rx_pkt_wrapper);
                    if (!(!(rx_pkt).is_null())) {
                        __kforge_lbl = 4; continue '__kforge_sm;
                    }
                    {
                        {
                            __init_work((((&raw mut (*(rx_pkt)).work)) as *mut work_struct), (0 as i32));
                            (*((((&raw mut (*(rx_pkt)).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(rx_pkt)).work)) as *mut work_struct))).entry)) as *mut list_head));
                            (*((((&raw mut (*(rx_pkt)).work)) as *mut work_struct))).func = Some(ipa3_wq_rx_avail);
                        }
                    }
                    (*(rx_pkt)).sys = sys;
                    core::ptr::write_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).skb)) as *mut *mut sk_buff, (((*(sys)).get_skb).unwrap_unchecked())((*(sys)).rx_buff_sz, flag));
                    if ((core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).skb)) as *const *mut sk_buff)) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff))) {
                        __kforge_lbl = 3; continue '__kforge_sm;
                    }
                    ptr = skb_put(core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).skb)) as *const *mut sk_buff), (*(sys)).rx_buff_sz);
                    core::ptr::write_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).dma_addr)) as *mut u64, dma_map_single_attrs((*(ipa3_ctx)).pdev, ptr, (((*(sys)).rx_buff_sz) as u64), (((2 as i32)) as u32), (0 as u64)));
                    if (dma_mapping_error((*(ipa3_ctx)).pdev, core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).dma_addr)) as *const u64))) != 0 {
                        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_wq_repl_rx\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s dma map fail %pK for %pK sys=%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_wq_repl_rx\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).dma_addr)) as *const u64)) as *mut core::ffi::c_void), ptr, sys) };
}
 };
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                    (*((*((*(sys)).repl)).cache).wrapping_offset((curr) as isize)) = rx_pkt;
                    curr = next;
                    {
                        {
                        }
                        core::arch::asm!("dsb sy", options(nostack));
                    }
                    atomic_set((((&raw mut (*((*(sys)).repl)).tail_idx)) as *mut atomic_t), ((next) as i32));
                }
                return;
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: fail_dma_mapping
            2 => {
                (((*(sys)).free_skb).unwrap_unchecked())(core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).skb)) as *const *mut sk_buff));
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: fail_skb_alloc
            3 => {
                kmem_cache_free((*(ipa3_ctx)).rx_pkt_wrapper_cache, ((rx_pkt) as *mut core::ffi::c_void));
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: fail_kmem_cache_alloc
            4 => {
                if ((atomic_read((((((&raw mut (*((*(sys)).repl)).tail_idx)) as *mut atomic_t)) as *const atomic_t))) == (atomic_read((((((&raw mut (*((*(sys)).repl)).head_idx)) as *mut atomic_t)) as *const atomic_t)))) {
                    if (((((*((*(sys)).ep)).client) == ((((35 as i32)) as u32)))) || ((((*((*(sys)).ep)).client) == ((((95 as i32)) as u32))))) {
                        { let __lp = ((&raw mut ((*(ipa3_ctx)).stats).wan_repl_rx_empty)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                    } else {
                        if (((((*((*(sys)).ep)).client) == ((((33 as i32)) as u32)))) || ((((*((*(sys)).ep)).client) == ((((127 as i32)) as u32))))) {
                            { let __lp = ((&raw mut ((*(ipa3_ctx)).stats).lan_repl_rx_empty)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                        } else {
                            if (((*((*(sys)).ep)).client) == ((((105 as i32)) as u32))) {
                                { let __lp = ((&raw mut ((*(ipa3_ctx)).stats).low_lat_repl_rx_empty)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                            } else {
                                if (((*((*(sys)).ep)).client) == ((((121 as i32)) as u32))) {
                                    { let __lp = ((&raw mut ((*(ipa3_ctx)).stats).rmnet_ll_repl_rx_empty)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                                }
                            }
                        }
                    }
                    { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_wq_repl_rx\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s sys=%pK repl ring empty\n\0".as_ptr()) as *const u8), ((b"ipa3_wq_repl_rx\0".as_ptr()) as *const u8), sys) };
}
 };
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 2750
unsafe extern "C" fn ipa3_alloc_page(mut flag: u32, mut page_order: *mut u32, mut try_lower: bool) -> *mut page {
    let mut page: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    let mut p_order: u32 = (*(page_order));
    page = { { let mut _res: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __dev_alloc_pages_noprof(flag, p_order);
    {
    }
} else {
    _res = __dev_alloc_pages_noprof(flag, p_order);
}
_res } };
    if core::hint::unlikely((!(!(page).is_null()))) {
        if (((((try_lower) as i32)) != 0) && (((p_order) > ((0 as u32))))) {
            p_order = ((p_order).wrapping_sub((((1 as i32)) as u32)));
            page = { { let mut _res: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __dev_alloc_pages_noprof(flag, p_order);
    {
    }
} else {
    _res = __dev_alloc_pages_noprof(flag, p_order);
}
_res } };
            if core::hint::likely(!(page).is_null()) {
                { let __lp = ((&raw mut ((*(ipa3_ctx)).stats).lower_order)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
        }
    }
    (*(page_order)) = p_order;
    return page;
}

// source line 2770
unsafe extern "C" fn ipa3_rmnet_alloc_page(mut flag: u32, mut page_order: *mut u32, mut try_lower: bool) -> *mut page {
    let mut page: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    let mut p_order: u32 = (*(page_order));
    let mut rc: i32 = 0 as i32;
    let mut porder: i32 = 0 as i32;
    '__kf_loop_1: while ((1 as i32)) != 0 {
        page = rmnet_mem_get_pages_entry(flag, p_order, (((&raw mut (rc))) as *mut i32), (((&raw mut (porder))) as *mut i32), (((1 as i32)) as u32));
        if core::hint::unlikely((!(!(page).is_null()))) {
            if (((((try_lower) as i32)) != 0) && (((p_order) > ((0 as u32))))) {
                p_order = ((p_order).wrapping_sub((((1 as i32)) as u32)));
                continue '__kf_loop_1;
            }
            break '__kf_loop_1;
        }
        if ((((core::hint::likely(!(page).is_null())) && (((p_order) < ((*(page_order))))))) && ((((try_lower) as i32)) != 0)) {
            { let __lp = ((&raw mut ((*(ipa3_ctx)).stats).lower_order)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        break '__kf_loop_1;
    }
    if core::hint::unlikely((!(!(page).is_null()))) {
        { {
}
_printk(((b"\x013ipa %s:%d rmnet page alloc fails\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_alloc_page\0".as_ptr()) as *const u8), (2795 as i32)) };
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rmnet page alloc fails\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_alloc_page\0".as_ptr()) as *const u8), (2795 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rmnet page alloc fails\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_alloc_page\0".as_ptr()) as *const u8), (2795 as i32));
                }
            }
        }
    }
    (*(page_order)) = p_order;
    return page;
}

// source line 2802
unsafe extern "C" fn ipa3_alloc_rx_pkt_page(mut flag: u32, mut is_tmp_alloc: bool, mut sys: *mut ipa3_sys_context) -> *mut ipa3_rx_pkt_wrapper {
    let mut rx_pkt: *mut ipa3_rx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rx_pkt_wrapper);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail_page_alloc: {
        '__lbl_fail_dma_mapping: {
            { let __old = flag; let __nv = (__old | ((((524288 as u64)) as u32))); flag = __nv; __nv };
            rx_pkt = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmem_cache_alloc_noprof((*(ipa3_ctx)).rx_pkt_wrapper_cache, ((flag) | ((((256 as u64)) as u32))));
    {
    }
} else {
    _res = kmem_cache_alloc_noprof((*(ipa3_ctx)).rx_pkt_wrapper_cache, ((flag) | ((((256 as u64)) as u32))));
}
_res } }) as *mut ipa3_rx_pkt_wrapper);
            if core::hint::unlikely((!(!(rx_pkt).is_null()))) {
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rx_pkt_wrapper);
            }
            ((*(rx_pkt)).page_data).page_order = (*(sys)).page_order;
            if is_tmp_alloc {
                { let __old = flag; let __nv = (__old | ((24576 as u32))); flag = __nv; __nv };
                ((*(rx_pkt)).page_data).page = ipa3_rmnet_alloc_page(flag, (((&raw mut ((*(rx_pkt)).page_data).page_order)) as *mut u32), ((1 as i32)) != 0);
            } else {
                ((*(rx_pkt)).page_data).page = ipa3_alloc_page(flag, (((&raw mut ((*(rx_pkt)).page_data).page_order)) as *mut u32), (((((is_tmp_alloc) as i32)) != 0) && (((((*(rx_pkt)).page_data).page_order) == ((((3 as i32)) as u32))))));
            }
            if core::hint::unlikely((!(!(((*(rx_pkt)).page_data).page).is_null()))) {
                break '__lbl_fail_page_alloc;
            }
            (*(rx_pkt)).len = (((((4096 as u64)) << ((((*(rx_pkt)).page_data).page_order) as u32))) as u32);
            ((*(rx_pkt)).page_data).dma_addr = dma_map_page_attrs((*(ipa3_ctx)).pdev, ((*(rx_pkt)).page_data).page, (0 as u64), (((*(rx_pkt)).len) as u64), (((2 as i32)) as u32), (0 as u64));
            if (dma_mapping_error((*(ipa3_ctx)).pdev, ((*(rx_pkt)).page_data).dma_addr)) != 0 {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_alloc_rx_pkt_page\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s dma map fail %pK for %pK\n\0".as_ptr()) as *const u8), ((b"ipa3_alloc_rx_pkt_page\0".as_ptr()) as *const u8), ((((*(rx_pkt)).page_data).dma_addr) as *mut core::ffi::c_void), ((*(rx_pkt)).page_data).page) };
}
 };
                break '__lbl_fail_dma_mapping;
            }
            if is_tmp_alloc {
                ((*(rx_pkt)).page_data).is_tmp_alloc = ((1 as i32)) != 0;
            } else {
                ((*(rx_pkt)).page_data).is_tmp_alloc = ((0 as i32)) != 0;
            }
            return rx_pkt;
        } // label: fail_dma_mapping
        __free_pages(((*(rx_pkt)).page_data).page, ((*(rx_pkt)).page_data).page_order);
    } // label: fail_page_alloc
    kmem_cache_free((*(ipa3_ctx)).rx_pkt_wrapper_cache, ((rx_pkt) as *mut core::ffi::c_void));
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rx_pkt_wrapper);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rx_pkt_wrapper)
}

// source line 2854
unsafe extern "C" fn ipa3_replenish_rx_page_cache(mut sys: *mut ipa3_sys_context) {
    let mut rx_pkt: *mut ipa3_rx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rx_pkt_wrapper);
    let mut curr: u32 = 0 as u32;
    {
        curr = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = curr; let __nv = (__old).wrapping_add(1); curr = __nv; __old }; }
            if !(((curr) < ((*((*(sys)).page_recycle_repl)).capacity))) { break '__kf_loop_1; }
            rx_pkt = ipa3_alloc_rx_pkt_page((3264 as u32), ((0 as i32)) != 0, sys);
            if (!(!(rx_pkt).is_null())) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d ipa3_alloc_rx_pkt_page fails\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_rx_page_cache\0".as_ptr()) as *const u8), (2862 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa3_alloc_rx_pkt_page fails\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_rx_page_cache\0".as_ptr()) as *const u8), (2862 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa3_alloc_rx_pkt_page fails\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_rx_page_cache\0".as_ptr()) as *const u8), (2862 as i32));
                            }
                        }
                    }
                }
                ipa_assert();
                break '__kf_loop_1;
            }
            INIT_LIST_HEAD((((&raw mut (*(rx_pkt)).link)) as *mut list_head));
            (*(rx_pkt)).sys = sys;
            list_add_tail((((&raw mut (*(rx_pkt)).link)) as *mut list_head), (((&raw mut (*((*(sys)).page_recycle_repl)).page_repl_head)) as *mut list_head));
        }
    }
    atomic_set((((&raw mut (*((*(sys)).common_sys)).page_avilable)) as *mut atomic_t), (1 as i32));
    return;
}

// source line 2877
unsafe extern "C" fn ipa3_wq_page_repl(mut work: *mut work_struct) {
    let mut sys: *mut ipa3_sys_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_sys_context);
    let mut rx_pkt: *mut ipa3_rx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rx_pkt_wrapper);
    let mut next: u32 = 0 as u32;
    let mut curr: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                sys = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((296 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_sys_context) };
                atomic_set((((&raw mut (*((*(sys)).repl)).pending)) as *mut atomic_t), (0 as i32));
                curr = ((atomic_read((((((&raw mut (*((*(sys)).repl)).tail_idx)) as *mut atomic_t)) as *const atomic_t))) as u32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: begin
            1 => {
                '__kf_loop_1: while ((1 as i32)) != 0 {
                    next = { let __a: u32 = ((curr).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (*((*(sys)).repl)).capacity; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
                    if core::hint::unlikely(((next) == (((atomic_read((((((&raw mut (*((*(sys)).repl)).head_idx)) as *mut atomic_t)) as *const atomic_t))) as u32)))) {
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                    rx_pkt = ipa3_alloc_rx_pkt_page((3264 as u32), ((1 as i32)) != 0, sys);
                    if core::hint::unlikely((!(!(rx_pkt).is_null()))) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d ipa3_alloc_rx_pkt_page fails\n\0".as_ptr()) as *const u8), ((b"ipa3_wq_page_repl\0".as_ptr()) as *const u8), (2895 as i32)) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa3_alloc_rx_pkt_page fails\n\0".as_ptr()) as *const u8), ((b"ipa3_wq_page_repl\0".as_ptr()) as *const u8), (2895 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa3_alloc_rx_pkt_page fails\n\0".as_ptr()) as *const u8), ((b"ipa3_wq_page_repl\0".as_ptr()) as *const u8), (2895 as i32));
                                    }
                                }
                            }
                        }
                        break '__kf_loop_1;
                    }
                    (*(rx_pkt)).sys = sys;
                    (*((*((*(sys)).repl)).cache).wrapping_offset((curr) as isize)) = rx_pkt;
                    curr = next;
                    {
                        {
                        }
                        core::arch::asm!("dsb sy", options(nostack));
                    }
                    atomic_set((((&raw mut (*((*(sys)).repl)).tail_idx)) as *mut atomic_t), ((next) as i32));
                    if (((((((*((*(sys)).ep)).client) == ((((35 as i32)) as u32)))) || ((((*((*(sys)).ep)).client) == ((((95 as i32)) as u32)))))) && ((({ let __a: u32 = ((((atomic_read((((((&raw mut (*((*(sys)).repl)).tail_idx)) as *mut atomic_t)) as *const atomic_t))).wrapping_sub(atomic_read((((((&raw mut (*((*(sys)).repl)).head_idx)) as *mut atomic_t)) as *const atomic_t))))) as u32); let __b: u32 = (*((*(sys)).repl)).capacity; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) > (((atomic_read((((((&raw mut (*(ipa3_ctx)).ipa_temp_pool_capacity)) as *mut atomic_t)) as *const atomic_t))) as u32))))) {
                        break '__kf_loop_1;
                    }
                }
                return;
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: fail_kmem_cache_alloc
            2 => {
                if ((atomic_read((((((&raw mut (*((*(sys)).repl)).tail_idx)) as *mut atomic_t)) as *const atomic_t))) == (atomic_read((((((&raw mut (*((*(sys)).repl)).head_idx)) as *mut atomic_t)) as *const atomic_t)))) {
                    if (((((*((*(sys)).ep)).client) == ((((35 as i32)) as u32)))) || ((((*((*(sys)).ep)).client) == ((((95 as i32)) as u32))))) {
                        { let __lp = ((&raw mut ((*(ipa3_ctx)).stats).wan_repl_rx_empty)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                    }
                    if (((*((*(sys)).ep)).client) == ((((121 as i32)) as u32))) {
                        { let __lp = ((&raw mut ((*(ipa3_ctx)).stats).rmnet_ll_repl_rx_empty)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                    }
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_wq_page_repl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s sys=%pK wq_repl ring empty\n\0".as_ptr()) as *const u8), ((b"ipa3_wq_page_repl\0".as_ptr()) as *const u8), sys) };
}
 };
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 2929
#[inline(always)]
unsafe extern "C" fn __trigger_repl_work(mut sys: *mut ipa3_sys_context) {
    let mut tail: i32 = 0 as i32;
    let mut head: i32 = 0 as i32;
    let mut avail: i32 = 0 as i32;
    let mut thrshld: u32 = (0 as u32);
    if (atomic_read((((((&raw mut (*((*(sys)).repl)).pending)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        return;
    }
    tail = atomic_read((((((&raw mut (*((*(sys)).repl)).tail_idx)) as *mut atomic_t)) as *const atomic_t));
    head = atomic_read((((((&raw mut (*((*(sys)).repl)).head_idx)) as *mut atomic_t)) as *const atomic_t));
    avail = (({ let __a: u32 = ((((tail).wrapping_sub(head))) as u32); let __b: u32 = (*((*(sys)).repl)).capacity; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
    thrshld = (if (((((((*((*(sys)).ep)).client) == ((((35 as i32)) as u32)))) || ((((*((*(sys)).ep)).client) == ((((95 as i32)) as u32)))))) && (((((*(ipa3_ctx)).ipa_wan_skb_page) as i32)) != 0)) { (({ let __a: i32 = atomic_read((((((&raw mut (*(ipa3_ctx)).ipa_temp_pool_capacity)) as *mut atomic_t)) as *const atomic_t)); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32) } else { { let __a: u32 = (*((*(sys)).repl)).capacity; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } });
    if ((((avail) as u32)) < (thrshld)) {
        atomic_set((((&raw mut (*((*(sys)).repl)).pending)) as *mut atomic_t), (1 as i32));
        queue_work((*(sys)).repl_wq, (((&raw mut (*(sys)).repl_work)) as *mut work_struct));
    }
}

// source line 2953
unsafe extern "C" fn ipa3_get_free_page(mut sys: *mut ipa3_sys_context, mut stats_i: u32) -> *mut ipa3_rx_pkt_wrapper {
    let mut rx_pkt: *mut ipa3_rx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rx_pkt_wrapper);
    let mut tmp: *mut ipa3_rx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rx_pkt_wrapper);
    let mut cur_page: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    let mut i: i32 = (0 as i32);
    let mut LOOP_THRESHOLD: u8 = (*(ipa3_ctx)).page_poll_threshold;
    spin_lock_bh((((&raw mut (*((*(sys)).common_sys)).spinlock)) as *mut spinlock));
    {
        { { let __v: *mut ipa3_rx_pkt_wrapper = { {
}
((((((((*((((&raw mut (*((*(sys)).page_recycle_repl)).page_repl_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rx_pkt_wrapper) }; rx_pkt = __v; __v }; { let __v: *mut ipa3_rx_pkt_wrapper = { {
}
(((((((((*(rx_pkt)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rx_pkt_wrapper) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut ipa3_rx_pkt_wrapper = tmp; rx_pkt = __v; __v }; { let __v: *mut ipa3_rx_pkt_wrapper = { {
}
(((((((((*(tmp)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rx_pkt_wrapper) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(rx_pkt)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*((*(sys)).page_recycle_repl)).page_repl_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((i) == (((LOOP_THRESHOLD) as i32))) {
                break '__kf_loop_1;
            }
            cur_page = ((*(rx_pkt)).page_data).page;
            if ((page_ref_count(((cur_page) as *const page))) == ((1 as i32))) {
                page_ref_inc(cur_page);
                list_del_init((((&raw mut (*(rx_pkt)).link)) as *mut list_head));
                { let __lp = ((((((((((&raw mut ((*(ipa3_ctx)).stats).page_recycle_cnt)) as *mut [u64; 30])).wrapping_offset((stats_i) as isize))) as *mut u64)).wrapping_offset((i) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                (*((*(sys)).common_sys)).napi_sort_page_thrshld_cnt = (0 as u32);
                spin_unlock_bh((((&raw mut (*((*(sys)).common_sys)).spinlock)) as *mut spinlock));
                return rx_pkt;
            }
            { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
        }
    }
    spin_unlock_bh((((&raw mut (*((*(sys)).common_sys)).spinlock)) as *mut spinlock));
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d napi_sort_page_thrshld_cnt = %d ipa_max_napi_sort_page_thrshld = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_get_free_page\0".as_ptr()) as *const u8), (2985 as i32), (*((*(sys)).common_sys)).napi_sort_page_thrshld_cnt, (*(ipa3_ctx)).ipa_max_napi_sort_page_thrshld);
            }
        }
    }
    if (((*((*(sys)).common_sys)).napi_sort_page_thrshld_cnt) >= ((*(ipa3_ctx)).ipa_max_napi_sort_page_thrshld)) {
        atomic_set((((&raw mut (*((*(sys)).common_sys)).page_avilable)) as *mut atomic_t), (0 as i32));
        tasklet_schedule((((&raw mut (*((*(sys)).common_sys)).tasklet_find_freepage)) as *mut tasklet_struct));
        { let __lp = ((((((&raw mut ((*(ipa3_ctx)).stats).num_sort_tasklet_sched)) as *mut u64)).wrapping_offset((stats_i) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
        spin_lock((((&raw mut (*(ipa3_ctx)).notifier_lock)) as *mut spinlock));
        if ((((((*(ipa3_ctx)).ipa_rmnet_notifier_enabled) as i32)) != 0) && ((!((*(ipa3_ctx)).free_page_task_scheduled)))) {
            atomic_inc((((&raw mut ((*(ipa3_ctx)).stats).num_free_page_task_scheduled)) as *mut atomic_t));
            if ((stats_i) == ((((2 as i32)) as u32))) {
                raw_notifier_call_chain((*(ipa3_ctx)).ipa_rmnet_notifier_list_internal, (((8 as i32)) as u64), (((((&raw mut (*((*(sys)).common_sys)).napi_sort_page_thrshld_cnt)) as *mut u32)) as *mut core::ffi::c_void));
            } else {
                raw_notifier_call_chain((*(ipa3_ctx)).ipa_rmnet_notifier_list_internal, (((7 as i32)) as u64), (((((&raw mut (*((*(sys)).common_sys)).napi_sort_page_thrshld_cnt)) as *mut u32)) as *mut core::ffi::c_void));
            }
            (*(ipa3_ctx)).free_page_task_scheduled = ((1 as i32)) != 0;
        }
        spin_unlock((((&raw mut (*(ipa3_ctx)).notifier_lock)) as *mut spinlock));
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rx_pkt_wrapper);
}

// source line 3011
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_register_notifier(mut fn_ptr: *mut core::ffi::c_void) -> i32 {
    let mut ipa_notifier_block: *mut ipa_notifier_block_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_notifier_block_data);
    if ((fn_ptr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        return ((14 as i32)).wrapping_neg();
    }
    spin_lock((((&raw mut (*(ipa3_ctx)).notifier_lock)) as *mut spinlock));
    ipa_notifier_block = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_notifier_block_data);
    if ((ipa_notifier_block) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_notifier_block_data))) {
        {
            { {
}
_printk(((b"\x013ipa-wan %s:%d Buffer threshold notifier failure\n\0".as_ptr()) as *const u8), ((b"ipa_register_notifier\0".as_ptr()) as *const u8), (3019 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Buffer threshold notifier failure\n\0".as_ptr()) as *const u8), ((b"ipa_register_notifier\0".as_ptr()) as *const u8), (3019 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Buffer threshold notifier failure\n\0".as_ptr()) as *const u8), ((b"ipa_register_notifier\0".as_ptr()) as *const u8), (3019 as i32));
                }
            }
        }
        spin_unlock((((&raw mut (*(ipa3_ctx)).notifier_lock)) as *mut spinlock));
        return ((14 as i32)).wrapping_neg();
    }
    ((*(ipa_notifier_block)).ipa_rmnet_notifier).notifier_call = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut notifier_block, u64, *mut core::ffi::c_void) -> i32>>((fn_ptr) as *const ());
    list_add((((&raw mut (*(ipa_notifier_block)).entry)) as *mut list_head), (((&raw mut (*(ipa3_ctx)).notifier_block_list_head)) as *mut list_head));
    raw_notifier_chain_register((*(ipa3_ctx)).ipa_rmnet_notifier_list_internal, (((&raw mut (*(ipa_notifier_block)).ipa_rmnet_notifier)) as *mut notifier_block));
    {
        { {
}
_printk(((b"\x013ipa-wan %s:%d Registered noifier for buffer threshold\n\0".as_ptr()) as *const u8), ((b"ipa_register_notifier\0".as_ptr()) as *const u8), (3027 as i32)) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Registered noifier for buffer threshold\n\0".as_ptr()) as *const u8), ((b"ipa_register_notifier\0".as_ptr()) as *const u8), (3027 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Registered noifier for buffer threshold\n\0".as_ptr()) as *const u8), ((b"ipa_register_notifier\0".as_ptr()) as *const u8), (3027 as i32));
            }
        }
    }
    (*(ipa3_ctx)).ipa_rmnet_notifier_enabled = ((1 as i32)) != 0;
    spin_unlock((((&raw mut (*(ipa3_ctx)).notifier_lock)) as *mut spinlock));
    return (0 as i32);
}

// source line 3035
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_unregister_notifier(mut fn_ptr: *mut core::ffi::c_void) -> i32 {
    let mut ipa_notifier_block: *mut ipa_notifier_block_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_notifier_block_data);
    let mut temp: *mut ipa_notifier_block_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_notifier_block_data);
    if ((fn_ptr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        return ((14 as i32)).wrapping_neg();
    }
    spin_lock((((&raw mut (*(ipa3_ctx)).notifier_lock)) as *mut spinlock));
    {
        { { let __v: *mut ipa_notifier_block_data = { {
}
((((((((*((((&raw mut (*(ipa3_ctx)).notifier_block_list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_notifier_block_data) }; ipa_notifier_block = __v; __v }; { let __v: *mut ipa_notifier_block_data = { {
}
(((((((((*(ipa_notifier_block)).entry).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_notifier_block_data) }; temp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut ipa_notifier_block_data = temp; ipa_notifier_block = __v; __v }; { let __v: *mut ipa_notifier_block_data = { {
}
(((((((((*(temp)).entry).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_notifier_block_data) }; temp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(ipa_notifier_block)).entry)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ipa3_ctx)).notifier_block_list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((match (((*(ipa_notifier_block)).ipa_rmnet_notifier).notifier_call) { Some(__f) => __f as usize, None => 0usize }) as u64)) == (((match (core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut notifier_block, u64, *mut core::ffi::c_void) -> i32>>((fn_ptr) as *const ())) { Some(__f) => __f as usize, None => 0usize }) as u64))) {
                raw_notifier_chain_unregister((*(ipa3_ctx)).ipa_rmnet_notifier_list_internal, (((&raw mut (*(ipa_notifier_block)).ipa_rmnet_notifier)) as *mut notifier_block));
                list_del((((&raw mut (*(ipa_notifier_block)).entry)) as *mut list_head));
                kfree(((ipa_notifier_block) as *const core::ffi::c_void));
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d Client removed from list and unregistered succesfully\n\0".as_ptr()) as *const u8), ((b"ipa_unregister_notifier\0".as_ptr()) as *const u8), (3048 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Client removed from list and unregistered succesfully\n\0".as_ptr()) as *const u8), ((b"ipa_unregister_notifier\0".as_ptr()) as *const u8), (3048 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Client removed from list and unregistered succesfully\n\0".as_ptr()) as *const u8), ((b"ipa_unregister_notifier\0".as_ptr()) as *const u8), (3048 as i32));
                        }
                    }
                }
                spin_unlock((((&raw mut (*(ipa3_ctx)).notifier_lock)) as *mut spinlock));
                return (0 as i32);
            }
        }
    }
    spin_unlock((((&raw mut (*(ipa3_ctx)).notifier_lock)) as *mut spinlock));
    {
        { {
}
_printk(((b"\x013ipa-wan %s:%d Unable to find the client in the list\n\0".as_ptr()) as *const u8), ((b"ipa_unregister_notifier\0".as_ptr()) as *const u8), (3054 as i32)) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Unable to find the client in the list\n\0".as_ptr()) as *const u8), ((b"ipa_unregister_notifier\0".as_ptr()) as *const u8), (3054 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Unable to find the client in the list\n\0".as_ptr()) as *const u8), ((b"ipa_unregister_notifier\0".as_ptr()) as *const u8), (3054 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 3059
unsafe extern "C" fn ipa3_replenish_rx_page_recycle(mut sys: *mut ipa3_sys_context) {
    let mut rx_pkt: *mut ipa3_rx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rx_pkt_wrapper);
    let mut ret: i32 = 0 as i32;
    let mut rx_len_cached: i32 = (0 as i32);
    let mut gsi_xfer_elem_array: [gsi_xfer_elem; 36] = core::mem::zeroed::<[gsi_xfer_elem; 36]>();
    let mut curr_wq: u32 = 0 as u32;
    let mut idx: i32 = (0 as i32);
    let mut stats_i: u32 = (0 as u32);
    if (((((*(sys)).rx_pool_sz).wrapping_sub((*(sys)).len))) < ((((20 as i32)) as u32))) {
        return;
    }
    match (((*((*(sys)).ep)).client) as i128) {
        95 => '__kf_sw_1: {
            stats_i = (0 as u32);
            break '__kf_sw_1;
        },
        35 => '__kf_sw_1: {
            stats_i = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        121 => '__kf_sw_1: {
            stats_i = (((2 as i32)) as u32);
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
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_replenish_rx_page_recycle\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Unexpected client%d\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_rx_page_recycle\0".as_ptr()) as *const u8), (3083 as i32), (*((*(sys)).ep)).client) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Unexpected client%d\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_rx_page_recycle\0".as_ptr()) as *const u8), (3083 as i32), (*((*(sys)).ep)).client);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Unexpected client%d\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_rx_page_recycle\0".as_ptr()) as *const u8), (3083 as i32), (*((*(sys)).ep)).client);
                        }
                    }
                }
            }
        },
    }
    rx_len_cached = (((*(sys)).len) as i32);
    curr_wq = ((atomic_read((((((&raw mut (*((*(sys)).repl)).head_idx)) as *mut atomic_t)) as *const atomic_t))) as u32);
    '__kf_loop_2: while ((((rx_len_cached) as u32)) < ((*(sys)).rx_pool_sz)) {
        if (((atomic_read((((((&raw mut (*((*(sys)).common_sys)).page_avilable)) as *mut atomic_t)) as *const atomic_t))) != 0) && ((({ let __v: *mut ipa3_rx_pkt_wrapper = ipa3_get_free_page(sys, stats_i); rx_pkt = __v; __v }) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rx_pkt_wrapper))))) {
            { let __lp = ((&raw mut ((*((((&raw mut ((*(ipa3_ctx)).stats).page_recycle_stats)) as *mut ipa3_page_recycle_stats)).wrapping_offset((stats_i) as isize))).page_recycled)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } else {
            if ((curr_wq) == (((atomic_read((((((&raw mut (*((*(sys)).repl)).tail_idx)) as *mut atomic_t)) as *const atomic_t))) as u32))) {
                break '__kf_loop_2;
            }
            { let __lp = ((&raw mut ((*((((&raw mut ((*(ipa3_ctx)).stats).page_recycle_stats)) as *mut ipa3_page_recycle_stats)).wrapping_offset((stats_i) as isize))).tmp_alloc)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            rx_pkt = (*((*((*(sys)).repl)).cache).wrapping_offset((curr_wq) as isize));
            curr_wq = (if (({ let __old = curr_wq; let __nv = (__old).wrapping_add(1); curr_wq = __nv; __nv }) == ((*((*(sys)).repl)).capacity)) { (0 as u32) } else { curr_wq });
        }
        (*(rx_pkt)).sys = sys;
        trace_ipa3_replenish_rx_page_recycle(stats_i, ((*(rx_pkt)).page_data).page, ((*(rx_pkt)).page_data).is_tmp_alloc);
        dma_sync_single_for_device((*(ipa3_ctx)).pdev, ((*(rx_pkt)).page_data).dma_addr, (((*(rx_pkt)).len) as u64), (((2 as i32)) as u32));
        ((*((((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem)).wrapping_offset((idx) as isize))).addr = ((*(rx_pkt)).page_data).dma_addr;
        ((*((((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem)).wrapping_offset((idx) as isize))).len = (((*(rx_pkt)).len) as u16);
        ((*((((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem)).wrapping_offset((idx) as isize))).flags = (((512 as i32)) as u16);
        { let __lp = ((&raw mut ((*((((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem)).wrapping_offset((idx) as isize))).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((256 as i32)) as u16))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*((((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem)).wrapping_offset((idx) as isize))).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((1024 as i32)) as u16))); *__lp = __nv; __nv };
        ((*((((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem)).wrapping_offset((idx) as isize))).r#type = (0 as u32);
        ((*((((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem)).wrapping_offset((idx) as isize))).xfer_user_data = ((rx_pkt) as *mut core::ffi::c_void);
        { let __old = rx_len_cached; let __nv = (__old).wrapping_add(1); rx_len_cached = __nv; __old };
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        { let __lp = ((&raw mut ((*((((&raw mut ((*(ipa3_ctx)).stats).page_recycle_stats)) as *mut ipa3_page_recycle_stats)).wrapping_offset((stats_i) as isize))).total_replenished)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        if ((idx) == ((36 as i32))) {
            ret = gsi_queue_xfer((*((*(sys)).ep)).gsi_chan_hdl, ((idx) as u16), (((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem), ((0 as i32)) != 0);
            if ((ret) != ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed to provide buffer: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_rx_page_recycle\0".as_ptr()) as *const u8), (3136 as i32), ret) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to provide buffer: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_rx_page_recycle\0".as_ptr()) as *const u8), (3136 as i32), ret);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to provide buffer: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_rx_page_recycle\0".as_ptr()) as *const u8), (3136 as i32), ret);
                            }
                        }
                    }
                }
                ipa_assert();
                break '__kf_loop_2;
            }
            idx = (0 as i32);
        }
    }
    ret = gsi_queue_xfer((*((*(sys)).ep)).gsi_chan_hdl, ((idx) as u16), (((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem), ((1 as i32)) != 0);
    if ((ret) == ((0 as i32))) {
        {
            {
            }
            core::arch::asm!("dsb sy", options(nostack));
        }
        atomic_set((((&raw mut (*((*(sys)).repl)).head_idx)) as *mut atomic_t), ((curr_wq) as i32));
        (*(sys)).len = ((rx_len_cached) as u32);
    } else {
        {
            { {
}
_printk(((b"\x013ipa %s:%d failed to provide buffer: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_rx_page_recycle\0".as_ptr()) as *const u8), (3153 as i32), ret) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to provide buffer: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_rx_page_recycle\0".as_ptr()) as *const u8), (3153 as i32), ret);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to provide buffer: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_rx_page_recycle\0".as_ptr()) as *const u8), (3153 as i32), ret);
                    }
                }
            }
        }
        ipa_assert();
    }
    if (*(sys)).common_buff_pool {
        __trigger_repl_work((*(sys)).common_sys);
    } else {
        __trigger_repl_work(sys);
    }
    if ((rx_len_cached) <= ((32 as i32))) {
        if (((*((*(sys)).ep)).client) == ((((35 as i32)) as u32))) {
            { let __lp = ((&raw mut ((*(ipa3_ctx)).stats).wan_rx_empty)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
            spin_lock((((&raw mut (*(ipa3_ctx)).notifier_lock)) as *mut spinlock));
            if ((((((*(ipa3_ctx)).ipa_rmnet_notifier_enabled) as i32)) != 0) && ((!((*(ipa3_ctx)).buff_below_thresh_for_def_pipe_notified)))) {
                atomic_inc((((&raw mut ((*(ipa3_ctx)).stats).num_buff_below_thresh_for_def_pipe_notified)) as *mut atomic_t));
                raw_notifier_call_chain((*(ipa3_ctx)).ipa_rmnet_notifier_list_internal, (((3 as i32)) as u64), (((((&raw mut (rx_len_cached))) as *mut i32)) as *mut core::ffi::c_void));
                (*(ipa3_ctx)).buff_above_thresh_for_def_pipe_notified = ((0 as i32)) != 0;
                (*(ipa3_ctx)).buff_below_thresh_for_def_pipe_notified = ((1 as i32)) != 0;
            }
            spin_unlock((((&raw mut (*(ipa3_ctx)).notifier_lock)) as *mut spinlock));
        } else {
            if (((*((*(sys)).ep)).client) == ((((95 as i32)) as u32))) {
                { let __lp = ((&raw mut ((*(ipa3_ctx)).stats).wan_rx_empty_coal)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                spin_lock((((&raw mut (*(ipa3_ctx)).notifier_lock)) as *mut spinlock));
                if ((((((*(ipa3_ctx)).ipa_rmnet_notifier_enabled) as i32)) != 0) && ((!((*(ipa3_ctx)).buff_below_thresh_for_coal_pipe_notified)))) {
                    atomic_inc((((&raw mut ((*(ipa3_ctx)).stats).num_buff_below_thresh_for_coal_pipe_notified)) as *mut atomic_t));
                    raw_notifier_call_chain((*(ipa3_ctx)).ipa_rmnet_notifier_list_internal, (((4 as i32)) as u64), (((((&raw mut (rx_len_cached))) as *mut i32)) as *mut core::ffi::c_void));
                    (*(ipa3_ctx)).buff_above_thresh_for_coal_pipe_notified = ((0 as i32)) != 0;
                    (*(ipa3_ctx)).buff_below_thresh_for_coal_pipe_notified = ((1 as i32)) != 0;
                }
                spin_unlock((((&raw mut (*(ipa3_ctx)).notifier_lock)) as *mut spinlock));
            } else {
                if (((*((*(sys)).ep)).client) == ((((33 as i32)) as u32))) {
                    { let __lp = ((&raw mut ((*(ipa3_ctx)).stats).lan_rx_empty)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                } else {
                    if (((*((*(sys)).ep)).client) == ((((127 as i32)) as u32))) {
                        { let __lp = ((&raw mut ((*(ipa3_ctx)).stats).lan_rx_empty_coal)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                    } else {
                        if (((*((*(sys)).ep)).client) == ((((121 as i32)) as u32))) {
                            { let __lp = ((&raw mut ((*(ipa3_ctx)).stats).rmnet_ll_rx_empty)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                            spin_lock((((&raw mut (*(ipa3_ctx)).notifier_lock)) as *mut spinlock));
                            if ((((((*(ipa3_ctx)).ipa_rmnet_notifier_enabled) as i32)) != 0) && ((!((*(ipa3_ctx)).buff_below_thresh_for_ll_pipe_notified)))) {
                                atomic_inc((((&raw mut ((*(ipa3_ctx)).stats).num_buff_below_thresh_for_ll_pipe_notified)) as *mut atomic_t));
                                raw_notifier_call_chain((*(ipa3_ctx)).ipa_rmnet_notifier_list_internal, (((6 as i32)) as u64), (((((&raw mut (rx_len_cached))) as *mut i32)) as *mut core::ffi::c_void));
                                (*(ipa3_ctx)).buff_above_thresh_for_ll_pipe_notified = ((0 as i32)) != 0;
                                (*(ipa3_ctx)).buff_below_thresh_for_ll_pipe_notified = ((1 as i32)) != 0;
                            }
                            spin_unlock((((&raw mut (*(ipa3_ctx)).notifier_lock)) as *mut spinlock));
                        } else {
                            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_dp_33();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                        }
                    }
                }
            }
        }
    }
    if ((rx_len_cached) >= ((112 as i32))) {
        if (((*((*(sys)).ep)).client) == ((((35 as i32)) as u32))) {
            spin_lock((((&raw mut (*(ipa3_ctx)).notifier_lock)) as *mut spinlock));
            if ((((((*(ipa3_ctx)).ipa_rmnet_notifier_enabled) as i32)) != 0) && ((!((*(ipa3_ctx)).buff_above_thresh_for_def_pipe_notified)))) {
                atomic_inc((((&raw mut ((*(ipa3_ctx)).stats).num_buff_above_thresh_for_def_pipe_notified)) as *mut atomic_t));
                raw_notifier_call_chain((*(ipa3_ctx)).ipa_rmnet_notifier_list_internal, (((1 as i32)) as u64), (((((&raw mut (rx_len_cached))) as *mut i32)) as *mut core::ffi::c_void));
                (*(ipa3_ctx)).buff_above_thresh_for_def_pipe_notified = ((1 as i32)) != 0;
                (*(ipa3_ctx)).buff_below_thresh_for_def_pipe_notified = ((0 as i32)) != 0;
            }
            spin_unlock((((&raw mut (*(ipa3_ctx)).notifier_lock)) as *mut spinlock));
        } else {
            if (((*((*(sys)).ep)).client) == ((((95 as i32)) as u32))) {
                spin_lock((((&raw mut (*(ipa3_ctx)).notifier_lock)) as *mut spinlock));
                if ((((((*(ipa3_ctx)).ipa_rmnet_notifier_enabled) as i32)) != 0) && ((!((*(ipa3_ctx)).buff_above_thresh_for_coal_pipe_notified)))) {
                    atomic_inc((((&raw mut ((*(ipa3_ctx)).stats).num_buff_above_thresh_for_coal_pipe_notified)) as *mut atomic_t));
                    raw_notifier_call_chain((*(ipa3_ctx)).ipa_rmnet_notifier_list_internal, (((2 as i32)) as u64), (((((&raw mut (rx_len_cached))) as *mut i32)) as *mut core::ffi::c_void));
                    (*(ipa3_ctx)).buff_above_thresh_for_coal_pipe_notified = ((1 as i32)) != 0;
                    (*(ipa3_ctx)).buff_below_thresh_for_coal_pipe_notified = ((0 as i32)) != 0;
                }
                spin_unlock((((&raw mut (*(ipa3_ctx)).notifier_lock)) as *mut spinlock));
            } else {
                if (((*((*(sys)).ep)).client) == ((((121 as i32)) as u32))) {
                    spin_lock((((&raw mut (*(ipa3_ctx)).notifier_lock)) as *mut spinlock));
                    if ((((((*(ipa3_ctx)).ipa_rmnet_notifier_enabled) as i32)) != 0) && ((!((*(ipa3_ctx)).buff_above_thresh_for_ll_pipe_notified)))) {
                        atomic_inc((((&raw mut ((*(ipa3_ctx)).stats).num_buff_above_thresh_for_ll_pipe_notified)) as *mut atomic_t));
                        raw_notifier_call_chain((*(ipa3_ctx)).ipa_rmnet_notifier_list_internal, (((5 as i32)) as u64), (((((&raw mut (rx_len_cached))) as *mut i32)) as *mut core::ffi::c_void));
                        (*(ipa3_ctx)).buff_above_thresh_for_ll_pipe_notified = ((1 as i32)) != 0;
                        (*(ipa3_ctx)).buff_below_thresh_for_ll_pipe_notified = ((0 as i32)) != 0;
                    }
                    spin_unlock((((&raw mut (*(ipa3_ctx)).notifier_lock)) as *mut spinlock));
                }
            }
        }
    }
    return;
}

// source line 3250
unsafe extern "C" fn ipa3_replenish_wlan_rx_cache(mut sys: *mut ipa3_sys_context) {
    let mut rx_pkt: *mut ipa3_rx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rx_pkt_wrapper);
    let mut tmp: *mut ipa3_rx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rx_pkt_wrapper);
    let mut ret: i32 = 0 as i32;
    let mut gsi_xfer_elem_one: gsi_xfer_elem = core::mem::zeroed::<gsi_xfer_elem>();
    let mut rx_len_cached: u32 = 0 as u32;
    '__lbl_fail_provide_rx_buffer: {
        rx_pkt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rx_pkt_wrapper);
        rx_len_cached = (0 as u32);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_wlan_rx_cache\0".as_ptr()) as *const u8), (3258 as i32));
                }
            }
        }
        spin_lock_bh((((&raw mut ((*(ipa3_ctx)).wc_memb).wlan_spinlock)) as *mut spinlock));
        rx_len_cached = (*(sys)).len;
        if ((rx_len_cached) < ((*(sys)).rx_pool_sz)) {
            {
                { { let __v: *mut ipa3_rx_pkt_wrapper = { {
}
((((((((*((((&raw mut ((*(ipa3_ctx)).wc_memb).wlan_comm_desc_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rx_pkt_wrapper) }; rx_pkt = __v; __v }; { let __v: *mut ipa3_rx_pkt_wrapper = { {
}
(((((((((*(rx_pkt)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rx_pkt_wrapper) }; tmp = __v; __v } };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut ipa3_rx_pkt_wrapper = tmp; rx_pkt = __v; __v }; { let __v: *mut ipa3_rx_pkt_wrapper = { {
}
(((((((((*(tmp)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rx_pkt_wrapper) }; tmp = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(rx_pkt)).link)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(ipa3_ctx)).wc_memb).wlan_comm_desc_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    list_del((((&raw mut (*(rx_pkt)).link)) as *mut list_head));
                    if ((((*(ipa3_ctx)).wc_memb).wlan_comm_free_cnt) > ((0 as u32))) {
                        { let __lp = ((&raw mut ((*(ipa3_ctx)).wc_memb).wlan_comm_free_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    }
                    (*(rx_pkt)).len = (0 as u32);
                    (*(rx_pkt)).sys = sys;
                    memset((((((&raw mut (gsi_xfer_elem_one))) as *mut gsi_xfer_elem)) as *mut core::ffi::c_void), (0 as i32), (24u64));
                    (gsi_xfer_elem_one).addr = core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).dma_addr)) as *const u64);
                    (gsi_xfer_elem_one).len = (((2048 as i32)) as u16);
                    { let __lp = ((&raw mut (gsi_xfer_elem_one).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((512 as i32)) as u16))); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (gsi_xfer_elem_one).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((256 as i32)) as u16))); *__lp = __nv; __nv };
                    (gsi_xfer_elem_one).r#type = (0 as u32);
                    (gsi_xfer_elem_one).xfer_user_data = ((rx_pkt) as *mut core::ffi::c_void);
                    ret = gsi_queue_xfer((*((*(sys)).ep)).gsi_chan_hdl, (((1 as i32)) as u16), (((&raw mut (gsi_xfer_elem_one))) as *mut gsi_xfer_elem), ((1 as i32)) != 0);
                    if (ret) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d failed to provide buffer: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_wlan_rx_cache\0".as_ptr()) as *const u8), (3287 as i32), ret) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to provide buffer: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_wlan_rx_cache\0".as_ptr()) as *const u8), (3287 as i32), ret);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to provide buffer: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_wlan_rx_cache\0".as_ptr()) as *const u8), (3287 as i32), ret);
                                    }
                                }
                            }
                        }
                        break '__lbl_fail_provide_rx_buffer;
                    }
                    rx_len_cached = { let __lp = ((&raw mut (*(sys)).len)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                    if ((rx_len_cached) >= ((*(sys)).rx_pool_sz)) {
                        spin_unlock_bh((((&raw mut ((*(ipa3_ctx)).wc_memb).wlan_spinlock)) as *mut spinlock));
                        return;
                    }
                }
            }
        }
        spin_unlock_bh((((&raw mut ((*(ipa3_ctx)).wc_memb).wlan_spinlock)) as *mut spinlock));
        if ((((rx_len_cached) < ((*(sys)).rx_pool_sz))) && (((((*(ipa3_ctx)).wc_memb).wlan_comm_total_cnt) < ((((900 as i32)) as u32))))) {
            ipa3_replenish_rx_cache(sys);
            { let __lp = ((&raw mut ((*(ipa3_ctx)).wc_memb).wlan_comm_total_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(sys)).len).wrapping_sub(rx_len_cached))); *__lp = __nv; __nv };
        }
        return;
    } // label: fail_provide_rx_buffer
    list_del((((&raw mut (*(rx_pkt)).link)) as *mut list_head));
    spin_unlock_bh((((&raw mut ((*(ipa3_ctx)).wc_memb).wlan_spinlock)) as *mut spinlock));
}

// source line 3317
unsafe extern "C" fn ipa3_cleanup_wlan_rx_common_cache() {
    let mut rx_pkt: *mut ipa3_rx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rx_pkt_wrapper);
    let mut tmp: *mut ipa3_rx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rx_pkt_wrapper);
    spin_lock_bh((((&raw mut ((*(ipa3_ctx)).wc_memb).wlan_spinlock)) as *mut spinlock));
    {
        { { let __v: *mut ipa3_rx_pkt_wrapper = { {
}
((((((((*((((&raw mut ((*(ipa3_ctx)).wc_memb).wlan_comm_desc_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rx_pkt_wrapper) }; rx_pkt = __v; __v }; { let __v: *mut ipa3_rx_pkt_wrapper = { {
}
(((((((((*(rx_pkt)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rx_pkt_wrapper) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut ipa3_rx_pkt_wrapper = tmp; rx_pkt = __v; __v }; { let __v: *mut ipa3_rx_pkt_wrapper = { {
}
(((((((((*(tmp)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rx_pkt_wrapper) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(rx_pkt)).link)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(ipa3_ctx)).wc_memb).wlan_comm_desc_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del((((&raw mut (*(rx_pkt)).link)) as *mut list_head));
            dma_unmap_single_attrs((*(ipa3_ctx)).pdev, core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).dma_addr)) as *const u64), (((2048 as i32)) as u64), (((2 as i32)) as u32), (0 as u64));
            dev_kfree_skb_any(core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).skb)) as *const *mut sk_buff));
            kmem_cache_free((*(ipa3_ctx)).rx_pkt_wrapper_cache, ((rx_pkt) as *mut core::ffi::c_void));
            { let __lp = ((&raw mut ((*(ipa3_ctx)).wc_memb).wlan_comm_free_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            { let __lp = ((&raw mut ((*(ipa3_ctx)).wc_memb).wlan_comm_total_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        }
    }
    ((*(ipa3_ctx)).wc_memb).total_tx_pkts_freed = (0 as u32);
    if ((((*(ipa3_ctx)).wc_memb).wlan_comm_free_cnt) != ((0 as u32))) {
        { {
}
_printk(((b"\x013ipa %s:%d wlan comm buff free cnt: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_cleanup_wlan_rx_common_cache\0".as_ptr()) as *const u8), (3338 as i32), ((*(ipa3_ctx)).wc_memb).wlan_comm_free_cnt) };
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d wlan comm buff free cnt: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_cleanup_wlan_rx_common_cache\0".as_ptr()) as *const u8), (3338 as i32), ((*(ipa3_ctx)).wc_memb).wlan_comm_free_cnt);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d wlan comm buff free cnt: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_cleanup_wlan_rx_common_cache\0".as_ptr()) as *const u8), (3338 as i32), ((*(ipa3_ctx)).wc_memb).wlan_comm_free_cnt);
                }
            }
        }
    }
    if ((((*(ipa3_ctx)).wc_memb).wlan_comm_total_cnt) != ((0 as u32))) {
        { {
}
_printk(((b"\x013ipa %s:%d wlan comm buff total cnt: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_cleanup_wlan_rx_common_cache\0".as_ptr()) as *const u8), (3342 as i32), ((*(ipa3_ctx)).wc_memb).wlan_comm_total_cnt) };
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d wlan comm buff total cnt: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_cleanup_wlan_rx_common_cache\0".as_ptr()) as *const u8), (3342 as i32), ((*(ipa3_ctx)).wc_memb).wlan_comm_total_cnt);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d wlan comm buff total cnt: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_cleanup_wlan_rx_common_cache\0".as_ptr()) as *const u8), (3342 as i32), ((*(ipa3_ctx)).wc_memb).wlan_comm_total_cnt);
                }
            }
        }
    }
    spin_unlock_bh((((&raw mut ((*(ipa3_ctx)).wc_memb).wlan_spinlock)) as *mut spinlock));
}

// source line 3348
unsafe extern "C" fn ipa3_alloc_wlan_rx_common_cache(mut size: u32) {
    let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut rx_pkt: *mut ipa3_rx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rx_pkt_wrapper);
    let mut rx_len_cached: i32 = 0 as i32;
    let mut flag: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_fail_kmem_cache_alloc: {
        '__lbl_fail_skb_alloc: {
            '__lbl_fail_dma_mapping: {
                rx_len_cached = (0 as i32);
                flag = (10240 as u32);
                rx_len_cached = ((((*(ipa3_ctx)).wc_memb).wlan_comm_total_cnt) as i32);
                '__kf_loop_1: while ((((rx_len_cached) as u32)) < (size)) {
                    rx_pkt = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmem_cache_alloc_noprof((*(ipa3_ctx)).rx_pkt_wrapper_cache, ((flag) | ((((256 as u64)) as u32))));
    {
    }
} else {
    _res = kmem_cache_alloc_noprof((*(ipa3_ctx)).rx_pkt_wrapper_cache, ((flag) | ((((256 as u64)) as u32))));
}
_res } }) as *mut ipa3_rx_pkt_wrapper);
                    if (!(!(rx_pkt).is_null())) {
                        break '__lbl_fail_kmem_cache_alloc;
                    }
                    INIT_LIST_HEAD((((&raw mut (*(rx_pkt)).link)) as *mut list_head));
                    {
                        {
                            __init_work((((&raw mut (*(rx_pkt)).work)) as *mut work_struct), (0 as i32));
                            (*((((&raw mut (*(rx_pkt)).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(rx_pkt)).work)) as *mut work_struct))).entry)) as *mut list_head));
                            (*((((&raw mut (*(rx_pkt)).work)) as *mut work_struct))).func = Some(ipa3_wq_rx_avail);
                        }
                    }
                    core::ptr::write_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).skb)) as *mut *mut sk_buff, ipa3_get_skb_ipa_rx((((2048 as i32)) as u32), flag));
                    if ((core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).skb)) as *const *mut sk_buff)) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff))) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d failed to alloc skb\n\0".as_ptr()) as *const u8), ((b"ipa3_alloc_wlan_rx_common_cache\0".as_ptr()) as *const u8), (3369 as i32)) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to alloc skb\n\0".as_ptr()) as *const u8), ((b"ipa3_alloc_wlan_rx_common_cache\0".as_ptr()) as *const u8), (3369 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to alloc skb\n\0".as_ptr()) as *const u8), ((b"ipa3_alloc_wlan_rx_common_cache\0".as_ptr()) as *const u8), (3369 as i32));
                                    }
                                }
                            }
                        }
                        break '__lbl_fail_skb_alloc;
                    }
                    ptr = skb_put(core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).skb)) as *const *mut sk_buff), (((2048 as i32)) as u32));
                    core::ptr::write_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).dma_addr)) as *mut u64, dma_map_single_attrs((*(ipa3_ctx)).pdev, ptr, (((2048 as i32)) as u64), (((2 as i32)) as u32), (0 as u64)));
                    if (dma_mapping_error((*(ipa3_ctx)).pdev, core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).dma_addr)) as *const u64))) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d dma_map_single failure %pK for %pK\n\0".as_ptr()) as *const u8), ((b"ipa3_alloc_wlan_rx_common_cache\0".as_ptr()) as *const u8), (3377 as i32), ((core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).dma_addr)) as *const u64)) as *mut core::ffi::c_void), ptr) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d dma_map_single failure %pK for %pK\n\0".as_ptr()) as *const u8), ((b"ipa3_alloc_wlan_rx_common_cache\0".as_ptr()) as *const u8), (3377 as i32), ((core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).dma_addr)) as *const u64)) as *mut core::ffi::c_void), ptr);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d dma_map_single failure %pK for %pK\n\0".as_ptr()) as *const u8), ((b"ipa3_alloc_wlan_rx_common_cache\0".as_ptr()) as *const u8), (3377 as i32), ((core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).dma_addr)) as *const u64)) as *mut core::ffi::c_void), ptr);
                                    }
                                }
                            }
                        }
                        break '__lbl_fail_dma_mapping;
                    }
                    spin_lock_bh((((&raw mut ((*(ipa3_ctx)).wc_memb).wlan_spinlock)) as *mut spinlock));
                    list_add_tail((((&raw mut (*(rx_pkt)).link)) as *mut list_head), (((&raw mut ((*(ipa3_ctx)).wc_memb).wlan_comm_desc_list)) as *mut list_head));
                    rx_len_cached = (({ let __lp = ((&raw mut ((*(ipa3_ctx)).wc_memb).wlan_comm_total_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv }) as i32);
                    { let __lp = ((&raw mut ((*(ipa3_ctx)).wc_memb).wlan_comm_free_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    spin_unlock_bh((((&raw mut ((*(ipa3_ctx)).wc_memb).wlan_spinlock)) as *mut spinlock));
                }
                return;
            } // label: fail_dma_mapping
            dev_kfree_skb_any(core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).skb)) as *const *mut sk_buff));
        } // label: fail_skb_alloc
        kmem_cache_free((*(ipa3_ctx)).rx_pkt_wrapper_cache, ((rx_pkt) as *mut core::ffi::c_void));
    } // label: fail_kmem_cache_alloc
    return;
}

// source line 3414
unsafe extern "C" fn ipa3_first_replenish_rx_cache(mut sys: *mut ipa3_sys_context) {
    let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut rx_pkt: *mut ipa3_rx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rx_pkt_wrapper);
    let mut ret: i32 = 0 as i32;
    let mut idx: i32 = 0 as i32;
    let mut rx_len_cached: i32 = 0 as i32;
    let mut gsi_xfer_elem_array: [gsi_xfer_elem; 36] = core::mem::zeroed::<[gsi_xfer_elem; 36]>();
    let mut flag: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut __ret_warn_on__1: i32 = 0 as i32;
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_done: {
        '__lbl_fail_kmem_cache_alloc: {
            '__lbl_fail_skb_alloc: {
                '__lbl_fail_dma_mapping: {
                    idx = (0 as i32);
                    rx_len_cached = (0 as i32);
                    flag = (10240 as u32);
                    rx_len_cached = (((*(sys)).len) as i32);
                    if (((((*(sys)).rx_pool_sz).wrapping_sub((*(sys)).len))) < ((((20 as i32)) as u32))) {
                        return;
                    }
                    '__kf_loop_1: while ((((rx_len_cached) as u32)) < ((*(sys)).rx_pool_sz)) {
                        rx_pkt = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmem_cache_alloc_noprof((*(ipa3_ctx)).rx_pkt_wrapper_cache, ((flag) | ((((256 as u64)) as u32))));
    {
    }
} else {
    _res = kmem_cache_alloc_noprof((*(ipa3_ctx)).rx_pkt_wrapper_cache, ((flag) | ((((256 as u64)) as u32))));
}
_res } }) as *mut ipa3_rx_pkt_wrapper);
                        if (!(!(rx_pkt).is_null())) {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d failed to alloc cache\n\0".as_ptr()) as *const u8), ((b"ipa3_first_replenish_rx_cache\0".as_ptr()) as *const u8), (3434 as i32)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to alloc cache\n\0".as_ptr()) as *const u8), ((b"ipa3_first_replenish_rx_cache\0".as_ptr()) as *const u8), (3434 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to alloc cache\n\0".as_ptr()) as *const u8), ((b"ipa3_first_replenish_rx_cache\0".as_ptr()) as *const u8), (3434 as i32));
                                        }
                                    }
                                }
                            }
                            break '__lbl_fail_kmem_cache_alloc;
                        }
                        {
                            {
                                __init_work((((&raw mut (*(rx_pkt)).work)) as *mut work_struct), (0 as i32));
                                (*((((&raw mut (*(rx_pkt)).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(rx_pkt)).work)) as *mut work_struct))).entry)) as *mut list_head));
                                (*((((&raw mut (*(rx_pkt)).work)) as *mut work_struct))).func = Some(ipa3_wq_rx_avail);
                            }
                        }
                        (*(rx_pkt)).sys = sys;
                        core::ptr::write_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).skb)) as *mut *mut sk_buff, (((*(sys)).get_skb).unwrap_unchecked())((*(sys)).rx_buff_sz, flag));
                        if ((core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).skb)) as *const *mut sk_buff)) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff))) {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d failed to alloc skb\n\0".as_ptr()) as *const u8), ((b"ipa3_first_replenish_rx_cache\0".as_ptr()) as *const u8), (3443 as i32)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to alloc skb\n\0".as_ptr()) as *const u8), ((b"ipa3_first_replenish_rx_cache\0".as_ptr()) as *const u8), (3443 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to alloc skb\n\0".as_ptr()) as *const u8), ((b"ipa3_first_replenish_rx_cache\0".as_ptr()) as *const u8), (3443 as i32));
                                        }
                                    }
                                }
                            }
                            break '__lbl_fail_skb_alloc;
                        }
                        ptr = skb_put(core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).skb)) as *const *mut sk_buff), (*(sys)).rx_buff_sz);
                        core::ptr::write_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).dma_addr)) as *mut u64, dma_map_single_attrs((*(ipa3_ctx)).pdev, ptr, (((*(sys)).rx_buff_sz) as u64), (((2 as i32)) as u32), (0 as u64)));
                        if (dma_mapping_error((*(ipa3_ctx)).pdev, core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).dma_addr)) as *const u64))) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d dma_map_single failure %pK for %pK\n\0".as_ptr()) as *const u8), ((b"ipa3_first_replenish_rx_cache\0".as_ptr()) as *const u8), (3452 as i32), ((core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).dma_addr)) as *const u64)) as *mut core::ffi::c_void), ptr) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d dma_map_single failure %pK for %pK\n\0".as_ptr()) as *const u8), ((b"ipa3_first_replenish_rx_cache\0".as_ptr()) as *const u8), (3452 as i32), ((core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).dma_addr)) as *const u64)) as *mut core::ffi::c_void), ptr);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d dma_map_single failure %pK for %pK\n\0".as_ptr()) as *const u8), ((b"ipa3_first_replenish_rx_cache\0".as_ptr()) as *const u8), (3452 as i32), ((core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).dma_addr)) as *const u64)) as *mut core::ffi::c_void), ptr);
                                        }
                                    }
                                }
                            }
                            break '__lbl_fail_dma_mapping;
                        }
                        ((*((((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem)).wrapping_offset((idx) as isize))).addr = core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).dma_addr)) as *const u64);
                        ((*((((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem)).wrapping_offset((idx) as isize))).len = (((*(sys)).rx_buff_sz) as u16);
                        ((*((((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem)).wrapping_offset((idx) as isize))).flags = (((512 as i32)) as u16);
                        { let __lp = ((&raw mut ((*((((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem)).wrapping_offset((idx) as isize))).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((256 as i32)) as u16))); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*((((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem)).wrapping_offset((idx) as isize))).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((1024 as i32)) as u16))); *__lp = __nv; __nv };
                        ((*((((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem)).wrapping_offset((idx) as isize))).r#type = (0 as u32);
                        ((*((((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem)).wrapping_offset((idx) as isize))).xfer_user_data = ((rx_pkt) as *mut core::ffi::c_void);
                        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
                        { let __old = rx_len_cached; let __nv = (__old).wrapping_add(1); rx_len_cached = __nv; __old };
                        if ((idx) == ((36 as i32))) {
                            ret = gsi_queue_xfer((*((*(sys)).ep)).gsi_chan_hdl, ((idx) as u16), (((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem), ((0 as i32)) != 0);
                            if ((ret) != ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d failed to provide buffer: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_first_replenish_rx_cache\0".as_ptr()) as *const u8), (3474 as i32), ret) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to provide buffer: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_first_replenish_rx_cache\0".as_ptr()) as *const u8), (3474 as i32), ret);
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to provide buffer: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_first_replenish_rx_cache\0".as_ptr()) as *const u8), (3474 as i32), ret);
                                            }
                                        }
                                    }
                                }
                                { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_dp_34();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                                break '__kf_loop_1;
                            }
                            idx = (0 as i32);
                        }
                    }
                    break '__lbl_done;
                } // label: fail_dma_mapping
                (((*(sys)).free_skb).unwrap_unchecked())(core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).skb)) as *const *mut sk_buff));
            } // label: fail_skb_alloc
            kmem_cache_free((*(ipa3_ctx)).rx_pkt_wrapper_cache, ((rx_pkt) as *mut core::ffi::c_void));
        } // label: fail_kmem_cache_alloc
        if ((rx_len_cached) < ((20 as i32))) {
            queue_delayed_work((*(sys)).wq, (((&raw mut (*(sys)).replenish_rx_work)) as *mut delayed_work), msecs_to_jiffies((((1 as i32)) as u32)));
            return;
        }
    } // label: done
    ret = gsi_queue_xfer((*((*(sys)).ep)).gsi_chan_hdl, ((idx) as u16), (((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem), ((1 as i32)) != 0);
    if ((ret) == ((0 as i32))) {
        (*(sys)).len = ((rx_len_cached) as u32);
    } else {
        {
            { {
}
_printk(((b"\x013ipa %s:%d failed to provide buffer: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_first_replenish_rx_cache\0".as_ptr()) as *const u8), (3502 as i32), ret) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to provide buffer: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_first_replenish_rx_cache\0".as_ptr()) as *const u8), (3502 as i32), ret);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to provide buffer: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_first_replenish_rx_cache\0".as_ptr()) as *const u8), (3502 as i32), ret);
                    }
                }
            }
        }
        { let mut __ret_warn_on__1: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__1) != 0) {
    __kabi_asm_ipam_ipa_dp_35();
}
((core::hint::unlikely((__ret_warn_on__1) != 0)) as i64) };
    }
}

// source line 3520
unsafe extern "C" fn ipa3_replenish_rx_cache(mut sys: *mut ipa3_sys_context) {
    let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut rx_pkt: *mut ipa3_rx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rx_pkt_wrapper);
    let mut ret: i32 = 0 as i32;
    let mut idx: i32 = 0 as i32;
    let mut rx_len_cached: i32 = 0 as i32;
    let mut gsi_xfer_elem_array: [gsi_xfer_elem; 36] = core::mem::zeroed::<[gsi_xfer_elem; 36]>();
    let mut flag: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut __ret_warn_on__1: i32 = 0 as i32;
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_done: {
        '__lbl_fail_kmem_cache_alloc: {
            '__lbl_fail_skb_alloc: {
                '__lbl_fail_dma_mapping: {
                    idx = (0 as i32);
                    rx_len_cached = (0 as i32);
                    flag = (10240 as u32);
                    rx_len_cached = (((*(sys)).len) as i32);
                    if (((((*(sys)).rx_pool_sz).wrapping_sub((*(sys)).len))) < ((((20 as i32)) as u32))) {
                        return;
                    }
                    '__kf_loop_1: while ((((rx_len_cached) as u32)) < ((*(sys)).rx_pool_sz)) {
                        rx_pkt = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmem_cache_alloc_noprof((*(ipa3_ctx)).rx_pkt_wrapper_cache, ((flag) | ((((256 as u64)) as u32))));
    {
    }
} else {
    _res = kmem_cache_alloc_noprof((*(ipa3_ctx)).rx_pkt_wrapper_cache, ((flag) | ((((256 as u64)) as u32))));
}
_res } }) as *mut ipa3_rx_pkt_wrapper);
                        if (!(!(rx_pkt).is_null())) {
                            break '__lbl_fail_kmem_cache_alloc;
                        }
                        {
                            {
                                __init_work((((&raw mut (*(rx_pkt)).work)) as *mut work_struct), (0 as i32));
                                (*((((&raw mut (*(rx_pkt)).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(rx_pkt)).work)) as *mut work_struct))).entry)) as *mut list_head));
                                (*((((&raw mut (*(rx_pkt)).work)) as *mut work_struct))).func = Some(ipa3_wq_rx_avail);
                            }
                        }
                        (*(rx_pkt)).sys = sys;
                        core::ptr::write_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).skb)) as *mut *mut sk_buff, (((*(sys)).get_skb).unwrap_unchecked())((*(sys)).rx_buff_sz, flag));
                        if ((core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).skb)) as *const *mut sk_buff)) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff))) {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d failed to alloc skb\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_rx_cache\0".as_ptr()) as *const u8), (3548 as i32)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to alloc skb\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_rx_cache\0".as_ptr()) as *const u8), (3548 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to alloc skb\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_rx_cache\0".as_ptr()) as *const u8), (3548 as i32));
                                        }
                                    }
                                }
                            }
                            break '__lbl_fail_skb_alloc;
                        }
                        ptr = skb_put(core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).skb)) as *const *mut sk_buff), (*(sys)).rx_buff_sz);
                        core::ptr::write_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).dma_addr)) as *mut u64, dma_map_single_attrs((*(ipa3_ctx)).pdev, ptr, (((*(sys)).rx_buff_sz) as u64), (((2 as i32)) as u32), (0 as u64)));
                        if (dma_mapping_error((*(ipa3_ctx)).pdev, core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).dma_addr)) as *const u64))) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d dma_map_single failure %pK for %pK\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_rx_cache\0".as_ptr()) as *const u8), (3557 as i32), ((core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).dma_addr)) as *const u64)) as *mut core::ffi::c_void), ptr) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d dma_map_single failure %pK for %pK\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_rx_cache\0".as_ptr()) as *const u8), (3557 as i32), ((core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).dma_addr)) as *const u64)) as *mut core::ffi::c_void), ptr);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d dma_map_single failure %pK for %pK\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_rx_cache\0".as_ptr()) as *const u8), (3557 as i32), ((core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).dma_addr)) as *const u64)) as *mut core::ffi::c_void), ptr);
                                        }
                                    }
                                }
                            }
                            break '__lbl_fail_dma_mapping;
                        }
                        ((*((((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem)).wrapping_offset((idx) as isize))).addr = core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).dma_addr)) as *const u64);
                        ((*((((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem)).wrapping_offset((idx) as isize))).len = (((*(sys)).rx_buff_sz) as u16);
                        ((*((((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem)).wrapping_offset((idx) as isize))).flags = (((512 as i32)) as u16);
                        { let __lp = ((&raw mut ((*((((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem)).wrapping_offset((idx) as isize))).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((256 as i32)) as u16))); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*((((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem)).wrapping_offset((idx) as isize))).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((1024 as i32)) as u16))); *__lp = __nv; __nv };
                        ((*((((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem)).wrapping_offset((idx) as isize))).r#type = (0 as u32);
                        ((*((((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem)).wrapping_offset((idx) as isize))).xfer_user_data = ((rx_pkt) as *mut core::ffi::c_void);
                        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
                        { let __old = rx_len_cached; let __nv = (__old).wrapping_add(1); rx_len_cached = __nv; __old };
                        if ((idx) == ((36 as i32))) {
                            ret = gsi_queue_xfer((*((*(sys)).ep)).gsi_chan_hdl, ((idx) as u16), (((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem), ((0 as i32)) != 0);
                            if ((ret) != ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d failed to provide buffer: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_rx_cache\0".as_ptr()) as *const u8), (3579 as i32), ret) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to provide buffer: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_rx_cache\0".as_ptr()) as *const u8), (3579 as i32), ret);
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to provide buffer: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_rx_cache\0".as_ptr()) as *const u8), (3579 as i32), ret);
                                            }
                                        }
                                    }
                                }
                                { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_dp_36();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                                break '__kf_loop_1;
                            }
                            idx = (0 as i32);
                        }
                    }
                    break '__lbl_done;
                } // label: fail_dma_mapping
                (((*(sys)).free_skb).unwrap_unchecked())(core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).skb)) as *const *mut sk_buff));
            } // label: fail_skb_alloc
            kmem_cache_free((*(ipa3_ctx)).rx_pkt_wrapper_cache, ((rx_pkt) as *mut core::ffi::c_void));
        } // label: fail_kmem_cache_alloc
        if ((rx_len_cached) == ((0 as i32))) {
            queue_delayed_work((*(sys)).wq, (((&raw mut (*(sys)).replenish_rx_work)) as *mut delayed_work), msecs_to_jiffies((((1 as i32)) as u32)));
            return;
        }
    } // label: done
    ret = gsi_queue_xfer((*((*(sys)).ep)).gsi_chan_hdl, ((idx) as u16), (((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem), ((1 as i32)) != 0);
    if ((ret) == ((0 as i32))) {
        (*(sys)).len = ((rx_len_cached) as u32);
    } else {
        {
            { {
}
_printk(((b"\x013ipa %s:%d failed to provide buffer: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_rx_cache\0".as_ptr()) as *const u8), (3606 as i32), ret) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to provide buffer: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_rx_cache\0".as_ptr()) as *const u8), (3606 as i32), ret);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to provide buffer: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_rx_cache\0".as_ptr()) as *const u8), (3606 as i32), ret);
                    }
                }
            }
        }
        { let mut __ret_warn_on__1: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__1) != 0) {
    __kabi_asm_ipam_ipa_dp_37();
}
((core::hint::unlikely((__ret_warn_on__1) != 0)) as i64) };
    }
}

// source line 3611
unsafe extern "C" fn ipa3_replenish_rx_cache_recycle(mut sys: *mut ipa3_sys_context) {
    let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut rx_pkt: *mut ipa3_rx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rx_pkt_wrapper);
    let mut ret: i32 = 0 as i32;
    let mut idx: i32 = 0 as i32;
    let mut rx_len_cached: i32 = 0 as i32;
    let mut gsi_xfer_elem_array: [gsi_xfer_elem; 36] = core::mem::zeroed::<[gsi_xfer_elem; 36]>();
    let mut flag: u32 = 0 as u32;
    let mut stats_i: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut __ret_warn_on__1: i32 = 0 as i32;
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_done: {
        '__lbl_fail_kmem_cache_alloc: {
            '__lbl_fail_dma_mapping: {
                idx = (0 as i32);
                rx_len_cached = (0 as i32);
                flag = (10240 as u32);
                stats_i = (((if (((*((*(sys)).ep)).client) == ((((127 as i32)) as u32))) { (0 as i32) } else { (if (((*((*(sys)).ep)).client) == ((((33 as i32)) as u32))) { (1 as i32) } else { (2 as i32) }) })) as u32);
                if (((((*(sys)).rx_pool_sz).wrapping_sub((*(sys)).len))) < ((((20 as i32)) as u32))) {
                    return;
                }
                rx_len_cached = (((*(sys)).len) as i32);
                '__kf_loop_1: while ((((rx_len_cached) as u32)) < ((*(sys)).rx_pool_sz)) {
                    if (list_empty((((((&raw mut (*(sys)).rcycl_list)) as *mut list_head)) as *const list_head))) != 0 {
                        rx_pkt = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmem_cache_alloc_noprof((*(ipa3_ctx)).rx_pkt_wrapper_cache, ((flag) | ((((256 as u64)) as u32))));
    {
    }
} else {
    _res = kmem_cache_alloc_noprof((*(ipa3_ctx)).rx_pkt_wrapper_cache, ((flag) | ((((256 as u64)) as u32))));
}
_res } }) as *mut ipa3_rx_pkt_wrapper);
                        if (!(!(rx_pkt).is_null())) {
                            break '__lbl_fail_kmem_cache_alloc;
                        }
                        {
                            {
                                __init_work((((&raw mut (*(rx_pkt)).work)) as *mut work_struct), (0 as i32));
                                (*((((&raw mut (*(rx_pkt)).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(rx_pkt)).work)) as *mut work_struct))).entry)) as *mut list_head));
                                (*((((&raw mut (*(rx_pkt)).work)) as *mut work_struct))).func = Some(ipa3_wq_rx_avail);
                            }
                        }
                        (*(rx_pkt)).sys = sys;
                        core::ptr::write_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).skb)) as *mut *mut sk_buff, (((*(sys)).get_skb).unwrap_unchecked())((*(sys)).rx_buff_sz, flag));
                        if ((core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).skb)) as *const *mut sk_buff)) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff))) {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d failed to alloc skb\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_rx_cache_recycle\0".as_ptr()) as *const u8), (3642 as i32)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to alloc skb\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_rx_cache_recycle\0".as_ptr()) as *const u8), (3642 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to alloc skb\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_rx_cache_recycle\0".as_ptr()) as *const u8), (3642 as i32));
                                        }
                                    }
                                }
                            }
                            kmem_cache_free((*(ipa3_ctx)).rx_pkt_wrapper_cache, ((rx_pkt) as *mut core::ffi::c_void));
                            break '__lbl_fail_kmem_cache_alloc;
                        }
                        { let __lp = ((&raw mut ((*((((&raw mut ((*(ipa3_ctx)).stats).cache_recycle_stats)) as *mut ipa3_cache_recycle_stats)).wrapping_offset((stats_i) as isize))).pkt_allocd)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    } else {
                        spin_lock_bh((((&raw mut (*(sys)).spinlock)) as *mut spinlock));
                        rx_pkt = { {
}
((((((((*((((&raw mut (*(sys)).rcycl_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rx_pkt_wrapper) };
                        list_del_init((((&raw mut (*(rx_pkt)).link)) as *mut list_head));
                        spin_unlock_bh((((&raw mut (*(sys)).spinlock)) as *mut spinlock));
                        { let __lp = ((&raw mut ((*((((&raw mut ((*(ipa3_ctx)).stats).cache_recycle_stats)) as *mut ipa3_cache_recycle_stats)).wrapping_offset((stats_i) as isize))).pkt_found)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    }
                    ptr = skb_put(core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).skb)) as *const *mut sk_buff), (*(sys)).rx_buff_sz);
                    core::ptr::write_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).dma_addr)) as *mut u64, dma_map_single_attrs((*(ipa3_ctx)).pdev, ptr, (((*(sys)).rx_buff_sz) as u64), (((2 as i32)) as u32), (0 as u64)));
                    if (dma_mapping_error((*(ipa3_ctx)).pdev, core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).dma_addr)) as *const u64))) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d dma_map_single failure %pK for %pK\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_rx_cache_recycle\0".as_ptr()) as *const u8), (3665 as i32), ((core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).dma_addr)) as *const u64)) as *mut core::ffi::c_void), ptr) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d dma_map_single failure %pK for %pK\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_rx_cache_recycle\0".as_ptr()) as *const u8), (3665 as i32), ((core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).dma_addr)) as *const u64)) as *mut core::ffi::c_void), ptr);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d dma_map_single failure %pK for %pK\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_rx_cache_recycle\0".as_ptr()) as *const u8), (3665 as i32), ((core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).dma_addr)) as *const u64)) as *mut core::ffi::c_void), ptr);
                                    }
                                }
                            }
                        }
                        break '__lbl_fail_dma_mapping;
                    }
                    ((*((((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem)).wrapping_offset((idx) as isize))).addr = core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).dma_addr)) as *const u64);
                    ((*((((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem)).wrapping_offset((idx) as isize))).len = (((*(sys)).rx_buff_sz) as u16);
                    ((*((((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem)).wrapping_offset((idx) as isize))).flags = (((512 as i32)) as u16);
                    { let __lp = ((&raw mut ((*((((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem)).wrapping_offset((idx) as isize))).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((256 as i32)) as u16))); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*((((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem)).wrapping_offset((idx) as isize))).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((1024 as i32)) as u16))); *__lp = __nv; __nv };
                    ((*((((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem)).wrapping_offset((idx) as isize))).r#type = (0 as u32);
                    ((*((((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem)).wrapping_offset((idx) as isize))).xfer_user_data = ((rx_pkt) as *mut core::ffi::c_void);
                    { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
                    { let __old = rx_len_cached; let __nv = (__old).wrapping_add(1); rx_len_cached = __nv; __old };
                    { let __lp = ((&raw mut ((*((((&raw mut ((*(ipa3_ctx)).stats).cache_recycle_stats)) as *mut ipa3_cache_recycle_stats)).wrapping_offset((stats_i) as isize))).tot_pkt_replenished)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    if ((idx) == ((36 as i32))) {
                        ret = gsi_queue_xfer((*((*(sys)).ep)).gsi_chan_hdl, ((idx) as u16), (((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem), ((0 as i32)) != 0);
                        if ((ret) != ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d failed to provide buffer: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_rx_cache_recycle\0".as_ptr()) as *const u8), (3688 as i32), ret) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to provide buffer: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_rx_cache_recycle\0".as_ptr()) as *const u8), (3688 as i32), ret);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to provide buffer: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_rx_cache_recycle\0".as_ptr()) as *const u8), (3688 as i32), ret);
                                        }
                                    }
                                }
                            }
                            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_dp_38();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                            break '__kf_loop_1;
                        }
                        idx = (0 as i32);
                    }
                }
                break '__lbl_done;
            } // label: fail_dma_mapping
            spin_lock_bh((((&raw mut (*(sys)).spinlock)) as *mut spinlock));
            ipa3_skb_recycle(core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).skb)) as *const *mut sk_buff));
            list_add_tail((((&raw mut (*(rx_pkt)).link)) as *mut list_head), (((&raw mut (*(sys)).rcycl_list)) as *mut list_head));
            spin_unlock_bh((((&raw mut (*(sys)).spinlock)) as *mut spinlock));
        } // label: fail_kmem_cache_alloc
        if ((rx_len_cached) == ((0 as i32))) {
            queue_delayed_work((*(sys)).wq, (((&raw mut (*(sys)).replenish_rx_work)) as *mut delayed_work), msecs_to_jiffies((((1 as i32)) as u32)));
            return;
        }
    } // label: done
    ret = gsi_queue_xfer((*((*(sys)).ep)).gsi_chan_hdl, ((idx) as u16), (((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem), ((1 as i32)) != 0);
    if ((ret) == ((0 as i32))) {
        (*(sys)).len = ((rx_len_cached) as u32);
    } else {
        {
            { {
}
_printk(((b"\x013ipa %s:%d failed to provide buffer: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_rx_cache_recycle\0".as_ptr()) as *const u8), (3716 as i32), ret) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to provide buffer: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_rx_cache_recycle\0".as_ptr()) as *const u8), (3716 as i32), ret);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to provide buffer: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_replenish_rx_cache_recycle\0".as_ptr()) as *const u8), (3716 as i32), ret);
                    }
                }
            }
        }
        { let mut __ret_warn_on__1: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__1) != 0) {
    __kabi_asm_ipam_ipa_dp_39();
}
((core::hint::unlikely((__ret_warn_on__1) != 0)) as i64) };
    }
}

// source line 3721
unsafe extern "C" fn ipa3_fast_replenish_rx_cache(mut sys: *mut ipa3_sys_context) {
    let mut rx_pkt: *mut ipa3_rx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rx_pkt_wrapper);
    let mut ret: i32 = 0 as i32;
    let mut rx_len_cached: i32 = (0 as i32);
    let mut gsi_xfer_elem_array: [gsi_xfer_elem; 36] = core::mem::zeroed::<[gsi_xfer_elem; 36]>();
    let mut curr: u32 = 0 as u32;
    let mut idx: i32 = (0 as i32);
    if (((((*(sys)).rx_pool_sz).wrapping_sub((*(sys)).len))) < ((((20 as i32)) as u32))) {
        return;
    }
    spin_lock_bh((((&raw mut (*(sys)).spinlock)) as *mut spinlock));
    rx_len_cached = (((*(sys)).len) as i32);
    curr = ((atomic_read((((((&raw mut (*((*(sys)).repl)).head_idx)) as *mut atomic_t)) as *const atomic_t))) as u32);
    '__kf_loop_1: while ((((rx_len_cached) as u32)) < ((*(sys)).rx_pool_sz)) {
        if ((curr) == (((atomic_read((((((&raw mut (*((*(sys)).repl)).tail_idx)) as *mut atomic_t)) as *const atomic_t))) as u32))) {
            break '__kf_loop_1;
        }
        rx_pkt = (*((*((*(sys)).repl)).cache).wrapping_offset((curr) as isize));
        ((*((((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem)).wrapping_offset((idx) as isize))).addr = core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).dma_addr)) as *const u64);
        ((*((((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem)).wrapping_offset((idx) as isize))).len = (((*(sys)).rx_buff_sz) as u16);
        ((*((((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem)).wrapping_offset((idx) as isize))).flags = (((512 as i32)) as u16);
        { let __lp = ((&raw mut ((*((((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem)).wrapping_offset((idx) as isize))).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((256 as i32)) as u16))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*((((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem)).wrapping_offset((idx) as isize))).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((1024 as i32)) as u16))); *__lp = __nv; __nv };
        ((*((((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem)).wrapping_offset((idx) as isize))).r#type = (0 as u32);
        ((*((((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem)).wrapping_offset((idx) as isize))).xfer_user_data = ((rx_pkt) as *mut core::ffi::c_void);
        { let __old = rx_len_cached; let __nv = (__old).wrapping_add(1); rx_len_cached = __nv; __old };
        curr = (if (({ let __old = curr; let __nv = (__old).wrapping_add(1); curr = __nv; __nv }) == ((*((*(sys)).repl)).capacity)) { (0 as u32) } else { curr });
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        if ((idx) == ((36 as i32))) {
            ret = gsi_queue_xfer((*((*(sys)).ep)).gsi_chan_hdl, ((idx) as u16), (((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem), ((0 as i32)) != 0);
            if ((ret) != ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed to provide buffer: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_fast_replenish_rx_cache\0".as_ptr()) as *const u8), (3761 as i32), ret) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to provide buffer: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_fast_replenish_rx_cache\0".as_ptr()) as *const u8), (3761 as i32), ret);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to provide buffer: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_fast_replenish_rx_cache\0".as_ptr()) as *const u8), (3761 as i32), ret);
                            }
                        }
                    }
                }
                { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_dp_40();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                break '__kf_loop_1;
            }
            idx = (0 as i32);
        }
    }
    ret = gsi_queue_xfer((*((*(sys)).ep)).gsi_chan_hdl, ((idx) as u16), (((&raw mut (gsi_xfer_elem_array))) as *mut gsi_xfer_elem), ((1 as i32)) != 0);
    if ((ret) == ((0 as i32))) {
        {
            {
            }
            core::arch::asm!("dsb sy", options(nostack));
        }
        atomic_set((((&raw mut (*((*(sys)).repl)).head_idx)) as *mut atomic_t), ((curr) as i32));
        (*(sys)).len = ((rx_len_cached) as u32);
    } else {
        {
            { {
}
_printk(((b"\x013ipa %s:%d failed to provide buffer: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_fast_replenish_rx_cache\0".as_ptr()) as *const u8), (3778 as i32), ret) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to provide buffer: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_fast_replenish_rx_cache\0".as_ptr()) as *const u8), (3778 as i32), ret);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to provide buffer: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_fast_replenish_rx_cache\0".as_ptr()) as *const u8), (3778 as i32), ret);
                    }
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_dp_41();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    }
    spin_unlock_bh((((&raw mut (*(sys)).spinlock)) as *mut spinlock));
    __trigger_repl_work(sys);
    if ((rx_len_cached) <= ((32 as i32))) {
        if (((((*((*(sys)).ep)).client) == ((((35 as i32)) as u32)))) || ((((*((*(sys)).ep)).client) == ((((95 as i32)) as u32))))) {
            { let __lp = ((&raw mut ((*(ipa3_ctx)).stats).wan_rx_empty)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
        } else {
            if (((((*((*(sys)).ep)).client) == ((((33 as i32)) as u32)))) || ((((*((*(sys)).ep)).client) == ((((127 as i32)) as u32))))) {
                { let __lp = ((&raw mut ((*(ipa3_ctx)).stats).lan_rx_empty)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
            } else {
                if (((*((*(sys)).ep)).client) == ((((105 as i32)) as u32))) {
                    { let __lp = ((&raw mut ((*(ipa3_ctx)).stats).low_lat_rx_empty)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                } else {
                    if (((*((*(sys)).ep)).client) == ((((121 as i32)) as u32))) {
                        { let __lp = ((&raw mut ((*(ipa3_ctx)).stats).rmnet_ll_rx_empty)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                    } else {
                        (0 as i32);
                    }
                }
            }
        }
        queue_delayed_work((*(sys)).wq, (((&raw mut (*(sys)).replenish_rx_work)) as *mut delayed_work), msecs_to_jiffies((((1 as i32)) as u32)));
    }
}

// source line 3802
unsafe extern "C" fn ipa3_replenish_rx_work_func(mut work: *mut work_struct) {
    let mut dwork: *mut delayed_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut delayed_work);
    let mut sys: *mut ipa3_sys_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_sys_context);
    dwork = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut delayed_work) };
    sys = { {
}
(((((((dwork) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((208 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_sys_context) };
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (3809 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_replenish_rx_work_func\0".as_ptr()) as *const u8);
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    (((*(sys)).repl_hdlr).unwrap_unchecked())(sys);
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (3811 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_replenish_rx_work_func\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
}

// source line 3821
unsafe extern "C" fn free_rx_pkt(mut chan_user_data: *mut core::ffi::c_void, mut xfer_user_data: *mut core::ffi::c_void) {
    let mut rx_pkt: *mut ipa3_rx_pkt_wrapper = ((xfer_user_data) as *mut ipa3_rx_pkt_wrapper);
    let mut sys: *mut ipa3_sys_context = ((chan_user_data) as *mut ipa3_sys_context);
    dma_unmap_single_attrs((*(ipa3_ctx)).pdev, core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).dma_addr)) as *const u64), (((*(sys)).rx_buff_sz) as u64), (((2 as i32)) as u32), (0 as u64));
    (((*(sys)).free_skb).unwrap_unchecked())(core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).skb)) as *const *mut sk_buff));
    kmem_cache_free((*(ipa3_ctx)).rx_pkt_wrapper_cache, ((rx_pkt) as *mut core::ffi::c_void));
}

// source line 3842
unsafe extern "C" fn free_rx_page(mut chan_user_data: *mut core::ffi::c_void, mut xfer_user_data: *mut core::ffi::c_void) {
    let mut rx_pkt: *mut ipa3_rx_pkt_wrapper = ((xfer_user_data) as *mut ipa3_rx_pkt_wrapper);
    if (!(((*(rx_pkt)).page_data).is_tmp_alloc)) {
        spin_lock_bh((((&raw mut (*((*((*(rx_pkt)).sys)).common_sys)).spinlock)) as *mut spinlock));
        list_del_init((((&raw mut (*(rx_pkt)).link)) as *mut list_head));
        page_ref_dec(((*(rx_pkt)).page_data).page);
        list_add((((&raw mut (*(rx_pkt)).link)) as *mut list_head), (((&raw mut (*((*((*(rx_pkt)).sys)).page_recycle_repl)).page_repl_head)) as *mut list_head));
        spin_unlock_bh((((&raw mut (*((*((*(rx_pkt)).sys)).common_sys)).spinlock)) as *mut spinlock));
    } else {
        dma_unmap_page_attrs((*(ipa3_ctx)).pdev, ((*(rx_pkt)).page_data).dma_addr, (((*(rx_pkt)).len) as u64), (((2 as i32)) as u32), (0 as u64));
        __free_pages(((*(rx_pkt)).page_data).page, ((*(rx_pkt)).page_data).page_order);
        kmem_cache_free((*(ipa3_ctx)).rx_pkt_wrapper_cache, ((rx_pkt) as *mut core::ffi::c_void));
    }
}

// source line 3867
unsafe extern "C" fn ipa3_cleanup_rx(mut sys: *mut ipa3_sys_context) {
    let mut rx_pkt: *mut ipa3_rx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rx_pkt_wrapper);
    let mut r: *mut ipa3_rx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rx_pkt_wrapper);
    let mut head: u32 = 0 as u32;
    let mut tail: u32 = 0 as u32;
    spin_lock_bh((((&raw mut (*(sys)).spinlock)) as *mut spinlock));
    {
        { { let __v: *mut ipa3_rx_pkt_wrapper = { {
}
((((((((*((((&raw mut (*(sys)).rcycl_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rx_pkt_wrapper) }; rx_pkt = __v; __v }; { let __v: *mut ipa3_rx_pkt_wrapper = { {
}
(((((((((*(rx_pkt)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rx_pkt_wrapper) }; r = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut ipa3_rx_pkt_wrapper = r; rx_pkt = __v; __v }; { let __v: *mut ipa3_rx_pkt_wrapper = { {
}
(((((((((*(r)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rx_pkt_wrapper) }; r = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(rx_pkt)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(sys)).rcycl_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del((((&raw mut (*(rx_pkt)).link)) as *mut list_head));
            if (core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).dma_addr)) as *const u64)) != 0 {
                dma_unmap_single_attrs((*(ipa3_ctx)).pdev, core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).dma_addr)) as *const u64), (((*(sys)).rx_buff_sz) as u64), (((2 as i32)) as u32), (0 as u64));
            } else {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d DMA address already freed\n\0".as_ptr()) as *const u8), ((b"ipa3_cleanup_rx\0".as_ptr()) as *const u8), (3887 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d DMA address already freed\n\0".as_ptr()) as *const u8), ((b"ipa3_cleanup_rx\0".as_ptr()) as *const u8), (3887 as i32));
                        }
                    }
                }
            }
            (((*(sys)).free_skb).unwrap_unchecked())(core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).skb)) as *const *mut sk_buff));
            kmem_cache_free((*(ipa3_ctx)).rx_pkt_wrapper_cache, ((rx_pkt) as *mut core::ffi::c_void));
        }
    }
    spin_unlock_bh((((&raw mut (*(sys)).spinlock)) as *mut spinlock));
    if !((*(sys)).repl).is_null() {
        head = ((atomic_read((((((&raw mut (*((*(sys)).repl)).head_idx)) as *mut atomic_t)) as *const atomic_t))) as u32);
        tail = ((atomic_read((((((&raw mut (*((*(sys)).repl)).tail_idx)) as *mut atomic_t)) as *const atomic_t))) as u32);
        '__kf_loop_2: while ((head) != (tail)) {
            rx_pkt = (*((*((*(sys)).repl)).cache).wrapping_offset((head) as isize));
            if ((((match ((*(sys)).repl_hdlr) { Some(__f) => __f as usize, None => 0usize }) as u64)) != (((ipa3_replenish_rx_page_recycle as *const () as usize) as u64))) {
                dma_unmap_single_attrs((*(ipa3_ctx)).pdev, core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).dma_addr)) as *const u64), (((*(sys)).rx_buff_sz) as u64), (((2 as i32)) as u32), (0 as u64));
                (((*(sys)).free_skb).unwrap_unchecked())(core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).skb)) as *const *mut sk_buff));
            } else {
                dma_unmap_page_attrs((*(ipa3_ctx)).pdev, ((*(rx_pkt)).page_data).dma_addr, (((*(rx_pkt)).len) as u64), (((2 as i32)) as u32), (0 as u64));
                __free_pages(((*(rx_pkt)).page_data).page, ((*(rx_pkt)).page_data).page_order);
            }
            kmem_cache_free((*(ipa3_ctx)).rx_pkt_wrapper_cache, ((rx_pkt) as *mut core::ffi::c_void));
            head = { let __a: u32 = ((head).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (*((*(sys)).repl)).capacity; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
        }
        kfree((((*((*(sys)).repl)).cache) as *const core::ffi::c_void));
        kfree((((*(sys)).repl) as *const core::ffi::c_void));
        (*(sys)).repl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_repl_ctx);
        if (((((*((*(sys)).ep)).client) == ((((35 as i32)) as u32)))) || ((((*((*(sys)).ep)).client) == ((((95 as i32)) as u32))))) {
            rmnet_mem_unregister_notifier((((&raw mut (ipa3_rmnet_mem_blk))) as *mut notifier_block));
        }
    }
}

// source line 3926
unsafe extern "C" fn ipa3_skb_copy_for_client(mut skb: *mut sk_buff, mut len: i32) -> *mut sk_buff {
    let mut skb2: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    if (!((*(ipa3_ctx)).lan_rx_napi_enable)) {
        skb2 = __dev_alloc_skb(((((len).wrapping_add((256 as i32)))) as u32), (3264 as u32));
    } else {
        skb2 = __dev_alloc_skb(((((len).wrapping_add((256 as i32)))) as u32), (2080 as u32));
    }
    if core::hint::likely(!(skb2).is_null()) {
        skb_reserve(skb2, (256 as i32));
        memcpy((((*(skb2)).data) as *mut core::ffi::c_void), (((*(skb)).data) as *const core::ffi::c_void), ((len) as u64));
        (*(skb2)).len = ((len) as u32);
        skb_set_tail_pointer(skb2, len);
    }
    return skb2;
}

// source line 3948
unsafe extern "C" fn ipa3_lan_rx_pyld_hdlr(mut skb: *mut sk_buff, mut sys: *mut ipa3_sys_context) -> i32 {
    let mut status: ipahal_pkt_status = core::mem::zeroed::<ipahal_pkt_status>();
    let mut pkt_status_sz: u32 = 0 as u32;
    let mut skb2: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut pad_len_byte: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut src_pipe: i32 = 0 as i32;
    let mut used: u32 = 0 as u32;
    let mut used_align: u32 = 0 as u32;
    let mut unused: u64 = 0 as u64;
    let mut tx_pkt: *mut ipa3_tx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_tx_pkt_wrapper);
    let mut ptr: u64 = 0 as u64;
    let mut r#type: u32 = 0 as u32;
    let mut devname: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut __ret_warn_on__5: i32 = 0 as i32;
    let mut comp: *mut ipa3_tag_completion = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_tag_completion);
    let mut __ret_warn_on__6: i32 = 0 as i32;
    let mut __UNIQUE_ID_x__1015: u32 = 0 as u32;
    let mut __UNIQUE_ID_y__1016: u32 = 0 as u32;
    '__lbl_out: {
        '__lbl_begin: {
            pad_len_byte = (0 as i32);
            used = (*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut u32)));
            used_align = ((((used).wrapping_add((31 as u32)))) & ((!((31 as u32)))));
            unused = (((((((8192 as i32)) as u32)).wrapping_sub(used))) as u64);
            tx_pkt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_tx_pkt_wrapper);
            devname = ((b"\0".as_ptr()) as *const u8);
            if (((*(skb)).len) == ((0 as u32))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d ZLT packet arrived to AP\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (3969 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ZLT packet arrived to AP\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (3969 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ZLT packet arrived to AP\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (3969 as i32));
                            }
                        }
                    }
                }
                break '__lbl_out;
            }
            if ((*(sys)).len_partial) != 0 {
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d len_partial %d\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (3974 as i32), (*(sys)).len_partial);
                        }
                    }
                }
                buf = ((skb_push(skb, (*(sys)).len_partial)) as *mut u8);
                memcpy(((buf) as *mut core::ffi::c_void), (((*((*(sys)).prev_skb)).data) as *const core::ffi::c_void), (((*(sys)).len_partial) as u64));
                (*(sys)).len_partial = (0 as u32);
                (((*(sys)).free_skb).unwrap_unchecked())((*(sys)).prev_skb);
                (*(sys)).prev_skb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                break '__lbl_begin;
            }
            if ((*(sys)).len_rem) != 0 {
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rem %d skb %d pad %d\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (3988 as i32), (*(sys)).len_rem, (*(skb)).len, (*(sys)).len_pad);
                        }
                    }
                }
                if (((*(sys)).len_rem) <= ((*(skb)).len)) {
                    if !((*(sys)).prev_skb).is_null() {
                        if (!((*(ipa3_ctx)).lan_rx_napi_enable)) {
                            skb2 = skb_copy_expand((((*(sys)).prev_skb) as *const sk_buff), (0 as i32), (((*(sys)).len_rem) as i32), (3264 as u32));
                        } else {
                            skb2 = skb_copy_expand((((*(sys)).prev_skb) as *const sk_buff), (0 as i32), (((*(sys)).len_rem) as i32), (2080 as u32));
                        }
                        if core::hint::likely(!(skb2).is_null()) {
                            memcpy(skb_put(skb2, (*(sys)).len_rem), (((*(skb)).data) as *const core::ffi::c_void), (((*(sys)).len_rem) as u64));
                            skb_trim(skb2, (((*(skb2)).len).wrapping_sub((*(sys)).len_pad)));
                            (*(skb2)).truesize = (((((((*(skb2)).len) as u64)).wrapping_add((232u64)))) as u32);
                            if (*(sys)).drop_packet {
                                dev_kfree_skb_any(skb2);
                            } else {
                                (((*((*(sys)).ep)).client_notify).unwrap_unchecked())((*((*(sys)).ep)).r#priv, (0 as u32), ((skb2) as u64));
                            }
                        } else {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d copy expand failed\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4012 as i32)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d copy expand failed\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4012 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d copy expand failed\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4012 as i32));
                                        }
                                    }
                                }
                            }
                        }
                        dev_kfree_skb_any((*(sys)).prev_skb);
                    }
                    skb_pull(skb, (*(sys)).len_rem);
                    (*(sys)).prev_skb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                    (*(sys)).len_rem = (0 as u32);
                    (*(sys)).len_pad = (0 as u32);
                } else {
                    if !((*(sys)).prev_skb).is_null() {
                        if (!((*(ipa3_ctx)).lan_rx_napi_enable)) {
                            skb2 = skb_copy_expand((((*(sys)).prev_skb) as *const sk_buff), (0 as i32), (((*(skb)).len) as i32), (3264 as u32));
                        } else {
                            skb2 = skb_copy_expand((((*(sys)).prev_skb) as *const sk_buff), (0 as i32), (((*(skb)).len) as i32), (2080 as u32));
                        }
                        if core::hint::likely(!(skb2).is_null()) {
                            memcpy(skb_put(skb2, (*(skb)).len), (((*(skb)).data) as *const core::ffi::c_void), (((*(skb)).len) as u64));
                        } else {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d copy expand failed\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4032 as i32)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d copy expand failed\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4032 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d copy expand failed\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4032 as i32));
                                        }
                                    }
                                }
                            }
                        }
                        dev_kfree_skb_any((*(sys)).prev_skb);
                        (*(sys)).prev_skb = skb2;
                    }
                    { let __lp = ((&raw mut (*(sys)).len_rem)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((*(skb)).len); *__lp = __nv; __nv };
                    break '__lbl_out;
                }
            }
        } // label: begin
        pkt_status_sz = ipahal_pkt_status_get_size();
        '__kf_loop_1: while ((*(skb)).len) != 0 {
            (*(sys)).drop_packet = ((0 as i32)) != 0;
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d LEN_REM %d\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4046 as i32), (*(skb)).len);
                    }
                }
            }
            if (((*(skb)).len) < (pkt_status_sz)) {
                { let mut __ret_warn_on: i32 = (((!((!((((*(sys)).prev_skb) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_dp_42();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d status straddles buffer\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4050 as i32));
                        }
                    }
                }
                if (!((*(ipa3_ctx)).lan_rx_napi_enable)) {
                    (*(sys)).prev_skb = skb_copy(((skb) as *const sk_buff), (3264 as u32));
                } else {
                    (*(sys)).prev_skb = skb_copy(((skb) as *const sk_buff), (2080 as u32));
                }
                (*(sys)).len_partial = (*(skb)).len;
                break '__lbl_out;
            }
            ipahal_pkt_status_parse((((*(skb)).data) as *const core::ffi::c_void), (((&raw mut (status))) as *mut ipahal_pkt_status));
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d STATUS opcode=%d src=%d dst=%d len=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4062 as i32), (status).status_opcode, (((status).endp_src_idx) as i32), (((status).endp_dest_idx) as i32), (status).pkt_len);
                    }
                }
            }
            if (atomic_read((((((&raw mut (*(ipa3_ctx)).is_suspend_mode_enabled)) as *mut atomic_t)) as *const atomic_t))) != 0 {
                atomic_set((((&raw mut (*(ipa3_ctx)).is_suspend_mode_enabled)) as *mut atomic_t), (0 as i32));
                r#type = ipa3_get_client_by_pipe((((status).endp_src_idx) as i32));
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Client %s woke up the system\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4066 as i32), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((r#type) as isize))) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Client %s woke up the system\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4066 as i32), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((r#type) as isize)));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Client %s woke up the system\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4066 as i32), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((r#type) as isize)));
                            }
                        }
                    }
                }
                if ((!(skb).is_null()) && (!((*(skb)).dev).is_null())) {
                    devname = (((((&raw mut (*((*(skb)).dev)).name)) as *mut u8)) as *const u8);
                }
                trace_ipa_tx_dp(((skb) as *const sk_buff), devname, (((*((*(sys)).ep)).client) as u64));
            }
            if !((*(sys)).status_stat).is_null() {
                (*((((&raw mut (*((*(sys)).status_stat)).status)) as *mut ipahal_pkt_status)).wrapping_offset(((*((*(sys)).status_stat)).curr) as isize)) = status;
                { let __lp = ((&raw mut (*((*(sys)).status_stat)).curr)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                if (((*((*(sys)).status_stat)).curr) == ((((30 as i32)) as u32))) {
                    (*((*(sys)).status_stat)).curr = (0 as u32);
                }
            }
            match (((status).status_opcode) as i128) {
                2 | 0 | 3 | 6 | 5 => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
                1 => '__kf_sw_2: {
                    {
                        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Frag packets received on lan consumer\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4089 as i32)) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Frag packets received on lan consumer\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4089 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Frag packets received on lan consumer\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4089 as i32));
                                }
                            }
                        }
                    }
                    {
                        { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d STATUS opcode=%d src=%d dst=%d src ip=%x\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4092 as i32), (status).status_opcode, (((status).endp_src_idx) as i32), (((status).endp_dest_idx) as i32), (status).src_ip_addr) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d STATUS opcode=%d src=%d dst=%d src ip=%x\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4092 as i32), (status).status_opcode, (((status).endp_src_idx) as i32), (((status).endp_dest_idx) as i32), (status).src_ip_addr);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d STATUS opcode=%d src=%d dst=%d src ip=%x\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4092 as i32), (status).status_opcode, (((status).endp_src_idx) as i32), (((status).endp_dest_idx) as i32), (status).src_ip_addr);
                                }
                            }
                        }
                    }
                    skb_pull(skb, pkt_status_sz);
                    continue '__kf_loop_1;
                },
                _ => '__kf_sw_2: {
                    {
                        { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d unsupported opcode(%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4097 as i32), (status).status_opcode) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d unsupported opcode(%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4097 as i32), (status).status_opcode);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d unsupported opcode(%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4097 as i32), (status).status_opcode);
                                }
                            }
                        }
                    }
                    skb_pull(skb, pkt_status_sz);
                    continue '__kf_loop_1;
                },
            }
            '__kf_loop_3: loop {
                '__kf_dw_3: {
                    if (((((status).exception) < ((0 as u32)))) || ((((status).exception) >= ((((15 as i32)) as u32))))) {
                        break '__kf_loop_3;
                    }
                    { let __lp = ((((((&raw mut ((*(ipa3_ctx)).stats).rx_excp_pkts)) as *mut u32)).wrapping_offset(((status).exception) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                }
                if !(((0 as i32)) != 0) { break '__kf_loop_3; }
            }
            if (((((((status).endp_dest_idx) as u32)) >= ((*(ipa3_ctx)).ipa_num_pipes))) || ((((((status).endp_src_idx) as u32)) >= ((*(ipa3_ctx)).ipa_num_pipes)))) {
                {
                    { static mut _rs__3: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d status fields invalid\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4106 as i32)) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d status fields invalid\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4106 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d status fields invalid\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4106 as i32));
                            }
                        }
                    }
                }
                {
                    { static mut _rs__4: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__4))) as *mut ratelimit_state), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d STATUS opcode=%d src=%d dst=%d len=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4109 as i32), (status).status_opcode, (((status).endp_src_idx) as i32), (((status).endp_dest_idx) as i32), (status).pkt_len) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d STATUS opcode=%d src=%d dst=%d len=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4109 as i32), (status).status_opcode, (((status).endp_src_idx) as i32), (((status).endp_dest_idx) as i32), (status).pkt_len);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d STATUS opcode=%d src=%d dst=%d len=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4109 as i32), (status).status_opcode, (((status).endp_src_idx) as i32), (((status).endp_dest_idx) as i32), (status).pkt_len);
                            }
                        }
                    }
                }
                { let mut __ret_warn_on__5: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__5) != 0) {
    __kabi_asm_ipam_ipa_dp_43();
}
((core::hint::unlikely((__ret_warn_on__5) != 0)) as i64) };
                ipa_assert();
            }
            if ((if ((((*((((&raw mut (status))) as *mut ipahal_pkt_status))).status_mask) & ((16 as u32)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0 {
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d TAG packet arrived\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4118 as i32));
                        }
                    }
                }
                if (((status).tag_info) == ((((1468208643 as i32)) as u64))) {
                    skb_pull(skb, pkt_status_sz);
                    if (((((*(skb)).len) as u64)) < ((8u64))) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d TAG arrived without packet\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4122 as i32)) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d TAG arrived without packet\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4122 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d TAG arrived without packet\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4122 as i32));
                                    }
                                }
                            }
                        }
                        break '__lbl_out;
                    }
                    memcpy((((((&raw mut (comp))) as *mut *mut ipa3_tag_completion)) as *mut core::ffi::c_void), (((*(skb)).data) as *const core::ffi::c_void), (8u64));
                    skb_pull(skb, (((8u64)) as u32));
                    complete((((&raw mut (*(comp)).comp)) as *mut completion));
                    if ((atomic_dec_return((((&raw mut (*(comp)).cnt)) as *mut atomic_t))) == ((0 as i32))) {
                        kfree(((comp) as *const core::ffi::c_void));
                    }
                    continue '__kf_loop_1;
                } else {
                    ptr = tag_to_pointer_wa((status).tag_info);
                    tx_pkt = ((ptr) as *mut ipa3_tx_pkt_wrapper);
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d tx_pkt recv = %pK\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4134 as i32), tx_pkt);
                            }
                        }
                    }
                }
            }
            if (((status).pkt_len) == ((0 as u32))) {
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Skip aggr close status\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4138 as i32));
                        }
                    }
                }
                skb_pull(skb, pkt_status_sz);
                { let __lp = ((&raw mut ((*(ipa3_ctx)).stats).aggr_close)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut ((*(ipa3_ctx)).stats).rx_excp_pkts)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv };
                continue '__kf_loop_1;
            }
            if (((((status).endp_dest_idx) as i64)) == ((((((((*(sys)).ep) as usize as isize).wrapping_sub(((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)) as usize as isize)) / (core::mem::size_of::<ipa3_ep_context>().max(1) as isize))) as i64))) {
                src_pipe = (((status).endp_src_idx) as i32);
                if (((((status).exception) == ((0 as u32)))) && ((((ipahal_is_rule_miss_id((((status).rt_rule_id) as u32))) as i32)) != 0)) {
                    (*(sys)).drop_packet = ((1 as i32)) != 0;
                }
                if (((((*(skb)).len) == (pkt_status_sz))) && ((((status).exception) == ((0 as u32))))) {
                    { let mut __ret_warn_on__6: i32 = (((!((!((((*(sys)).prev_skb) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff)))))))) as i32);
if core::hint::unlikely((__ret_warn_on__6) != 0) {
    __kabi_asm_ipam_ipa_dp_44();
}
((core::hint::unlikely((__ret_warn_on__6) != 0)) as i64) };
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Ins header in next buffer\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4163 as i32));
                            }
                        }
                    }
                    if (!((*(ipa3_ctx)).lan_rx_napi_enable)) {
                        (*(sys)).prev_skb = skb_copy(((skb) as *const sk_buff), (3264 as u32));
                    } else {
                        (*(sys)).prev_skb = skb_copy(((skb) as *const sk_buff), (2080 as u32));
                    }
                    (*(sys)).len_partial = (*(skb)).len;
                    break '__lbl_out;
                }
                if (((*((*(sys)).ep)).client) != ((((127 as i32)) as u32))) {
                    pad_len_byte = (((((((((status).pkt_len).wrapping_add((((3 as i32)) as u32)))) & ((((!((3 as i32)))) as u32)))).wrapping_sub((status).pkt_len))) as i32);
                }
                len = (((((status).pkt_len).wrapping_add(((pad_len_byte) as u32)))) as i32);
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d pad %d pkt_len %d len %d\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4183 as i32), pad_len_byte, (status).pkt_len, len);
                        }
                    }
                }
                if (((status).exception) == ((((1 as i32)) as u32))) {
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Dropping packet on DeAggr Exception\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4188 as i32));
                            }
                        }
                    }
                    (*(sys)).drop_packet = ((1 as i32)) != 0;
                }
                skb2 = ipa3_skb_copy_for_client(skb, (({ let mut __UNIQUE_ID_x__1015: u32 = (((status).pkt_len).wrapping_add(pkt_status_sz));
let mut __UNIQUE_ID_y__1016: u32 = (*(skb)).len;
{
    {
    }
}
(if ((__UNIQUE_ID_x__1015) < (__UNIQUE_ID_y__1016)) { __UNIQUE_ID_x__1015 } else { __UNIQUE_ID_y__1016 }) }) as i32));
                if core::hint::likely(!(skb2).is_null()) {
                    if (((*(skb)).len) < (((((len) as u32)).wrapping_add(pkt_status_sz)))) {
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d SPL skb len %d len %d\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4197 as i32), (*(skb)).len, len);
                                }
                            }
                        }
                        (*(sys)).prev_skb = skb2;
                        (*(sys)).len_rem = ((((((len) as u32)).wrapping_sub((*(skb)).len))).wrapping_add(pkt_status_sz));
                        (*(sys)).len_pad = ((pad_len_byte) as u32);
                        skb_pull(skb, (*(skb)).len);
                    } else {
                        skb_trim(skb2, (((status).pkt_len).wrapping_add(pkt_status_sz)));
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rx avail for %d\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4207 as i32), (((status).endp_dest_idx) as i32));
                                }
                            }
                        }
                        if (*(sys)).drop_packet {
                            dev_kfree_skb_any(skb2);
                        } else {
                            if (((status).pkt_len) > ((((6144 as i32)) as u32))) {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d packet size invalid\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4213 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d packet size invalid\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4213 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d packet size invalid\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4213 as i32));
                                            }
                                        }
                                    }
                                }
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d STATUS opcode=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4215 as i32), (status).status_opcode) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d STATUS opcode=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4215 as i32), (status).status_opcode);
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d STATUS opcode=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4215 as i32), (status).status_opcode);
                                            }
                                        }
                                    }
                                }
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d src=%d dst=%d len=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4219 as i32), (((status).endp_src_idx) as i32), (((status).endp_dest_idx) as i32), (status).pkt_len) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d src=%d dst=%d len=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4219 as i32), (((status).endp_src_idx) as i32), (((status).endp_dest_idx) as i32), (status).pkt_len);
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d src=%d dst=%d len=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4219 as i32), (((status).endp_src_idx) as i32), (((status).endp_dest_idx) as i32), (status).pkt_len);
                                            }
                                        }
                                    }
                                }
                                (*(sys)).drop_packet = ((1 as i32)) != 0;
                                dev_kfree_skb_any(skb2);
                            } else {
                                (*(skb2)).truesize = (((((((((*(skb2)).len) as u64)).wrapping_add((232u64)))).wrapping_add({ let __a: u64 = ((((((((((((len) as u32)).wrapping_add(pkt_status_sz))).wrapping_add((31 as u32)))) & ((!((31 as u32)))))) as u64)).wrapping_mul(unused)); let __b: u64 = ((used_align) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) as u32);
                                (((*((*(sys)).ep)).client_notify).unwrap_unchecked())((*((*(sys)).ep)).r#priv, (0 as u32), ((skb2) as u64));
                            }
                        }
                        skb_pull(skb, ((((len) as u32)).wrapping_add(pkt_status_sz)));
                    }
                } else {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d fail to alloc skb\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4236 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to alloc skb\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4236 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to alloc skb\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4236 as i32));
                                }
                            }
                        }
                    }
                    if (((*(skb)).len) < (((len) as u32))) {
                        (*(sys)).prev_skb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                        (*(sys)).len_rem = ((((((len) as u32)).wrapping_sub((*(skb)).len))).wrapping_add(pkt_status_sz));
                        (*(sys)).len_pad = ((pad_len_byte) as u32);
                        skb_pull(skb, (*(skb)).len);
                    } else {
                        skb_pull(skb, ((((len) as u32)).wrapping_add(pkt_status_sz)));
                    }
                }
                ipa3_wq_write_done_status(src_pipe, tx_pkt);
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d tx comp imp for %d\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4249 as i32), src_pipe);
                        }
                    }
                }
            } else {
                ipa3_wq_write_done_status((((status).endp_src_idx) as i32), tx_pkt);
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d tx comp exp for %d\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4254 as i32), (((status).endp_src_idx) as i32));
                        }
                    }
                }
                skb_pull(skb, pkt_status_sz);
                { let __lp = ((&raw mut ((*(ipa3_ctx)).stats).stat_compl)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut ((*(ipa3_ctx)).stats).rx_excp_pkts)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv };
            }
            tx_pkt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_tx_pkt_wrapper);
        }
    } // label: out
    ipa3_skb_recycle(skb);
    return (0 as i32);
    0 as i32
}

// source line 4268
unsafe extern "C" fn ipa3_join_prev_skb(mut prev_skb: *mut sk_buff, mut skb: *mut sk_buff, mut len: u32) -> *mut sk_buff {
    let mut skb2: *mut sk_buff = skb_copy_expand(((prev_skb) as *const sk_buff), (0 as i32), ((len) as i32), (3264 as u32));
    if core::hint::likely(!(skb2).is_null()) {
        memcpy(skb_put(skb2, len), (((*(skb)).data) as *const core::ffi::c_void), ((len) as u64));
    } else {
        {
            { {
}
_printk(((b"\x013ipa %s:%d copy expand failed\n\0".as_ptr()) as *const u8), ((b"ipa3_join_prev_skb\0".as_ptr()) as *const u8), (4279 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d copy expand failed\n\0".as_ptr()) as *const u8), ((b"ipa3_join_prev_skb\0".as_ptr()) as *const u8), (4279 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d copy expand failed\n\0".as_ptr()) as *const u8), ((b"ipa3_join_prev_skb\0".as_ptr()) as *const u8), (4279 as i32));
                    }
                }
            }
        }
        skb2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    dev_kfree_skb_any(prev_skb);
    return skb2;
}

// source line 4287
unsafe extern "C" fn ipa3_wan_rx_handle_splt_pyld(mut skb: *mut sk_buff, mut sys: *mut ipa3_sys_context) {
    let mut skb2: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rem %d skb %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_rx_handle_splt_pyld\0".as_ptr()) as *const u8), (4292 as i32), (*(sys)).len_rem, (*(skb)).len);
            }
        }
    }
    if (((*(sys)).len_rem) <= ((*(skb)).len)) {
        if !((*(sys)).prev_skb).is_null() {
            skb2 = ipa3_join_prev_skb((*(sys)).prev_skb, skb, (*(sys)).len_rem);
            if core::hint::likely(!(skb2).is_null()) {
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d removing Status element from skb and sending to WAN client\0".as_ptr()) as *const u8), ((b"ipa3_wan_rx_handle_splt_pyld\0".as_ptr()) as *const u8), (4299 as i32));
                        }
                    }
                }
                skb_pull(skb2, ipahal_pkt_status_get_size());
                (*(skb2)).truesize = (((((((*(skb2)).len) as u64)).wrapping_add((232u64)))) as u32);
                (((*((*(sys)).ep)).client_notify).unwrap_unchecked())((*((*(sys)).ep)).r#priv, (0 as u32), ((skb2) as u64));
            }
        }
        skb_pull(skb, (*(sys)).len_rem);
        (*(sys)).prev_skb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        (*(sys)).len_rem = (0 as u32);
    } else {
        if !((*(sys)).prev_skb).is_null() {
            skb2 = ipa3_join_prev_skb((*(sys)).prev_skb, skb, (*(skb)).len);
            (*(sys)).prev_skb = skb2;
        }
        { let __lp = ((&raw mut (*(sys)).len_rem)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((*(skb)).len); *__lp = __nv; __nv };
        skb_pull(skb, (*(skb)).len);
    }
}

// source line 4322
unsafe extern "C" fn ipa3_low_lat_rx_pyld_hdlr(mut skb: *mut sk_buff, mut sys: *mut ipa3_sys_context) -> i32 {
    '__lbl_bail: {
        if (((*(skb)).len) == ((0 as u32))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d ZLT\n\0".as_ptr()) as *const u8), ((b"ipa3_low_lat_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4326 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ZLT\n\0".as_ptr()) as *const u8), ((b"ipa3_low_lat_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4326 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ZLT\n\0".as_ptr()) as *const u8), ((b"ipa3_low_lat_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4326 as i32));
                        }
                    }
                }
            }
            break '__lbl_bail;
        }
        if (!(((*((*(sys)).ep)).client_notify).is_some())) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d client_notify is NULL\0".as_ptr()) as *const u8), ((b"ipa3_low_lat_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4332 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client_notify is NULL\0".as_ptr()) as *const u8), ((b"ipa3_low_lat_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4332 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client_notify is NULL\0".as_ptr()) as *const u8), ((b"ipa3_low_lat_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4332 as i32));
                        }
                    }
                }
            }
            break '__lbl_bail;
        }
        (((*((*(sys)).ep)).client_notify).unwrap_unchecked())((*((*(sys)).ep)).r#priv, (0 as u32), ((skb) as u64));
        return (0 as i32);
    } // label: bail
    (((*(sys)).free_skb).unwrap_unchecked())(skb);
    return (0 as i32);
    0 as i32
}

// source line 4344
unsafe extern "C" fn ipa3_wan_rx_pyld_hdlr(mut skb: *mut sk_buff, mut sys: *mut ipa3_sys_context) -> i32 {
    let mut status: ipahal_pkt_status = core::mem::zeroed::<ipahal_pkt_status>();
    let mut skb_data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pkt_status_sz: u32 = 0 as u32;
    let mut skb2: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut pkt_len_with_pad: u16 = 0 as u16;
    let mut qmap_hdr: u32 = 0 as u32;
    let mut checksum_trailer_exists: i32 = 0 as i32;
    let mut frame_len: i32 = 0 as i32;
    let mut ep_idx: i32 = 0 as i32;
    let mut used: u32 = 0 as u32;
    let mut used_align: u32 = 0 as u32;
    let mut unused: u64 = 0 as u64;
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut __ret_warn_on__1: i32 = 0 as i32;
    let mut __ret_warn_on__2: i32 = 0 as i32;
    let mut __ret_warn_on__3: i32 = 0 as i32;
    '__lbl_bail: {
        used = (*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut u32)));
        used_align = ((((used).wrapping_add((31 as u32)))) & ((!((31 as u32)))));
        unused = (((((((8192 as i32)) as u32)).wrapping_sub(used))) as u64);
        if (((*(skb)).len) == ((0 as u32))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d ZLT\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4362 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ZLT\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4362 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ZLT\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4362 as i32));
                        }
                    }
                }
            }
            break '__lbl_bail;
        }
        if (*(ipa3_ctx)).ipa_client_apps_wan_cons_agg_gro {
            (((*((*(sys)).ep)).client_notify).unwrap_unchecked())((*((*(sys)).ep)).r#priv, (0 as u32), ((skb) as u64));
            return (0 as i32);
        }
        if ((((match ((*(sys)).repl_hdlr) { Some(__f) => __f as usize, None => 0usize }) as u64)) == (((ipa3_replenish_rx_cache_recycle as *const () as usize) as u64))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Recycle should enable only with GRO Aggr\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4372 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Recycle should enable only with GRO Aggr\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4372 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Recycle should enable only with GRO Aggr\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4372 as i32));
                        }
                    }
                }
            }
            ipa_assert();
        }
        if ((*(sys)).len_rem) != 0 {
            ipa3_wan_rx_handle_splt_pyld(skb, sys);
        }
        pkt_status_sz = ipahal_pkt_status_get_size();
        '__kf_loop_1: while ((*(skb)).len) != 0 {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d LEN_REM %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4385 as i32), (*(skb)).len);
                    }
                }
            }
            if (((*(skb)).len) < (pkt_status_sz)) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d status straddles buffer\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4387 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d status straddles buffer\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4387 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d status straddles buffer\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4387 as i32));
                            }
                        }
                    }
                }
                { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_dp_45();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                break '__lbl_bail;
            }
            ipahal_pkt_status_parse((((*(skb)).data) as *const core::ffi::c_void), (((&raw mut (status))) as *mut ipahal_pkt_status));
            skb_data = (*(skb)).data;
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d STATUS opcode=%d src=%d dst=%d len=%d ttl_dec=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4395 as i32), (status).status_opcode, (((status).endp_src_idx) as i32), (((status).endp_dest_idx) as i32), (status).pkt_len, (((status).ttl_dec) as i32));
                    }
                }
            }
            if !((*(sys)).status_stat).is_null() {
                (*((((&raw mut (*((*(sys)).status_stat)).status)) as *mut ipahal_pkt_status)).wrapping_offset(((*((*(sys)).status_stat)).curr) as isize)) = status;
                { let __lp = ((&raw mut (*((*(sys)).status_stat)).curr)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                if (((*((*(sys)).status_stat)).curr) == ((((30 as i32)) as u32))) {
                    (*((*(sys)).status_stat)).curr = (0 as u32);
                }
            }
            if (((((((status).status_opcode) != ((((2 as i32)) as u32)))) && ((((status).status_opcode) != ((0 as u32)))))) && ((((status).status_opcode) != ((((6 as i32)) as u32))))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d unsupported opcode(%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4412 as i32), (status).status_opcode) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d unsupported opcode(%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4412 as i32), (status).status_opcode);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d unsupported opcode(%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4412 as i32), (status).status_opcode);
                            }
                        }
                    }
                }
                skb_pull(skb, pkt_status_sz);
                continue '__kf_loop_1;
            }
            { let __lp = ((&raw mut ((*(ipa3_ctx)).stats).rx_pkts)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
            if (status).ttl_dec {
                { let __lp = ((&raw mut ((*(ipa3_ctx)).stats).ttl_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
            }
            if (((((((status).endp_dest_idx) as u32)) >= ((*(ipa3_ctx)).ipa_num_pipes))) || ((((((status).endp_src_idx) as u32)) >= ((*(ipa3_ctx)).ipa_num_pipes)))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d status fields invalid\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4422 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d status fields invalid\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4422 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d status fields invalid\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4422 as i32));
                            }
                        }
                    }
                }
                { let mut __ret_warn_on__1: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__1) != 0) {
    __kabi_asm_ipam_ipa_dp_46();
}
((core::hint::unlikely((__ret_warn_on__1) != 0)) as i64) };
                break '__lbl_bail;
            }
            if (((status).pkt_len) == ((0 as u32))) {
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Skip aggr close status\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4427 as i32));
                        }
                    }
                }
                skb_pull(skb, pkt_status_sz);
                { let __lp = ((&raw mut ((*(ipa3_ctx)).stats).rx_pkts)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(ipa3_ctx)).stats).wan_aggr_close)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                continue '__kf_loop_1;
            }
            ep_idx = ipa_get_ep_mapping((((35 as i32)) as u32));
            if (((((status).endp_dest_idx) as i32)) != (ep_idx)) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d expected endp_dest_idx %d received %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4436 as i32), ep_idx, (((status).endp_dest_idx) as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d expected endp_dest_idx %d received %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4436 as i32), ep_idx, (((status).endp_dest_idx) as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d expected endp_dest_idx %d received %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4436 as i32), ep_idx, (((status).endp_dest_idx) as i32));
                            }
                        }
                    }
                }
                { let mut __ret_warn_on__2: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__2) != 0) {
    __kabi_asm_ipam_ipa_dp_47();
}
((core::hint::unlikely((__ret_warn_on__2) != 0)) as i64) };
                break '__lbl_bail;
            }
            if (((*(skb)).len) == (pkt_status_sz)) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Ins header in next buffer\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4442 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Ins header in next buffer\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4442 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Ins header in next buffer\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4442 as i32));
                            }
                        }
                    }
                }
                { let mut __ret_warn_on__3: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__3) != 0) {
    __kabi_asm_ipam_ipa_dp_48();
}
((core::hint::unlikely((__ret_warn_on__3) != 0)) as i64) };
                break '__lbl_bail;
            }
            qmap_hdr = (*((((skb_data).wrapping_offset((pkt_status_sz) as isize)) as *mut u32)));
            pkt_len_with_pad = ((((__fswab16(((((((qmap_hdr) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u32)))) as u16))) as i32)) as u16);
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d pkt_len with pad %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4454 as i32), ((pkt_len_with_pad) as i32));
                    }
                }
            }
            checksum_trailer_exists = (if ((((*((((&raw mut (status))) as *mut ipahal_pkt_status))).status_mask) & ((256 as u32)))) != 0 { (1 as i32) } else { (0 as i32) });
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d checksum_trailer_exists %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4459 as i32), checksum_trailer_exists);
                    }
                }
            }
            frame_len = ((((((pkt_status_sz).wrapping_add((((4 as i32)) as u32)))).wrapping_add(((pkt_len_with_pad) as u32)))) as i32);
            if (checksum_trailer_exists) != 0 {
                { let __old = frame_len; let __nv = __old.wrapping_add((8 as i32)); frame_len = __nv; __nv };
            }
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d frame_len %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4465 as i32), frame_len);
                    }
                }
            }
            skb2 = skb_clone(skb, (3264 as u32));
            if core::hint::likely(!(skb2).is_null()) {
                if (((*(skb)).len) < (((frame_len) as u32))) {
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d SPL skb len %d len %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4475 as i32), (*(skb)).len, frame_len);
                            }
                        }
                    }
                    (*(sys)).prev_skb = skb2;
                    (*(sys)).len_rem = ((((frame_len) as u32)).wrapping_sub((*(skb)).len));
                    skb_pull(skb, (*(skb)).len);
                } else {
                    skb_trim(skb2, ((frame_len) as u32));
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rx avail for %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4482 as i32), (((status).endp_dest_idx) as i32));
                            }
                        }
                    }
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d removing Status element from skb and sending to WAN client\0".as_ptr()) as *const u8), ((b"ipa3_wan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4484 as i32));
                            }
                        }
                    }
                    skb_pull(skb2, pkt_status_sz);
                    (*(skb2)).truesize = (((((((((*(skb2)).len) as u64)).wrapping_add((232u64)))).wrapping_add({ let __a: u64 = ((((((((frame_len).wrapping_add((31 as i32)))) & ((!((31 as i32)))))) as u64)).wrapping_mul(unused)); let __b: u64 = ((used_align) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) as u32);
                    (((*((*(sys)).ep)).client_notify).unwrap_unchecked())((*((*(sys)).ep)).r#priv, (0 as u32), ((skb2) as u64));
                    skb_pull(skb, ((frame_len) as u32));
                }
            } else {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d fail to clone\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4495 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to clone\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4495 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to clone\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_rx_pyld_hdlr\0".as_ptr()) as *const u8), (4495 as i32));
                            }
                        }
                    }
                }
                if (((*(skb)).len) < (((frame_len) as u32))) {
                    (*(sys)).prev_skb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                    (*(sys)).len_rem = ((((frame_len) as u32)).wrapping_sub((*(skb)).len));
                    skb_pull(skb, (*(skb)).len);
                } else {
                    skb_pull(skb, ((frame_len) as u32));
                }
            }
        }
    } // label: bail
    (((*(sys)).free_skb).unwrap_unchecked())(skb);
    return (0 as i32);
    0 as i32
}

// source line 4510
unsafe extern "C" fn ipa3_get_skb_ipa_rx(mut len: u32, mut flags: u32) -> *mut sk_buff {
    return __dev_alloc_skb(len, flags);
}

// source line 4515
unsafe extern "C" fn ipa_free_skb_rx(mut skb: *mut sk_buff) {
    dev_kfree_skb_any(skb);
}

// source line 4520
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_lan_rx_cb(mut r#priv: *mut core::ffi::c_void, mut evt: u32, mut data: u64) {
    let mut rx_skb: *mut sk_buff = ((data) as *mut sk_buff);
    let mut status: ipahal_pkt_status_thin = core::mem::zeroed::<ipahal_pkt_status_thin>();
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut src_pipe: u32 = 0 as u32;
    let mut metadata: u32 = 0 as u32;
    let mut ucp: u8 = 0 as u8;
    let mut client_notify: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u64)> = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u64)>::None);
    let mut client_priv: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    ipahal_pkt_status_parse_thin((((*(rx_skb)).data) as *const core::ffi::c_void), (((&raw mut (status))) as *mut ipahal_pkt_status_thin));
    src_pipe = (((status).endp_src_idx) as u32);
    metadata = (status).metadata;
    ucp = (((status).ucp) as u8);
    if ((((((((*(ipa3_ctx)).ipa_wdi_opt_dpath) as i32)) != 0) && ((((ipa_wdi_opt_dpath_ctrl_enabled((0 as u32))) as i32)) != 0))) && ((!((atomic_read((((((&raw mut (*(ipa3_ctx)).is_ssr)) as *mut atomic_t)) as *const atomic_t))) != 0)))) {
        if ((src_pipe) == (((ipa_get_ep_mapping((((52 as i32)) as u32))) as u32))) {
            src_pipe = ((ipa_get_ep_mapping((((12 as i32)) as u32))) as u32);
        }
    }
    ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((src_pipe) as isize))) as *mut ipa3_ep_context);
    if ((core::hint::unlikely(((src_pipe) >= ((*(ipa3_ctx)).ipa_num_pipes)))) || (core::hint::unlikely((atomic_read((((((&raw mut (*(ep)).disconnect_in_progress)) as *mut atomic_t)) as *const atomic_t))) != 0))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d drop pipe=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_cb\0".as_ptr()) as *const u8), (4544 as i32), src_pipe) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d drop pipe=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_cb\0".as_ptr()) as *const u8), (4544 as i32), src_pipe);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d drop pipe=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_cb\0".as_ptr()) as *const u8), (4544 as i32), src_pipe);
                    }
                }
            }
        }
        dev_kfree_skb_any(rx_skb);
        return;
    }
    if (((status).exception) == ((0 as u32))) {
        let mut extra: u32 = (((if (((lan_coal_enabled()) as i32)) != 0 { (0 as i32) } else { (2 as i32) })) as u32);
        skb_pull(rx_skb, ((ipahal_pkt_status_get_size()).wrapping_add(extra)));
    } else {
        skb_pull(rx_skb, ipahal_pkt_status_get_size());
    }
    (*((((((&raw mut (*(rx_skb)).cb)) as *mut u8)) as *mut u16))) = ((((((metadata) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u32)))) as u16);
    (*(((((&raw mut (*(rx_skb)).cb)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) = ucp;
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d meta_data: 0x%x cb: 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_cb\0".as_ptr()) as *const u8), (4564 as i32), metadata, (*((((((&raw mut (*(rx_skb)).cb)) as *mut u8)) as *mut u32))));
            }
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ucp: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_cb\0".as_ptr()) as *const u8), (4565 as i32), (((*(((((&raw mut (*(rx_skb)).cb)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)))) as i32));
            }
        }
    }
    spin_lock((((&raw mut (*(ipa3_ctx)).disconnect_lock)) as *mut spinlock));
    if core::hint::likely((((((!((atomic_read((((((&raw mut (*(ep)).disconnect_in_progress)) as *mut atomic_t)) as *const atomic_t))) != 0))) && (((*(ep)).valid) != 0))) && (((*(ep)).client_notify).is_some()))) {
        client_notify = (*(ep)).client_notify;
        client_priv = (*(ep)).r#priv;
        spin_unlock((((&raw mut (*(ipa3_ctx)).disconnect_lock)) as *mut spinlock));
        ((client_notify).unwrap_unchecked())(client_priv, (0 as u32), ((rx_skb) as u64));
    } else {
        spin_unlock((((&raw mut (*(ipa3_ctx)).disconnect_lock)) as *mut spinlock));
        dev_kfree_skb_any(rx_skb);
    }
}

// source line 4586
unsafe extern "C" fn _skip_ipv6_exthdr(mut hdr_ptr: *mut u8, mut start: i32, mut nexthdrp: *mut u8, mut fragp: *mut u16) -> i32 {
    let mut nexthdr: u8 = (*(nexthdrp));
    (*(fragp)) = (0 as u16);
    '__kf_loop_1: while ipv6_ext_hdr(nexthdr) {
        let mut hp: *mut ipv6_opt_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipv6_opt_hdr);
        let mut hdrlen: i32 = 0 as i32;
        if ((((nexthdr) as i32)) == ((59 as i32))) {
            return ((22 as i32)).wrapping_neg();
        }
        hp = (((hdr_ptr).wrapping_offset((((start) as u32)) as isize)) as *mut ipv6_opt_hdr);
        if ((((nexthdr) as i32)) == ((44 as i32))) {
            let mut off: u32 = (((2 as u64)) as u32);
            let mut fp: *mut u16 = ((((hdr_ptr).wrapping_offset((((start) as u32)) as isize)).wrapping_offset((off) as isize)) as *mut u16);
            (*(fragp)) = (*(fp));
            if (((((((((__fswab16((*(fragp)))) as i32)) as u16)) as i32)) & ((!((7 as i32)))))) != 0 {
                break '__kf_loop_1;
            }
            hdrlen = (8 as i32);
        } else {
            if ((((nexthdr) as i32)) == ((51 as i32))) {
                hdrlen = ((((((core::ptr::read_unaligned(((&raw mut (*(hp)).hdrlen)) as *const u8)) as i32)).wrapping_add((2 as i32)))) << (((2 as i32)) as u32));
            } else {
                hdrlen = ((((((core::ptr::read_unaligned(((&raw mut (*(hp)).hdrlen)) as *const u8)) as i32)).wrapping_add((1 as i32)))) << (((3 as i32)) as u32));
            }
        }
        nexthdr = core::ptr::read_unaligned(((&raw mut (*(hp)).nexthdr)) as *const u8);
        { let __old = start; let __nv = __old.wrapping_add(hdrlen); start = __nv; __nv };
    }
    (*(nexthdrp)) = nexthdr;
    return start;
}

// source line 4674
unsafe extern "C" fn _calc_partial_csum(mut skb: *mut sk_buff, mut hdr_data: *mut ipa_header_data_s, mut aggr_payload_size: u32) -> i32 {
    let mut ip_hdr_size: u32 = 0 as u32;
    let mut proto_hdr_size: u32 = 0 as u32;
    let mut ip_vers: u8 = 0 as u8;
    let mut ip_proto: u8 = 0 as u8;
    let mut new_ip_hdr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut new_proto_hdr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len_for_calc: u32 = 0 as u32;
    let mut pseudo: u16 = 0 as u16;
    if (((!(!(skb).is_null()))) || ((!(!(hdr_data).is_null())))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d NULL args: skb(%p) and/or hdr_data(%p)\n\0".as_ptr()) as *const u8), ((b"_calc_partial_csum\0".as_ptr()) as *const u8), (4692 as i32), skb, hdr_data) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d NULL args: skb(%p) and/or hdr_data(%p)\n\0".as_ptr()) as *const u8), ((b"_calc_partial_csum\0".as_ptr()) as *const u8), (4692 as i32), skb, hdr_data);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d NULL args: skb(%p) and/or hdr_data(%p)\n\0".as_ptr()) as *const u8), ((b"_calc_partial_csum\0".as_ptr()) as *const u8), (4692 as i32), skb, hdr_data);
                    }
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    } else {
        ip_hdr_size = (*(hdr_data)).ip_hdr_size;
        proto_hdr_size = (*(hdr_data)).proto_hdr_size;
        ip_vers = (*(hdr_data)).ip_vers;
        ip_proto = (*(hdr_data)).ip_proto;
        new_ip_hdr = ((*(skb)).data).wrapping_offset(((*(hdr_data)).eth_hdr_size) as isize);
        new_proto_hdr = (new_ip_hdr).wrapping_offset((ip_hdr_size) as isize);
        len_for_calc = ((proto_hdr_size).wrapping_add(aggr_payload_size));
        sk_buff::__bf_set_ip_summed(((skb) as *mut sk_buff), (((3 as i32)) as u8));
        if ((((ip_vers) as i32)) == ((4 as i32))) {
            let mut iph: *mut iphdr = ((new_ip_hdr) as *mut iphdr);
            (*(iph)).check = (0 as u16);
            (*(iph)).check = ip_fast_csum(((iph) as *const core::ffi::c_void), ((iphdr::__bf_get_ihl(((iph) as *const iphdr))) as u32));
            pseudo = (((!(((csum_tcpudp_magic((*(iph)).saddr, (*(iph)).daddr, len_for_calc, ip_proto, (0 as u32))) as i32)))) as u16);
        } else {
            let mut iph: *mut ipv6hdr = ((new_ip_hdr) as *mut ipv6hdr);
            pseudo = (((!(((csum_ipv6_magic((((((&raw mut (*(iph)).saddr)) as *mut in6_addr)) as *const in6_addr), (((((&raw mut (*(iph)).daddr)) as *mut in6_addr)) as *const in6_addr), len_for_calc, ip_proto, (0 as u32))) as i32)))) as u16);
        }
        if ((((ip_proto) as i32)) == ((6 as i32))) {
            let mut hdr: *mut tcphdr = ((new_proto_hdr) as *mut tcphdr);
            (*(hdr)).check = pseudo;
            (*(skb)).csum_offset = (((16 as u64)) as u16);
        } else {
            let mut hdr: *mut udphdr = ((new_proto_hdr) as *mut udphdr);
            (*(hdr)).check = pseudo;
            (*(skb)).csum_offset = (((6 as u64)) as u16);
        }
    }
    return (0 as i32);
}

// source line 4763
unsafe extern "C" fn _prep_and_send_skb(mut rx_skb: *mut sk_buff, mut ep: *mut ipa3_ep_context, mut metadata: u32, mut ucp: u8, mut hdr_data: *mut ipa_header_data_s, mut pkts: *mut ipa_pkt_data_s, mut num_pkts: u32, mut aggr_payload_size: u32, mut pkt_id: u8, mut recalc_cksum: bool) -> i32 {
    let mut eth_hdr: *mut ethhdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ethhdr);
    let mut eth_hdr_size: u32 = 0 as u32;
    let mut ip_vers: u8 = 0 as u8;
    let mut ip_hdr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ip_hdr_size: u32 = 0 as u32;
    let mut ip_proto: u8 = 0 as u8;
    let mut proto_hdr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut proto_hdr_size: u32 = 0 as u32;
    let mut aggr_hdr_len: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut new_proto_hdr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut new_ip_hdr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut new_eth_hdr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut shinfo: *mut skb_shared_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut skb_shared_info);
    let mut head_skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut client_priv: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut client_notify: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u64)> = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u64)>::None);
    spin_lock((((&raw mut (*(ipa3_ctx)).disconnect_lock)) as *mut spinlock));
    if ((((((*(ep)).valid) != 0) && (((*(ep)).client_notify).is_some()))) && (core::hint::likely((!((atomic_read((((((&raw mut (*(ep)).disconnect_in_progress)) as *mut atomic_t)) as *const atomic_t))) != 0))))) {
        client_notify = (*(ep)).client_notify;
        client_priv = (*(ep)).r#priv;
    }
    spin_unlock((((&raw mut (*(ipa3_ctx)).disconnect_lock)) as *mut spinlock));
    if (client_notify).is_some() {
        eth_hdr = (*(hdr_data)).eth_hdr;
        eth_hdr_size = (*(hdr_data)).eth_hdr_size;
        ip_vers = (*(hdr_data)).ip_vers;
        ip_hdr = (*(hdr_data)).ip_hdr;
        ip_hdr_size = (*(hdr_data)).ip_hdr_size;
        ip_proto = (*(hdr_data)).ip_proto;
        proto_hdr = (*(hdr_data)).proto_hdr;
        proto_hdr_size = (*(hdr_data)).proto_hdr_size;
        aggr_hdr_len = (*(hdr_data)).aggr_hdr_len;
        if !(rx_skb).is_null() {
            head_skb = rx_skb;
            { let __lp = ((&raw mut (((*(ipa3_ctx)).stats).coal).coal_left_as_is)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } else {
            head_skb = alloc_skb(((aggr_hdr_len).wrapping_add(aggr_payload_size)), (2080 as u32));
            if core::hint::unlikely((!(!(head_skb).is_null()))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d skb alloc failure\n\0".as_ptr()) as *const u8), ((b"_prep_and_send_skb\0".as_ptr()) as *const u8), (4832 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d skb alloc failure\n\0".as_ptr()) as *const u8), ((b"_prep_and_send_skb\0".as_ptr()) as *const u8), (4832 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d skb alloc failure\n\0".as_ptr()) as *const u8), ((b"_prep_and_send_skb\0".as_ptr()) as *const u8), (4832 as i32));
                            }
                        }
                    }
                }
                return ((1 as i32)).wrapping_neg();
            }
            { let __lp = ((&raw mut (((*(ipa3_ctx)).stats).coal).coal_reconstructed)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            (*(head_skb)).protocol = ((ip_proto) as u16);
            new_eth_hdr = skb_put_data(head_skb, ((eth_hdr) as *const core::ffi::c_void), eth_hdr_size);
            skb_reset_mac_header(head_skb);
            new_ip_hdr = skb_put_data(head_skb, ((ip_hdr) as *const core::ffi::c_void), ip_hdr_size);
            if ((((ip_vers) as i32)) == ((4 as i32))) {
                let mut ip4h: *mut iphdr = ((new_ip_hdr) as *mut iphdr);
                (*(ip4h)).id = ((((__fswab16(((((((((((__fswab16((*(ip4h)).id)) as i32)) as u16)) as i32)).wrapping_add(((pkt_id) as i32)))) as u16))) as i32)) as u16);
                (*(ip4h)).tot_len = ((((__fswab16(((((((ip_hdr_size).wrapping_add(proto_hdr_size))).wrapping_add(aggr_payload_size))) as u16))) as i32)) as u16);
            } else {
                let mut ip6h: *mut ipv6hdr = ((new_ip_hdr) as *mut ipv6hdr);
                (*(ip6h)).payload_len = ((((__fswab16(((((proto_hdr_size).wrapping_add(aggr_payload_size))) as u16))) as i32)) as u16);
            }
            skb_reset_network_header(head_skb);
            new_proto_hdr = skb_put_data(head_skb, ((proto_hdr) as *const core::ffi::c_void), proto_hdr_size);
            if ((((ip_proto) as i32)) == ((6 as i32))) {
                let mut hdr: *mut tcphdr = ((new_proto_hdr) as *mut tcphdr);
                { let __lp = ((&raw mut (*(hdr_data)).curr_seq)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((if (aggr_payload_size) != 0 { aggr_payload_size } else { (((1 as i32)) as u32) })); *__lp = __nv; __nv };
                (*(hdr)).seq = __fswab32((*(hdr_data)).curr_seq);
            } else {
                let mut hdr: *mut udphdr = ((new_proto_hdr) as *mut udphdr);
                let mut len: u16 = (((((8u64)).wrapping_add(((aggr_payload_size) as u64)))) as u16);
                (*(hdr)).len = ((((__fswab16(len)) as i32)) as u16);
            }
            skb_reset_transport_header(head_skb);
            {
                i = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (num_pkts))) { break '__kf_loop_1; }
                    skb_put_data(head_skb, ((((*(pkts).wrapping_offset((i) as isize))).pkt) as *const core::ffi::c_void), ((*(pkts).wrapping_offset((i) as isize))).pkt_len);
                }
            }
        }
        if recalc_cksum {
            _calc_partial_csum(head_skb, hdr_data, aggr_payload_size);
        }
        shinfo = ((skb_end_pointer(((head_skb) as *const sk_buff))) as *mut skb_shared_info);
        (*(shinfo)).gso_segs = ((num_pkts) as u16);
        (*(shinfo)).gso_size = ((((*(pkts).wrapping_offset(((0 as i32)) as isize))).pkt_len) as u16);
        if ((((ip_proto) as i32)) == ((6 as i32))) {
            (*(shinfo)).gso_type = (((if ((((ip_vers) as i32)) == ((4 as i32))) { (1 as i32) } else { (16 as i32) })) as u32);
            { let __lp = ((&raw mut (((*(ipa3_ctx)).stats).coal).coal_tcp)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            { let __lp = ((&raw mut (((*(ipa3_ctx)).stats).coal).coal_tcp_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((aggr_payload_size) as u64)); *__lp = __nv; __nv };
        } else {
            (*(shinfo)).gso_type = (((131072 as i32)) as u32);
            { let __lp = ((&raw mut (((*(ipa3_ctx)).stats).coal).coal_udp)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            { let __lp = ((&raw mut (((*(ipa3_ctx)).stats).coal).coal_udp_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((aggr_payload_size) as u64)); *__lp = __nv; __nv };
        }
        (*((((((&raw mut (*(head_skb)).cb)) as *mut u8)) as *mut u16))) = ((((((metadata) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u32)))) as u16);
        (*(((((&raw mut (*(head_skb)).cb)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) = ucp;
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d meta_data: 0x%x cb: 0x%x\n\0".as_ptr()) as *const u8), ((b"_prep_and_send_skb\0".as_ptr()) as *const u8), (4938 as i32), metadata, (*((((((&raw mut (*(head_skb)).cb)) as *mut u8)) as *mut u32))));
                }
            }
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ucp: %d\n\0".as_ptr()) as *const u8), ((b"_prep_and_send_skb\0".as_ptr()) as *const u8), (4939 as i32), (((*(((((&raw mut (*(head_skb)).cb)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)))) as i32));
                }
            }
        }
        ((client_notify).unwrap_unchecked())(client_priv, (0 as u32), ((head_skb) as u64));
    }
    return (0 as i32);
}

// source line 4950
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_lan_coal_rx_cb(mut r#priv: *mut core::ffi::c_void, mut evt: u32, mut data: u64) {
    let mut rx_skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut src_pipe: u32 = 0 as u32;
    let mut ucp: u8 = 0 as u8;
    let mut metadata: u32 = 0 as u32;
    let mut status: ipahal_pkt_status_thin = core::mem::zeroed::<ipahal_pkt_status_thin>();
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut qmap_hdr_data_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut qmap_hdr: qmap_hdr_data = core::mem::zeroed::<qmap_hdr_data>();
    let mut cpsi: *mut coal_packet_status_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut coal_packet_status_info);
    let mut cpsi_orig: *mut coal_packet_status_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut coal_packet_status_info);
    let mut stat_info_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pkt_status_sz: u32 = 0 as u32;
    let mut eth_hdr_size: u32 = 0 as u32;
    let mut ip_hdr_size: u32 = 0 as u32;
    let mut ip_vers: u8 = 0 as u8;
    let mut ip_proto: u8 = 0 as u8;
    let mut proto_hdr_size: u32 = 0 as u32;
    let mut cpsi_hdrs_size: u32 = 0 as u32;
    let mut aggr_payload_size: u32 = 0 as u32;
    let mut pkt_len: u32 = 0 as u32;
    let mut eth_hdr: *mut ethhdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ethhdr);
    let mut ip_hdr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ip4h: *mut iphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iphdr);
    let mut ip6h: *mut ipv6hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipv6hdr);
    let mut proto_hdr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut pkt_data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut gro: bool = false;
    let mut cksum_is_zero: bool = false;
    let mut hdr_data: ipa_header_data_s = core::mem::zeroed::<ipa_header_data_s>();
    let mut in_pkts: [ipa_pkt_data_s; 48] = core::mem::zeroed::<[ipa_pkt_data_s; 48]>();
    let mut in_pkts_sub: u32 = 0 as u32;
    let mut tot_pkts: u8 = 0 as u8;
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut cksum_mask: u64 = 0 as u64;
    let mut ret: i32 = 0 as i32;
    let mut hdr_size: i32 = 0 as i32;
    let mut frag_off: u16 = 0 as u16;
    let mut hdr: *mut tcphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tcphdr);
    let mut csum_err: bool = false;
    '__lbl_process_done: {
        rx_skb = ((data) as *mut sk_buff);
        pkt_status_sz = ipahal_pkt_status_get_size();
        gro = ((1 as i32)) != 0;
        cksum_mask = (0 as u64);
        { let __lp = ((&raw mut (((*(ipa3_ctx)).stats).coal).coal_rx)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        ipahal_pkt_status_parse_thin((((*(rx_skb)).data) as *const core::ffi::c_void), (((&raw mut (status))) as *mut ipahal_pkt_status_thin));
        src_pipe = (((status).endp_src_idx) as u32);
        metadata = (status).metadata;
        ucp = (((status).ucp) as u8);
        ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((src_pipe) as isize))) as *mut ipa3_ep_context);
        if ((core::hint::unlikely(((src_pipe) >= ((*(ipa3_ctx)).ipa_num_pipes)))) || (core::hint::unlikely((atomic_read((((((&raw mut (*(ep)).disconnect_in_progress)) as *mut atomic_t)) as *const atomic_t))) != 0))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d drop pipe=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_coal_rx_cb\0".as_ptr()) as *const u8), (5013 as i32), src_pipe) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d drop pipe=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_coal_rx_cb\0".as_ptr()) as *const u8), (5013 as i32), src_pipe);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d drop pipe=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_coal_rx_cb\0".as_ptr()) as *const u8), (5013 as i32), src_pipe);
                        }
                    }
                }
            }
            break '__lbl_process_done;
        }
        memset((((((&raw mut (hdr_data))) as *mut ipa_header_data_s)) as *mut core::ffi::c_void), (0 as i32), (56u64));
        memset((((((&raw mut (qmap_hdr))) as *mut qmap_hdr_data)) as *mut core::ffi::c_void), (0 as i32), (22u64));
        qmap_hdr_data_ptr = ((*(rx_skb)).data).wrapping_offset((pkt_status_sz) as isize);
        ret = ipahal_qmap_parse(((qmap_hdr_data_ptr) as *const core::ffi::c_void), (((&raw mut (qmap_hdr))) as *mut qmap_hdr_data));
        if core::hint::unlikely((ret) != 0) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d ipahal_qmap_parse fail\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_coal_rx_cb\0".as_ptr()) as *const u8), (5028 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipahal_qmap_parse fail\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_coal_rx_cb\0".as_ptr()) as *const u8), (5028 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipahal_qmap_parse fail\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_coal_rx_cb\0".as_ptr()) as *const u8), (5028 as i32));
                        }
                    }
                }
            }
            { let __lp = ((&raw mut (((*(ipa3_ctx)).stats).coal).coal_hdr_qmap_err)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__lbl_process_done;
        }
        if (!((((((((qmap_hdr).num_nlos) as i32)) > ((0 as i32)))) && ((((((qmap_hdr).num_nlos) as i32)) <= ((6 as i32))))))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Bad num_nlos(%u) value\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_coal_rx_cb\0".as_ptr()) as *const u8), (5034 as i32), (((qmap_hdr).num_nlos) as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Bad num_nlos(%u) value\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_coal_rx_cb\0".as_ptr()) as *const u8), (5034 as i32), (((qmap_hdr).num_nlos) as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Bad num_nlos(%u) value\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_coal_rx_cb\0".as_ptr()) as *const u8), (5034 as i32), (((qmap_hdr).num_nlos) as i32));
                        }
                    }
                }
            }
            { let __lp = ((&raw mut (((*(ipa3_ctx)).stats).coal).coal_hdr_nlo_err)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__lbl_process_done;
        }
        stat_info_ptr = (qmap_hdr_data_ptr).wrapping_offset(((8u64)) as isize);
        cpsi = { let __v: *mut coal_packet_status_info = ((stat_info_ptr) as *mut coal_packet_status_info); cpsi_orig = __v; __v };
        {
            i = (({ let __v: u8 = (0 as u8); tot_pkts = __v; __v }) as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; { let __old = cpsi; let __nv = (__old).wrapping_offset(1); cpsi = __nv; __nv } }; }
                if !(((i) < ((((6 as i32)) as u32)))) { break '__kf_loop_1; }
                (*(cpsi)).pkt_len = ((((__fswab16((*(cpsi)).pkt_len)) as i32)) as u16);
                { let __old = cksum_mask; let __nv = (__old | ((((((*(cpsi)).pkt_cksum_errs) as u64)) << (((((((8 as i32)) as u32)).wrapping_mul(i))) as u32)))); cksum_mask = __nv; __nv };
                if ((i) < ((((qmap_hdr).num_nlos) as u32))) {
                    { let __old = tot_pkts; let __nv = __old.wrapping_add((((((*(cpsi)).num_pkts) as i32)) as u8)); tot_pkts = __nv; __nv };
                }
            }
        }
        if ((((tot_pkts) as i32)) > ((48 as i32))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d tot_pkts(%u) > MAX_COAL_PACKETS(%u)\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_coal_rx_cb\0".as_ptr()) as *const u8), (5068 as i32), ((tot_pkts) as i32), (48 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d tot_pkts(%u) > MAX_COAL_PACKETS(%u)\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_coal_rx_cb\0".as_ptr()) as *const u8), (5068 as i32), ((tot_pkts) as i32), (48 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d tot_pkts(%u) > MAX_COAL_PACKETS(%u)\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_coal_rx_cb\0".as_ptr()) as *const u8), (5068 as i32), ((tot_pkts) as i32), (48 as i32));
                        }
                    }
                }
            }
            { let __lp = ((&raw mut (((*(ipa3_ctx)).stats).coal).coal_hdr_pkt_err)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__lbl_process_done;
        }
        { let __lp = ((&raw mut (((*(ipa3_ctx)).stats).coal).coal_pkts)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((tot_pkts) as u64)); *__lp = __nv; __nv };
        cpsi_hdrs_size = (((24 as u64)) as u32);
        pkt_data = (stat_info_ptr).wrapping_offset((cpsi_hdrs_size) as isize);
        eth_hdr = ((pkt_data) as *mut ethhdr);
        match ((((((((__fswab16(core::ptr::read_unaligned(((&raw mut (*(eth_hdr)).h_proto)) as *const u16))) as i32)) as u16)) as i32)) as i128) {
            34984 => '__kf_sw_2: {
                eth_hdr_size = (((22 as u64)) as u32);
                break '__kf_sw_2;
            },
            33024 => '__kf_sw_2: {
                eth_hdr_size = (((18 as u64)) as u32);
                break '__kf_sw_2;
            },
            _ => '__kf_sw_2: {
                eth_hdr_size = (((14u64)) as u32);
                break '__kf_sw_2;
            },
        }
        ip_hdr = (((((eth_hdr) as *mut u8)).wrapping_offset((eth_hdr_size) as isize)) as *mut core::ffi::c_void);
        if ((((iphdr::__bf_get_version(((((ip_hdr) as *mut iphdr)) as *const iphdr))) as i32)) == ((4 as i32))) {
            ip_vers = (((4 as i32)) as u8);
            ip4h = ((ip_hdr) as *mut iphdr);
            ip_hdr_size = ((((((iphdr::__bf_get_ihl(((ip4h) as *const iphdr))) as u64)).wrapping_mul((4u64)))) as u32);
            ip_proto = (*(ip4h)).protocol;
            gro = ((((iphdr::__bf_get_ihl(((ip4h) as *const iphdr))) as i32)) == ((5 as i32)));
        } else {
            if ((((ipv6hdr::__bf_get_version(((((ip_hdr) as *mut ipv6hdr)) as *const ipv6hdr))) as i32)) == ((6 as i32))) {
                ip_vers = (((6 as i32)) as u8);
                ip6h = ((ip_hdr) as *mut ipv6hdr);
                ip_proto = (*(ip6h)).nexthdr;
                hdr_size = _skip_ipv6_exthdr(((ip_hdr) as *mut u8), (((40u64)) as i32), (((&raw mut (ip_proto))) as *mut u8), (((&raw mut (frag_off))) as *mut u16));
                if ((((hdr_size) < ((0 as i32)))) || ((((frag_off) as i32)) != 0)) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d _skip_ipv6_exthdr() failed. Errored with hdr_size(%d) and/or frag_off(%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_coal_rx_cb\0".as_ptr()) as *const u8), (5154 as i32), hdr_size, ((((((__fswab16(frag_off)) as i32)) as u16)) as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d _skip_ipv6_exthdr() failed. Errored with hdr_size(%d) and/or frag_off(%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_coal_rx_cb\0".as_ptr()) as *const u8), (5154 as i32), hdr_size, ((((((__fswab16(frag_off)) as i32)) as u16)) as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d _skip_ipv6_exthdr() failed. Errored with hdr_size(%d) and/or frag_off(%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_coal_rx_cb\0".as_ptr()) as *const u8), (5154 as i32), hdr_size, ((((((__fswab16(frag_off)) as i32)) as u16)) as i32));
                                }
                            }
                        }
                    }
                    { let __lp = ((&raw mut (((*(ipa3_ctx)).stats).coal).coal_ip_invalid)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    break '__lbl_process_done;
                }
                ip_hdr_size = ((hdr_size) as u32);
                gro = ((((ip_hdr_size) as u64)) == ((40u64)));
            } else {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Not a v4 or v6 header...can't process\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_coal_rx_cb\0".as_ptr()) as *const u8), (5170 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Not a v4 or v6 header...can't process\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_coal_rx_cb\0".as_ptr()) as *const u8), (5170 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Not a v4 or v6 header...can't process\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_coal_rx_cb\0".as_ptr()) as *const u8), (5170 as i32));
                            }
                        }
                    }
                }
                { let __lp = ((&raw mut (((*(ipa3_ctx)).stats).coal).coal_ip_invalid)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                break '__lbl_process_done;
            }
        }
        proto_hdr = (((((ip_hdr) as *mut u8)).wrapping_offset((ip_hdr_size) as isize)) as *mut core::ffi::c_void);
        if ((((ip_proto) as i32)) == ((6 as i32))) {
            hdr = ((proto_hdr) as *mut tcphdr);
            (hdr_data).curr_seq = __fswab32((*(hdr)).seq);
            proto_hdr_size = ((((((tcphdr::__bf_get_doff(((hdr) as *const tcphdr))) as u64)).wrapping_mul((4u64)))) as u32);
            cksum_is_zero = ((0 as i32)) != 0;
        } else {
            if ((((ip_proto) as i32)) == ((17 as i32))) {
                proto_hdr_size = (((8u64)) as u32);
                cksum_is_zero = ((((((ip_vers) as i32)) == ((4 as i32)))) && ((((((*(((proto_hdr) as *mut udphdr))).check) as i32)) == ((0 as i32)))));
            } else {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Not a TCP or UDP heqder...can't process\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_coal_rx_cb\0".as_ptr()) as *const u8), (5198 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Not a TCP or UDP heqder...can't process\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_coal_rx_cb\0".as_ptr()) as *const u8), (5198 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Not a TCP or UDP heqder...can't process\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_coal_rx_cb\0".as_ptr()) as *const u8), (5198 as i32));
                            }
                        }
                    }
                }
                { let __lp = ((&raw mut (((*(ipa3_ctx)).stats).coal).coal_trans_invalid)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                break '__lbl_process_done;
            }
        }
        skb_pull(rx_skb, ((((((((pkt_status_sz) as u64)).wrapping_add((8u64)))).wrapping_add(((cpsi_hdrs_size) as u64)))) as u32));
        (hdr_data).eth_hdr = eth_hdr;
        (hdr_data).eth_hdr_size = eth_hdr_size;
        (hdr_data).ip_vers = ip_vers;
        (hdr_data).ip_hdr = ip_hdr;
        (hdr_data).ip_hdr_size = ip_hdr_size;
        (hdr_data).ip_proto = ip_proto;
        (hdr_data).proto_hdr = proto_hdr;
        (hdr_data).proto_hdr_size = proto_hdr_size;
        (hdr_data).aggr_hdr_len = ((((eth_hdr_size).wrapping_add(ip_hdr_size))).wrapping_add(proto_hdr_size));
        if (((((qmap_hdr).vcid) as i32)) < ((17 as i32))) {
            { let __lp = ((((((&raw mut (((*(ipa3_ctx)).stats).coal).coal_veid)) as *mut u64)).wrapping_offset(((qmap_hdr).vcid) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
        }
        if (((((((gro) as i32)) != 0) && ((((((qmap_hdr).num_nlos) as i32)) == ((1 as i32)))))) && (((((qmap_hdr).chksum_valid) as i32)) != 0)) {
            cpsi = cpsi_orig;
            ((*((((&raw mut (in_pkts))) as *mut ipa_pkt_data_s)).wrapping_offset(((0 as i32)) as isize))).pkt = ((((*(rx_skb)).data).wrapping_offset(((hdr_data).aggr_hdr_len) as isize)) as *mut core::ffi::c_void);
            ((*((((&raw mut (in_pkts))) as *mut ipa_pkt_data_s)).wrapping_offset(((0 as i32)) as isize))).pkt_len = (((((*(cpsi)).pkt_len) as u32)).wrapping_sub(((ip_hdr_size).wrapping_add(proto_hdr_size))));
            in_pkts_sub = (((1 as i32)) as u32);
            aggr_payload_size = (((*(rx_skb)).len).wrapping_sub((hdr_data).aggr_hdr_len));
            _prep_and_send_skb(rx_skb, ep, metadata, ucp, (((&raw mut (hdr_data))) as *mut ipa_header_data_s), (((&raw mut (in_pkts))) as *mut ipa_pkt_data_s), in_pkts_sub, aggr_payload_size, tot_pkts, ((0 as i32)) != 0);
            return;
        }
        pkt_data = (((proto_hdr) as *mut u8)).wrapping_offset((proto_hdr_size) as isize);
        {
            { { let __v: u32 = (({ let __v: u8 = (0 as u8); tot_pkts = __v; __v }) as u32); i = __v; __v }; { let __v: *mut coal_packet_status_info = cpsi_orig; cpsi = __v; __v } };
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; { let __old = cpsi; let __nv = (__old).wrapping_offset(1); cpsi = __nv; __nv } }; }
                if !(((i) < ((((qmap_hdr).num_nlos) as u32)))) { break '__kf_loop_3; }
                aggr_payload_size = { let __v: u32 = (0 as u32); in_pkts_sub = __v; __v };
                {
                    j = (0 as u32);
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; { let __old = tot_pkts; let __nv = (__old).wrapping_add(1); tot_pkts = __nv; __old } }; { let __old = cksum_mask; let __nv = (__old >> (((1 as i32)) as u32)); cksum_mask = __nv; __nv } }; }
                        if !(((j) < ((((*(cpsi)).num_pkts) as u32)))) { break '__kf_loop_4; }
                        csum_err = (((cksum_mask) & ((((1 as i32)) as u64)))) != 0;
                        pkt_len = (((((*(cpsi)).pkt_len) as u32)).wrapping_sub(((ip_hdr_size).wrapping_add(proto_hdr_size))));
                        if (((((csum_err) as i32)) != 0) || ((!(gro)))) {
                            if csum_err {
                                { let __lp = ((&raw mut (((*(ipa3_ctx)).stats).coal).coal_csum_err)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            }
                            if (in_pkts_sub) != 0 {
                                _prep_and_send_skb((core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff), ep, metadata, ucp, (((&raw mut (hdr_data))) as *mut ipa_header_data_s), (((&raw mut (in_pkts))) as *mut ipa_pkt_data_s), in_pkts_sub, aggr_payload_size, tot_pkts, (!(cksum_is_zero)));
                                in_pkts_sub = { let __v: u32 = (0 as u32); aggr_payload_size = __v; __v };
                            }
                            ((*((((&raw mut (in_pkts))) as *mut ipa_pkt_data_s)).wrapping_offset((in_pkts_sub) as isize))).pkt = ((pkt_data) as *mut core::ffi::c_void);
                            ((*((((&raw mut (in_pkts))) as *mut ipa_pkt_data_s)).wrapping_offset((in_pkts_sub) as isize))).pkt_len = pkt_len;
                            { let __old = aggr_payload_size; let __nv = __old.wrapping_add(((*((((&raw mut (in_pkts))) as *mut ipa_pkt_data_s)).wrapping_offset((in_pkts_sub) as isize))).pkt_len); aggr_payload_size = __nv; __nv };
                            { let __old = pkt_data; let __nv = __old.wrapping_offset((((*((((&raw mut (in_pkts))) as *mut ipa_pkt_data_s)).wrapping_offset((in_pkts_sub) as isize))).pkt_len) as isize); pkt_data = __nv; __nv };
                            { let __old = in_pkts_sub; let __nv = (__old).wrapping_add(1); in_pkts_sub = __nv; __old };
                            _prep_and_send_skb((core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff), ep, metadata, ucp, (((&raw mut (hdr_data))) as *mut ipa_header_data_s), (((&raw mut (in_pkts))) as *mut ipa_pkt_data_s), in_pkts_sub, aggr_payload_size, tot_pkts, ((if (((csum_err) as i32)) != 0 { (0 as i32) } else { (((!(cksum_is_zero))) as i32) })) != 0);
                            in_pkts_sub = { let __v: u32 = (0 as u32); aggr_payload_size = __v; __v };
                            continue '__kf_loop_4;
                        }
                        ((*((((&raw mut (in_pkts))) as *mut ipa_pkt_data_s)).wrapping_offset((in_pkts_sub) as isize))).pkt = ((pkt_data) as *mut core::ffi::c_void);
                        ((*((((&raw mut (in_pkts))) as *mut ipa_pkt_data_s)).wrapping_offset((in_pkts_sub) as isize))).pkt_len = pkt_len;
                        { let __old = aggr_payload_size; let __nv = __old.wrapping_add(((*((((&raw mut (in_pkts))) as *mut ipa_pkt_data_s)).wrapping_offset((in_pkts_sub) as isize))).pkt_len); aggr_payload_size = __nv; __nv };
                        { let __old = pkt_data; let __nv = __old.wrapping_offset((((*((((&raw mut (in_pkts))) as *mut ipa_pkt_data_s)).wrapping_offset((in_pkts_sub) as isize))).pkt_len) as isize); pkt_data = __nv; __nv };
                        { let __old = in_pkts_sub; let __nv = (__old).wrapping_add(1); in_pkts_sub = __nv; __old };
                    }
                }
                if (in_pkts_sub) != 0 {
                    _prep_and_send_skb((core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff), ep, metadata, ucp, (((&raw mut (hdr_data))) as *mut ipa_header_data_s), (((&raw mut (in_pkts))) as *mut ipa_pkt_data_s), in_pkts_sub, aggr_payload_size, tot_pkts, (!(cksum_is_zero)));
                }
            }
        }
    } // label: process_done
    dev_kfree_skb_any(rx_skb);
}

// source line 5359
unsafe extern "C" fn ipa3_recycle_rx_wrapper(mut rx_pkt: *mut ipa3_rx_pkt_wrapper) {
    core::ptr::write_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).dma_addr)) as *mut u64, (0 as u64));
    INIT_LIST_HEAD((((&raw mut (*(rx_pkt)).link)) as *mut list_head));
    spin_lock_bh((((&raw mut (*((*(rx_pkt)).sys)).spinlock)) as *mut spinlock));
    list_add_tail((((&raw mut (*(rx_pkt)).link)) as *mut list_head), (((&raw mut (*((*(rx_pkt)).sys)).rcycl_list)) as *mut list_head));
    spin_unlock_bh((((&raw mut (*((*(rx_pkt)).sys)).spinlock)) as *mut spinlock));
}

// source line 5369
unsafe extern "C" fn ipa3_recycle_rx_page_wrapper(mut rx_pkt: *mut ipa3_rx_pkt_wrapper) {
    let mut rx_page: ipa_rx_page_data = (*(rx_pkt)).page_data;
    if (rx_page).is_tmp_alloc {
        kmem_cache_free((*(ipa3_ctx)).rx_pkt_wrapper_cache, ((rx_pkt) as *mut core::ffi::c_void));
    }
}

// source line 5390
unsafe extern "C" fn handle_skb_completion(mut notify: *mut gsi_chan_xfer_notify, mut update_truesize: bool, mut rx_pkt_ptr: *mut *mut ipa3_rx_pkt_wrapper) -> *mut sk_buff {
    let mut rx_pkt: *mut ipa3_rx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rx_pkt_wrapper);
    let mut tmp: *mut ipa3_rx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rx_pkt_wrapper);
    let mut rx_skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut next_skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut head: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut sys: *mut ipa3_sys_context = (((*(notify)).chan_user_data) as *mut ipa3_sys_context);
    rx_pkt = (((*(notify)).xfer_user_data) as *mut ipa3_rx_pkt_wrapper);
    if !(rx_pkt_ptr).is_null() {
        (*(rx_pkt_ptr)) = rx_pkt;
    }
    spin_lock_bh((((&raw mut (*((*(rx_pkt)).sys)).spinlock)) as *mut spinlock));
    { let __lp = ((&raw mut (*((*(rx_pkt)).sys)).len)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    spin_unlock_bh((((&raw mut (*((*(rx_pkt)).sys)).spinlock)) as *mut spinlock));
    if ((*(notify)).bytes_xfered) != 0 {
        (*(rx_pkt)).len = (((*(notify)).bytes_xfered) as u32);
    }
    if (((((((*(notify)).evt_id) == ((((4 as i32)) as u32)))) || (((((*(sys)).skip_eot) as i32)) != 0))) && ((((*((*(sys)).ep)).client) == ((((35 as i32)) as u32))))) {
        dma_unmap_single_attrs((*(ipa3_ctx)).pdev, core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).dma_addr)) as *const u64), (((*(sys)).rx_buff_sz) as u64), (((2 as i32)) as u32), (0 as u64));
        (((*(sys)).free_skb).unwrap_unchecked())(core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).skb)) as *const *mut sk_buff));
        (((*(sys)).free_rx_wrapper).unwrap_unchecked())(rx_pkt);
        { let __lp = ((&raw mut (*(sys)).eob_drop_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        if (((*(notify)).evt_id) == ((((4 as i32)) as u32))) {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d EOB event on WAN consumer channel, drop\n\0".as_ptr()) as *const u8), ((b"handle_skb_completion\0".as_ptr()) as *const u8), (5424 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d EOB event on WAN consumer channel, drop\n\0".as_ptr()) as *const u8), ((b"handle_skb_completion\0".as_ptr()) as *const u8), (5424 as i32));
                        }
                    }
                }
            }
            (*(sys)).skip_eot = ((1 as i32)) != 0;
        } else {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Reset skip eot flag.\n\0".as_ptr()) as *const u8), ((b"handle_skb_completion\0".as_ptr()) as *const u8), (5427 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Reset skip eot flag.\n\0".as_ptr()) as *const u8), ((b"handle_skb_completion\0".as_ptr()) as *const u8), (5427 as i32));
                        }
                    }
                }
            }
            (*(sys)).skip_eot = ((0 as i32)) != 0;
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    rx_skb = core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).skb)) as *const *mut sk_buff);
    skb_set_tail_pointer(rx_skb, (((*(rx_pkt)).len) as i32));
    (*(rx_skb)).len = (*(rx_pkt)).len;
    if update_truesize {
        (*((((((&raw mut (*(rx_skb)).cb)) as *mut u8)) as *mut u32))) = (*(rx_skb)).len;
        (*(rx_skb)).truesize = (((((((*(rx_pkt)).len) as u64)).wrapping_add((232u64)))) as u32);
    }
    if (((((*(notify)).veid) as i32)) >= ((17 as i32))) {
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_dp_49();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    head = (((((((&raw mut (*((*(rx_pkt)).sys)).pending_pkts)) as *mut list_head)).wrapping_offset(((*(notify)).veid) as isize))) as *mut list_head);
    INIT_LIST_HEAD((((&raw mut (*(rx_pkt)).link)) as *mut list_head));
    list_add_tail((((&raw mut (*(rx_pkt)).link)) as *mut list_head), head);
    if (((((((*(notify)).evt_id) == ((((2 as i32)) as u32)))) || ((((*((*(sys)).ep)).client) == ((((33 as i32)) as u32)))))) || ((((*((*(sys)).ep)).client) == ((((127 as i32)) as u32))))) {
        {
            { { let __v: *mut ipa3_rx_pkt_wrapper = { {
}
((((((((*(head)).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rx_pkt_wrapper) }; rx_pkt = __v; __v }; { let __v: *mut ipa3_rx_pkt_wrapper = { {
}
(((((((((*(rx_pkt)).link).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rx_pkt_wrapper) }; tmp = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut ipa3_rx_pkt_wrapper = tmp; rx_pkt = __v; __v }; { let __v: *mut ipa3_rx_pkt_wrapper = { {
}
(((((((((*(tmp)).link).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rx_pkt_wrapper) }; tmp = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(rx_pkt)).link)) as *mut list_head)) as *const list_head), ((head) as *const list_head))) != 0))) { break '__kf_loop_1; }
                rx_skb = core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).skb)) as *const *mut sk_buff);
                list_del((((&raw mut (*(rx_pkt)).link)) as *mut list_head));
                dma_unmap_single_attrs((*(ipa3_ctx)).pdev, core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).dma_addr)) as *const u64), (((*(sys)).rx_buff_sz) as u64), (((2 as i32)) as u32), (0 as u64));
                (((*(sys)).free_rx_wrapper).unwrap_unchecked())(rx_pkt);
                if !(next_skb).is_null() {
                    (*(((skb_end_pointer(((rx_skb) as *const sk_buff))) as *mut skb_shared_info))).frag_list = next_skb;
                    { let __lp = ((&raw mut (*(rx_skb)).len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(next_skb)).len); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (*(rx_skb)).data_len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(next_skb)).len); *__lp = __nv; __nv };
                }
                next_skb = rx_skb;
            }
        }
    } else {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    return rx_skb;
}

// source line 5489
unsafe extern "C" fn handle_page_completion(mut notify: *mut gsi_chan_xfer_notify, mut update_truesize: bool) -> *mut sk_buff {
    let mut rx_pkt: *mut ipa3_rx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rx_pkt_wrapper);
    let mut tmp: *mut ipa3_rx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rx_pkt_wrapper);
    let mut rx_skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut head: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut sys: *mut ipa3_sys_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_sys_context);
    let mut rx_page: ipa_rx_page_data = core::mem::zeroed::<ipa_rx_page_data>();
    let mut size: i32 = 0 as i32;
    sys = (((*(notify)).chan_user_data) as *mut ipa3_sys_context);
    rx_pkt = (((*(notify)).xfer_user_data) as *mut ipa3_rx_pkt_wrapper);
    rx_page = (*(rx_pkt)).page_data;
    spin_lock_bh((((&raw mut (*((*(rx_pkt)).sys)).spinlock)) as *mut spinlock));
    { let __lp = ((&raw mut (*((*(rx_pkt)).sys)).len)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    spin_unlock_bh((((&raw mut (*((*(rx_pkt)).sys)).spinlock)) as *mut spinlock));
    if core::hint::likely(((*(notify)).bytes_xfered) != 0) {
        (*(rx_pkt)).data_len = (((*(notify)).bytes_xfered) as u32);
    } else {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"handle_page_completion\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d unexpected 0 byte_xfered\n\0".as_ptr()) as *const u8), ((b"handle_page_completion\0".as_ptr()) as *const u8), (5510 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d unexpected 0 byte_xfered\n\0".as_ptr()) as *const u8), ((b"handle_page_completion\0".as_ptr()) as *const u8), (5510 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d unexpected 0 byte_xfered\n\0".as_ptr()) as *const u8), ((b"handle_page_completion\0".as_ptr()) as *const u8), (5510 as i32));
                    }
                }
            }
        }
        (*(rx_pkt)).data_len = (*(rx_pkt)).len;
    }
    if (((((*(notify)).veid) as i32)) >= ((17 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d notify->veid > GSI_VEID_MAX\n\0".as_ptr()) as *const u8), ((b"handle_page_completion\0".as_ptr()) as *const u8), (5515 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d notify->veid > GSI_VEID_MAX\n\0".as_ptr()) as *const u8), ((b"handle_page_completion\0".as_ptr()) as *const u8), (5515 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d notify->veid > GSI_VEID_MAX\n\0".as_ptr()) as *const u8), ((b"handle_page_completion\0".as_ptr()) as *const u8), (5515 as i32));
                    }
                }
            }
        }
        if (!((rx_page).is_tmp_alloc)) {
            init_page_count((rx_page).page);
            spin_lock_bh((((&raw mut (*((*((*(rx_pkt)).sys)).common_sys)).spinlock)) as *mut spinlock));
            list_add((((&raw mut (*(rx_pkt)).link)) as *mut list_head), (((&raw mut (*((*((*(rx_pkt)).sys)).page_recycle_repl)).page_repl_head)) as *mut list_head));
            spin_unlock_bh((((&raw mut (*((*((*(rx_pkt)).sys)).common_sys)).spinlock)) as *mut spinlock));
        } else {
            dma_unmap_page_attrs((*(ipa3_ctx)).pdev, (rx_page).dma_addr, (((*(rx_pkt)).len) as u64), (((2 as i32)) as u32), (0 as u64));
            __free_pages(((*(rx_pkt)).page_data).page, ((*(rx_pkt)).page_data).page_order);
        }
        (((*((*(rx_pkt)).sys)).free_rx_wrapper).unwrap_unchecked())(rx_pkt);
        { let __lp = ((&raw mut ((*(ipa3_ctx)).stats).rx_page_drop_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    head = (((((((&raw mut (*((*(rx_pkt)).sys)).pending_pkts)) as *mut list_head)).wrapping_offset(((*(notify)).veid) as isize))) as *mut list_head);
    INIT_LIST_HEAD((((&raw mut (*(rx_pkt)).link)) as *mut list_head));
    list_add_tail((((&raw mut (*(rx_pkt)).link)) as *mut list_head), head);
    if (((((*(notify)).evt_id) == ((((2 as i32)) as u32)))) || ((((*((*(sys)).ep)).client) == ((((33 as i32)) as u32))))) {
        rx_skb = alloc_skb((0 as u32), (2080 as u32));
        if core::hint::unlikely((!(!(rx_skb).is_null()))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d skb alloc failure, free all pending pages\n\0".as_ptr()) as *const u8), ((b"handle_page_completion\0".as_ptr()) as *const u8), (5543 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d skb alloc failure, free all pending pages\n\0".as_ptr()) as *const u8), ((b"handle_page_completion\0".as_ptr()) as *const u8), (5543 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d skb alloc failure, free all pending pages\n\0".as_ptr()) as *const u8), ((b"handle_page_completion\0".as_ptr()) as *const u8), (5543 as i32));
                        }
                    }
                }
            }
            {
                { { let __v: *mut ipa3_rx_pkt_wrapper = { {
}
((((((((*(head)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rx_pkt_wrapper) }; rx_pkt = __v; __v }; { let __v: *mut ipa3_rx_pkt_wrapper = { {
}
(((((((((*(rx_pkt)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rx_pkt_wrapper) }; tmp = __v; __v } };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut ipa3_rx_pkt_wrapper = tmp; rx_pkt = __v; __v }; { let __v: *mut ipa3_rx_pkt_wrapper = { {
}
(((((((((*(tmp)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rx_pkt_wrapper) }; tmp = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(rx_pkt)).link)) as *mut list_head)) as *const list_head), ((head) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    rx_page = (*(rx_pkt)).page_data;
                    size = (((*(rx_pkt)).data_len) as i32);
                    list_del_init((((&raw mut (*(rx_pkt)).link)) as *mut list_head));
                    if (!((rx_page).is_tmp_alloc)) {
                        init_page_count((rx_page).page);
                        spin_lock_bh((((&raw mut (*((*((*(rx_pkt)).sys)).common_sys)).spinlock)) as *mut spinlock));
                        list_add((((&raw mut (*(rx_pkt)).link)) as *mut list_head), (((&raw mut (*((*((*(rx_pkt)).sys)).page_recycle_repl)).page_repl_head)) as *mut list_head));
                        spin_unlock_bh((((&raw mut (*((*((*(rx_pkt)).sys)).common_sys)).spinlock)) as *mut spinlock));
                    } else {
                        dma_unmap_page_attrs((*(ipa3_ctx)).pdev, (rx_page).dma_addr, (((*(rx_pkt)).len) as u64), (((2 as i32)) as u32), (0 as u64));
                        __free_pages(((*(rx_pkt)).page_data).page, ((*(rx_pkt)).page_data).page_order);
                    }
                    (((*((*(rx_pkt)).sys)).free_rx_wrapper).unwrap_unchecked())(rx_pkt);
                }
            }
            { let __lp = ((&raw mut ((*(ipa3_ctx)).stats).rx_page_drop_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        }
        {
            { { let __v: *mut ipa3_rx_pkt_wrapper = { {
}
((((((((*(head)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rx_pkt_wrapper) }; rx_pkt = __v; __v }; { let __v: *mut ipa3_rx_pkt_wrapper = { {
}
(((((((((*(rx_pkt)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rx_pkt_wrapper) }; tmp = __v; __v } };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut ipa3_rx_pkt_wrapper = tmp; rx_pkt = __v; __v }; { let __v: *mut ipa3_rx_pkt_wrapper = { {
}
(((((((((*(tmp)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rx_pkt_wrapper) }; tmp = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(rx_pkt)).link)) as *mut list_head)) as *const list_head), ((head) as *const list_head))) != 0))) { break '__kf_loop_2; }
                rx_page = (*(rx_pkt)).page_data;
                size = (((*(rx_pkt)).data_len) as i32);
                list_del_init((((&raw mut (*(rx_pkt)).link)) as *mut list_head));
                if (rx_page).is_tmp_alloc {
                    dma_unmap_page_attrs((*(ipa3_ctx)).pdev, (rx_page).dma_addr, (((*(rx_pkt)).len) as u64), (((2 as i32)) as u32), (0 as u64));
                } else {
                    spin_lock_bh((((&raw mut (*((*((*(rx_pkt)).sys)).common_sys)).spinlock)) as *mut spinlock));
                    list_add_tail((((&raw mut (*(rx_pkt)).link)) as *mut list_head), (((&raw mut (*((*((*(rx_pkt)).sys)).page_recycle_repl)).page_repl_head)) as *mut list_head));
                    spin_unlock_bh((((&raw mut (*((*((*(rx_pkt)).sys)).common_sys)).spinlock)) as *mut spinlock));
                    dma_sync_single_for_cpu((*(ipa3_ctx)).pdev, (rx_page).dma_addr, (((*(rx_pkt)).len) as u64), (((2 as i32)) as u32));
                }
                (((*((*(rx_pkt)).sys)).free_rx_wrapper).unwrap_unchecked())(rx_pkt);
                skb_add_rx_frag(rx_skb, (((*(((skb_end_pointer(((rx_skb) as *const sk_buff))) as *mut skb_shared_info))).nr_frags) as i32), (rx_page).page, (0 as i32), size, (((((4096 as u64)) << (((rx_page).page_order) as u32))) as u32));
                trace_handle_page_completion((rx_page).page, rx_skb, (*(notify)).bytes_xfered, (rx_page).is_tmp_alloc, (*((*(sys)).ep)).client);
            }
        }
    } else {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    return rx_skb;
}

// source line 5601
unsafe extern "C" fn ipa3_wq_rx_common(mut sys: *mut ipa3_sys_context, mut notify: *mut gsi_chan_xfer_notify) {
    let mut rx_pkt: *mut ipa3_rx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rx_pkt_wrapper);
    let mut rx_skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    if (!(!(notify).is_null())) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_wq_rx_common\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d gsi_chan_xfer_notify is null\n\0".as_ptr()) as *const u8), ((b"ipa3_wq_rx_common\0".as_ptr()) as *const u8), (5609 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d gsi_chan_xfer_notify is null\n\0".as_ptr()) as *const u8), ((b"ipa3_wq_rx_common\0".as_ptr()) as *const u8), (5609 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d gsi_chan_xfer_notify is null\n\0".as_ptr()) as *const u8), ((b"ipa3_wq_rx_common\0".as_ptr()) as *const u8), (5609 as i32));
                    }
                }
            }
        }
        return;
    }
    rx_skb = handle_skb_completion(notify, ((1 as i32)) != 0, (((&raw mut (rx_pkt))) as *mut *mut ipa3_rx_pkt_wrapper));
    if !(rx_skb).is_null() {
        (((*((*(rx_pkt)).sys)).pyld_hdlr).unwrap_unchecked())(rx_skb, (*(rx_pkt)).sys);
        (((*((*(rx_pkt)).sys)).repl_hdlr).unwrap_unchecked())((*(rx_pkt)).sys);
    }
}

// source line 5621
unsafe extern "C" fn ipa3_rx_napi_chain(mut sys: *mut ipa3_sys_context, mut notify: *mut gsi_chan_xfer_notify, mut num: u32) {
    let mut wan_def_sys: *mut ipa3_sys_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_sys_context);
    let mut i: i32 = 0 as i32;
    let mut ipa_ep_idx: i32 = 0 as i32;
    let mut rx_skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut first_skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut prev_skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut second_skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    if (((*((*(sys)).ep)).client) != ((((95 as i32)) as u32))) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (num))) { break '__kf_loop_1; }
                if (!((*(ipa3_ctx)).ipa_wan_skb_page)) {
                    rx_skb = handle_skb_completion(((((notify).wrapping_offset((i) as isize))) as *mut gsi_chan_xfer_notify), ((0 as i32)) != 0, (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut ipa3_rx_pkt_wrapper));
                } else {
                    rx_skb = handle_page_completion(((((notify).wrapping_offset((i) as isize))) as *mut gsi_chan_xfer_notify), ((0 as i32)) != 0);
                }
                if !(rx_skb).is_null() {
                    if (!(!(first_skb).is_null())) {
                        first_skb = rx_skb;
                    } else {
                        if (!(!(second_skb).is_null())) {
                            second_skb = rx_skb;
                            (*(((skb_end_pointer(((first_skb) as *const sk_buff))) as *mut skb_shared_info))).frag_list = second_skb;
                        } else {
                            if !(prev_skb).is_null() {
                                (*(prev_skb)).next = rx_skb;
                            }
                        }
                    }
                    prev_skb = rx_skb;
                    trace_ipa3_rx_napi_chain(first_skb, prev_skb, rx_skb);
                }
            }
        }
        if !(prev_skb).is_null() {
            (*(((skb_end_pointer(((prev_skb) as *const sk_buff))) as *mut skb_shared_info))).frag_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
            (((*(sys)).pyld_hdlr).unwrap_unchecked())(first_skb, sys);
        }
    } else {
        if (!((*(ipa3_ctx)).ipa_wan_skb_page)) {
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < (num))) { break '__kf_loop_2; }
                    rx_skb = handle_skb_completion(((((notify).wrapping_offset((i) as isize))) as *mut gsi_chan_xfer_notify), ((0 as i32)) != 0, (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut ipa3_rx_pkt_wrapper));
                    if !(rx_skb).is_null() {
                        (((*(sys)).pyld_hdlr).unwrap_unchecked())(rx_skb, sys);
                        ipa_ep_idx = ipa_get_ep_mapping((((35 as i32)) as u32));
                        if ((ipa_ep_idx) == (((1 as i32)).wrapping_neg())) {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa3_rx_napi_chain\0".as_ptr()) as *const u8), (5679 as i32)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa3_rx_napi_chain\0".as_ptr()) as *const u8), (5679 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa3_rx_napi_chain\0".as_ptr()) as *const u8), (5679 as i32));
                                        }
                                    }
                                }
                            }
                            return;
                        }
                        wan_def_sys = ((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))).sys;
                        (((*(wan_def_sys)).repl_hdlr).unwrap_unchecked())(wan_def_sys);
                        (((*(sys)).repl_hdlr).unwrap_unchecked())(sys);
                    }
                }
            }
        } else {
            {
                i = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < (num))) { break '__kf_loop_3; }
                    rx_skb = handle_page_completion(((((notify).wrapping_offset((i) as isize))) as *mut gsi_chan_xfer_notify), ((0 as i32)) != 0);
                    if !(rx_skb).is_null() {
                        if (!(!(first_skb).is_null())) {
                            first_skb = rx_skb;
                        } else {
                            if (!(!(second_skb).is_null())) {
                                second_skb = rx_skb;
                                (*(((skb_end_pointer(((first_skb) as *const sk_buff))) as *mut skb_shared_info))).frag_list = second_skb;
                            } else {
                                if !(prev_skb).is_null() {
                                    (*(prev_skb)).next = rx_skb;
                                }
                            }
                        }
                        prev_skb = rx_skb;
                        trace_ipa3_rx_napi_chain(first_skb, prev_skb, rx_skb);
                    }
                }
            }
            if !(prev_skb).is_null() {
                (*(((skb_end_pointer(((prev_skb) as *const sk_buff))) as *mut skb_shared_info))).frag_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                (((*(sys)).pyld_hdlr).unwrap_unchecked())(first_skb, sys);
            }
        }
    }
}

// source line 5718
unsafe extern "C" fn ipa3_wlan_wq_rx_common(mut sys: *mut ipa3_sys_context, mut notify: *mut gsi_chan_xfer_notify) {
    let mut rx_pkt_expected: *mut ipa3_rx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rx_pkt_wrapper);
    let mut rx_skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    rx_pkt_expected = (((*(notify)).xfer_user_data) as *mut ipa3_rx_pkt_wrapper);
    { let __lp = ((&raw mut (*(sys)).len)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    if ((*(notify)).bytes_xfered) != 0 {
        (*(rx_pkt_expected)).len = (((*(notify)).bytes_xfered) as u32);
    }
    rx_skb = core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt_expected) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).skb)) as *const *mut sk_buff);
    skb_set_tail_pointer(rx_skb, (((*(rx_pkt_expected)).len) as i32));
    (*(rx_skb)).len = (*(rx_pkt_expected)).len;
    (*(rx_skb)).truesize = (((((((*(rx_pkt_expected)).len) as u64)).wrapping_add((232u64)))) as u32);
    { let __lp = ((&raw mut ((*((*(sys)).ep)).wstats).tx_pkts_rcvd)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if (((*(sys)).len) <= ((((5 as i32)) as u32))) {
        ipa_free_skb(((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt_expected) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data));
        { let __lp = ((&raw mut ((*((*(sys)).ep)).wstats).tx_pkts_dropped)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        { let __lp = ((&raw mut ((*((*(sys)).ep)).wstats).tx_pkts_sent)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        (((*((*(sys)).ep)).client_notify).unwrap_unchecked())((*((*(sys)).ep)).r#priv, (0 as u32), ((((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt_expected) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)) as u64));
    }
    ipa3_replenish_wlan_rx_cache(sys);
}

// source line 5747
unsafe extern "C" fn ipa3_dma_memcpy_notify(mut sys: *mut ipa3_sys_context) {
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ENTER.\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_memcpy_notify\0".as_ptr()) as *const u8), (5749 as i32));
            }
        }
    }
    if core::hint::unlikely((list_empty((((((&raw mut (*(sys)).head_desc_list)) as *mut list_head)) as *const list_head))) != 0) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d descriptor list is empty!\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_memcpy_notify\0".as_ptr()) as *const u8), (5751 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d descriptor list is empty!\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_memcpy_notify\0".as_ptr()) as *const u8), (5751 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d descriptor list is empty!\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_memcpy_notify\0".as_ptr()) as *const u8), (5751 as i32));
                    }
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_dp_50();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return;
    }
    (((*((*(sys)).ep)).client_notify).unwrap_unchecked())((*((*(sys)).ep)).r#priv, (0 as u32), (0 as u64));
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_memcpy_notify\0".as_ptr()) as *const u8), (5756 as i32));
            }
        }
    }
}

// source line 5759
unsafe extern "C" fn ipa3_wq_rx_avail(mut work: *mut work_struct) {
    let mut rx_pkt: *mut ipa3_rx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rx_pkt_wrapper);
    let mut sys: *mut ipa3_sys_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_sys_context);
    rx_pkt = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rx_pkt_wrapper) };
    { let mut __ret_warn_on: i32 = ((core::hint::unlikely((!((!(((rx_pkt) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rx_pkt_wrapper))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"rx pkt is null\0".as_ptr()) as *const u8));
    __kabi_asm_ipam_ipa_dp_51();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    sys = (*(rx_pkt)).sys;
    ipa3_wq_rx_common(sys, (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_chan_xfer_notify));
}

// source line 5770
unsafe extern "C" fn ipa3_odu_rx_pyld_hdlr(mut rx_skb: *mut sk_buff, mut sys: *mut ipa3_sys_context) -> i32 {
    if ((*((*(sys)).ep)).client_notify).is_some() {
        (((*((*(sys)).ep)).client_notify).unwrap_unchecked())((*((*(sys)).ep)).r#priv, (0 as u32), ((rx_skb) as u64));
    } else {
        dev_kfree_skb_any(rx_skb);
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"client notify is null\0".as_ptr()) as *const u8));
    __kabi_asm_ipam_ipa_dp_52();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    }
    return (0 as i32);
}

// source line 5784
unsafe extern "C" fn ipa3_odl_dpl_rx_pyld_hdlr(mut rx_skb: *mut sk_buff, mut sys: *mut ipa3_sys_context) -> i32 {
    if ({ let mut __ret_warn_on: i32 = (((!((!((!(((*((*(sys)).ep)).client_notify).is_some()))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"sys->ep->client_notify is NULL\n\0".as_ptr()) as *const u8));
    __kabi_asm_ipam_ipa_dp_53();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        dev_kfree_skb_any(rx_skb);
    } else {
        (((*((*(sys)).ep)).client_notify).unwrap_unchecked())((*((*(sys)).ep)).r#priv, (0 as u32), ((rx_skb) as u64));
        ipa3_skb_recycle(rx_skb);
    }
    return (0 as i32);
}

// source line 5798
unsafe extern "C" fn ipa3_free_rx_wrapper(mut rk_pkt: *mut ipa3_rx_pkt_wrapper) {
    kmem_cache_free((*(ipa3_ctx)).rx_pkt_wrapper_cache, ((rk_pkt) as *mut core::ffi::c_void));
}

// source line 5803
unsafe extern "C" fn ipa3_set_aggr_limit(mut r#in: *mut ipa_sys_connect_params, mut sys: *mut ipa3_sys_context) {
    let mut aggr_byte_limit: *mut u32 = (((&raw mut (((*(r#in)).ipa_ep_cfg).aggr).aggr_byte_limit)) as *mut u32);
    let mut adjusted_sz: u32 = 0 as u32;
    if (*(ipa3_ctx)).ipa_wan_skb_page {
        {
            { {
}
_printk(((b"\x013ipa %s:%d set rx_buff_sz config from netmngr %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_set_aggr_limit\0".as_ptr()) as *const u8), (5811 as i32), (((*(sys)).buff_size) as u64)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d set rx_buff_sz config from netmngr %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_set_aggr_limit\0".as_ptr()) as *const u8), (5811 as i32), (((*(sys)).buff_size) as u64));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d set rx_buff_sz config from netmngr %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_set_aggr_limit\0".as_ptr()) as *const u8), (5811 as i32), (((*(sys)).buff_size) as u64));
                    }
                }
            }
        }
        (*(sys)).rx_buff_sz = (((((((*(sys)).buff_size) as u64)).wrapping_sub((((((((((((((*(sys)).buff_size).wrapping_add((({ let mut __UNIQUE_ID_x__1018: i32 = (32 as i32);
let mut __UNIQUE_ID_y__1019: i32 = (64 as i32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1018) > (__UNIQUE_ID_y__1019)) { __UNIQUE_ID_x__1018 } else { __UNIQUE_ID_y__1019 }) }) as u32)))).wrapping_add((63 as u32)))) & ((!((63 as u32)))))) as u64)).wrapping_add((320 as u64)))).wrapping_sub((((*(sys)).buff_size) as u64)))))) as u32);
        (*(aggr_byte_limit)) = { let __a: u32 = (((*(aggr_byte_limit))).wrapping_sub((((1500 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    } else {
        adjusted_sz = ipa_adjust_ra_buff_base_sz((*(aggr_byte_limit)));
        {
            { {
}
_printk(((b"\x013ipa %s:%d get close-by %u\n\0".as_ptr()) as *const u8), ((b"ipa3_set_aggr_limit\0".as_ptr()) as *const u8), (5816 as i32), adjusted_sz) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d get close-by %u\n\0".as_ptr()) as *const u8), ((b"ipa3_set_aggr_limit\0".as_ptr()) as *const u8), (5816 as i32), adjusted_sz);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d get close-by %u\n\0".as_ptr()) as *const u8), ((b"ipa3_set_aggr_limit\0".as_ptr()) as *const u8), (5816 as i32), adjusted_sz);
                    }
                }
            }
        }
        {
            { {
}
_printk(((b"\x013ipa %s:%d set default rx_buff_sz %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_set_aggr_limit\0".as_ptr()) as *const u8), (5818 as i32), ((((adjusted_sz) as u64)).wrapping_sub(((((((((((((adjusted_sz).wrapping_add((({ let mut __UNIQUE_ID_x__1021: i32 = (32 as i32);
let mut __UNIQUE_ID_y__1022: i32 = (64 as i32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1021) > (__UNIQUE_ID_y__1022)) { __UNIQUE_ID_x__1021 } else { __UNIQUE_ID_y__1022 }) }) as u32)))).wrapping_add((63 as u32)))) & ((!((63 as u32)))))) as u64)).wrapping_add((320 as u64)))).wrapping_sub(((adjusted_sz) as u64)))))) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d set default rx_buff_sz %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_set_aggr_limit\0".as_ptr()) as *const u8), (5818 as i32), ((((adjusted_sz) as u64)).wrapping_sub(((((((((((((adjusted_sz).wrapping_add((({ let mut __UNIQUE_ID_x__1024: i32 = (32 as i32);
let mut __UNIQUE_ID_y__1025: i32 = (64 as i32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1024) > (__UNIQUE_ID_y__1025)) { __UNIQUE_ID_x__1024 } else { __UNIQUE_ID_y__1025 }) }) as u32)))).wrapping_add((63 as u32)))) & ((!((63 as u32)))))) as u64)).wrapping_add((320 as u64)))).wrapping_sub(((adjusted_sz) as u64))))));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d set default rx_buff_sz %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_set_aggr_limit\0".as_ptr()) as *const u8), (5818 as i32), ((((adjusted_sz) as u64)).wrapping_sub(((((((((((((adjusted_sz).wrapping_add((({ let mut __UNIQUE_ID_x__1027: i32 = (32 as i32);
let mut __UNIQUE_ID_y__1028: i32 = (64 as i32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1027) > (__UNIQUE_ID_y__1028)) { __UNIQUE_ID_x__1027 } else { __UNIQUE_ID_y__1028 }) }) as u32)))).wrapping_add((63 as u32)))) & ((!((63 as u32)))))) as u64)).wrapping_add((320 as u64)))).wrapping_sub(((adjusted_sz) as u64))))));
                    }
                }
            }
        }
        (*(sys)).rx_buff_sz = ((((((adjusted_sz) as u64)).wrapping_sub(((((((((((((adjusted_sz).wrapping_add((({ let mut __UNIQUE_ID_x__1030: i32 = (32 as i32);
let mut __UNIQUE_ID_y__1031: i32 = (64 as i32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1030) > (__UNIQUE_ID_y__1031)) { __UNIQUE_ID_x__1030 } else { __UNIQUE_ID_y__1031 }) }) as u32)))).wrapping_add((63 as u32)))) & ((!((63 as u32)))))) as u64)).wrapping_add((320 as u64)))).wrapping_sub(((adjusted_sz) as u64)))))) as u32);
        (*(aggr_byte_limit)) = (if (((*(sys)).rx_buff_sz) < ((*(aggr_byte_limit)))) { { let __a: u32 = (((*(sys)).rx_buff_sz).wrapping_sub((((1500 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } } else { { let __a: u32 = (((*(aggr_byte_limit))).wrapping_sub((((1500 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } });
    }
    ((*((*(sys)).ep)).status).status_en = ((0 as i32)) != 0;
    if (((((*(r#in)).client) == ((((95 as i32)) as u32)))) || ((((((*(r#in)).client) == ((((35 as i32)) as u32)))) && ((((*(ipa3_ctx)).ipa_hw_type) <= ((((16 as i32)) as u32))))))) {
        (((*(r#in)).ipa_ep_cfg).aggr).aggr_hard_byte_limit_en = (((1 as i32)) as u32);
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d set aggr_limit %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_set_aggr_limit\0".as_ptr()) as *const u8), (5833 as i32), (((*(aggr_byte_limit))) as u64));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d set aggr_limit %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_set_aggr_limit\0".as_ptr()) as *const u8), (5833 as i32), (((*(aggr_byte_limit))) as u64));
                }
            }
        }
    }
}

// source line 5836
unsafe extern "C" fn ipa3_assign_policy(mut r#in: *mut ipa_sys_connect_params, mut sys: *mut ipa3_sys_context) -> i32 {
    let mut apps_wan_cons_agg_gro_flag: bool = false;
    let mut aggr_byte_limit: u64 = 0 as u64;
    if (((((*(r#in)).client) == ((((36 as i32)) as u32)))) || ((((*(r#in)).client) == ((((104 as i32)) as u32))))) {
        (*(sys)).policy = (0 as u32);
        (*(sys)).use_comm_evt_ring = ((0 as i32)) != 0;
        return (0 as i32);
    }
    if (((((*(r#in)).client) == ((((34 as i32)) as u32)))) || ((((*(r#in)).client) == ((((120 as i32)) as u32))))) {
        (*(sys)).policy = (0 as u32);
        if (((*(ipa3_ctx)).ipa_hw_type) >= ((((21 as i32)) as u32))) {
            (*(sys)).use_comm_evt_ring = ((0 as i32)) != 0;
        } else {
            (*(sys)).use_comm_evt_ring = ((1 as i32)) != 0;
        }
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            {
                __init_work((((&raw mut (*(sys)).work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*(sys)).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(sys)).work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*(sys)).work)) as *mut work_struct))).func = Some(ipa3_send_nop_desc);
            }
        }
        atomic_set((((&raw mut (*(sys)).workqueue_flushed)) as *mut atomic_t), (0 as i32));
        ((*((*(sys)).ep)).status).status_en = ((1 as i32)) != 0;
        ((*((*(sys)).ep)).status).status_ep = ((ipa_get_ep_mapping((((53 as i32)) as u32))) as u8);
        ((*((*(sys)).ep)).status).status_pkt_suppress = (((1 as i32)) as u8);
        return (0 as i32);
    }
    if (((((*(r#in)).client) == ((((44 as i32)) as u32)))) || ((((*(r#in)).client) == ((((46 as i32)) as u32))))) {
        (*(sys)).policy = (((1 as i32)) as u32);
        return (0 as i32);
    }
    apps_wan_cons_agg_gro_flag = (*(ipa3_ctx)).ipa_client_apps_wan_cons_agg_gro;
    aggr_byte_limit = (((((*(r#in)).ipa_ep_cfg).aggr).aggr_byte_limit) as u64);
    if (((((*(r#in)).client) < ((((134 as i32)) as u32)))) && ((((((*(r#in)).client) & ((((1 as i32)) as u32)))) == ((0 as u32))))) {
        if (*((*(sys)).ep)).skip_ep_cfg {
            (*(sys)).policy = (((2 as i32)) as u32);
            (*(sys)).use_comm_evt_ring = ((1 as i32)) != 0;
            atomic_set((((&raw mut (*(sys)).curr_polling_state)) as *mut atomic_t), (0 as i32));
        } else {
            (*(sys)).policy = (0 as u32);
            (*(sys)).use_comm_evt_ring = ((1 as i32)) != 0;
            {
                static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                {
                    __init_work((((&raw mut (*(sys)).work)) as *mut work_struct), (0 as i32));
                    (*((((&raw mut (*(sys)).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                    INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(sys)).work)) as *mut work_struct))).entry)) as *mut list_head));
                    (*((((&raw mut (*(sys)).work)) as *mut work_struct))).func = Some(ipa3_send_nop_desc);
                }
            }
            atomic_set((((&raw mut (*(sys)).workqueue_flushed)) as *mut atomic_t), (0 as i32));
        }
    } else {
        if (((((((((((*(r#in)).client) == ((((33 as i32)) as u32)))) || ((((*(r#in)).client) == ((((127 as i32)) as u32)))))) || ((((((*(r#in)).client) == ((((35 as i32)) as u32)))) || ((((*(r#in)).client) == ((((95 as i32)) as u32)))))))) || ((((*(r#in)).client) == ((((105 as i32)) as u32)))))) || ((((*(r#in)).client) == ((((121 as i32)) as u32))))) {
            ((*((*(sys)).ep)).status).status_en = ((1 as i32)) != 0;
            (*(sys)).policy = (((2 as i32)) as u32);
            {
                static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                {
                    __init_work((((&raw mut (*(sys)).work)) as *mut work_struct), (0 as i32));
                    (*((((&raw mut (*(sys)).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                    INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(sys)).work)) as *mut work_struct))).entry)) as *mut list_head));
                    (*((((&raw mut (*(sys)).work)) as *mut work_struct))).func = Some(ipa3_wq_handle_rx);
                }
            }
            {
                {
                    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                    {
                        __init_work((((&raw mut (*((((&raw mut (*(sys)).switch_to_intr_work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                        (*((((&raw mut (*((((&raw mut (*(sys)).switch_to_intr_work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(sys)).switch_to_intr_work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                        (*((((&raw mut (*((((&raw mut (*(sys)).switch_to_intr_work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(ipa3_switch_to_intr_rx_work_func);
                    }
                }
                timer_init_key((((&raw mut (*((((&raw mut (*(sys)).switch_to_intr_work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
            }
            {
                {
                    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                    {
                        __init_work((((&raw mut (*((((&raw mut (*(sys)).replenish_rx_work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                        (*((((&raw mut (*((((&raw mut (*(sys)).replenish_rx_work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(sys)).replenish_rx_work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                        (*((((&raw mut (*((((&raw mut (*(sys)).replenish_rx_work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(ipa3_replenish_rx_work_func);
                    }
                }
                timer_init_key((((&raw mut (*((((&raw mut (*(sys)).replenish_rx_work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
            }
            atomic_set((((&raw mut (*(sys)).curr_polling_state)) as *mut atomic_t), (0 as i32));
            (*(sys)).rx_buff_sz = (((((((8192 as i32)) as u64)).wrapping_sub((((((((((((((8192 as i32)).wrapping_add({ let mut __UNIQUE_ID_x__1033: i32 = (32 as i32);
let mut __UNIQUE_ID_y__1034: i32 = (64 as i32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1033) > (__UNIQUE_ID_y__1034)) { __UNIQUE_ID_x__1033 } else { __UNIQUE_ID_y__1034 }) }))).wrapping_add((63 as i32)))) & ((!((63 as i32)))))) as u64)).wrapping_add((320 as u64)))).wrapping_sub((((8192 as i32)) as u64)))))) as u32);
            (*(sys)).get_skb = Some(ipa3_get_skb_ipa_rx);
            (*(sys)).free_skb = Some(ipa_free_skb_rx);
            if (((((*(r#in)).client) == ((((127 as i32)) as u32)))) || ((((*(r#in)).client) == ((((95 as i32)) as u32))))) {
                (((*(r#in)).ipa_ep_cfg).aggr).aggr = (((5 as i32)) as u32);
            } else {
                (((*(r#in)).ipa_ep_cfg).aggr).aggr = (((4 as i32)) as u32);
            }
            if (((((*(r#in)).client) == ((((33 as i32)) as u32)))) || ((((*(r#in)).client) == ((((127 as i32)) as u32))))) {
                {
                    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                    {
                        __init_work((((&raw mut (*(sys)).repl_work)) as *mut work_struct), (0 as i32));
                        (*((((&raw mut (*(sys)).repl_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(sys)).repl_work)) as *mut work_struct))).entry)) as *mut list_head));
                        (*((((&raw mut (*(sys)).repl_work)) as *mut work_struct))).func = Some(ipa3_wq_repl_rx);
                    }
                }
                (*(sys)).pyld_hdlr = Some(ipa3_lan_rx_pyld_hdlr);
                (*(sys)).repl_hdlr = Some(ipa3_replenish_rx_cache_recycle);
                (*(sys)).free_rx_wrapper = Some(ipa3_recycle_rx_wrapper);
                (*(sys)).rx_pool_sz = (*(ipa3_ctx)).lan_rx_ring_size;
                (((*(r#in)).ipa_ep_cfg).aggr).aggr_en = (((1 as i32)) as u32);
                (((*(r#in)).ipa_ep_cfg).aggr).aggr_byte_limit = (((6 as i32)) as u32);
                (((*(r#in)).ipa_ep_cfg).aggr).aggr_pkt_limit = (0 as u32);
                (((*(r#in)).ipa_ep_cfg).aggr).aggr_time_limit = (((500 as i32)) as u32);
                if (((*(r#in)).client) == ((((127 as i32)) as u32))) {
                    (((*(r#in)).ipa_ep_cfg).aggr).aggr_coal_l2 = ((1 as i32)) != 0;
                    (((*(r#in)).ipa_ep_cfg).aggr).aggr_hard_byte_limit_en = (((1 as i32)) as u32);
                }
            } else {
                if (((((((*(r#in)).client) == ((((35 as i32)) as u32)))) || ((((*(r#in)).client) == ((((95 as i32)) as u32)))))) || ((((*(r#in)).client) == ((((121 as i32)) as u32))))) {
                    (((*(r#in)).ipa_ep_cfg).aggr).aggr_en = (((1 as i32)) as u32);
                    if (!((*(r#in)).ext_ioctl_v2)) {
                        (((*(r#in)).ipa_ep_cfg).aggr).aggr_time_limit = (((500 as i32)) as u32);
                    }
                    if ((((((((*(ipa3_ctx)).ipa_wan_skb_page) as i32)) != 0) && (!((*(r#in)).napi_obj).is_null()))) || ((((*(r#in)).client) == ((((121 as i32)) as u32))))) {
                        {
                            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                            {
                                __init_work((((&raw mut (*(sys)).repl_work)) as *mut work_struct), (0 as i32));
                                (*((((&raw mut (*(sys)).repl_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(sys)).repl_work)) as *mut work_struct))).entry)) as *mut list_head));
                                (*((((&raw mut (*(sys)).repl_work)) as *mut work_struct))).func = Some(ipa3_wq_page_repl);
                            }
                        }
                        (*(sys)).pyld_hdlr = Some(ipa3_wan_rx_pyld_hdlr);
                        (*(sys)).free_rx_wrapper = Some(ipa3_recycle_rx_page_wrapper);
                        (*(sys)).repl_hdlr = Some(ipa3_replenish_rx_page_recycle);
                        (*(sys)).rx_pool_sz = (*(ipa3_ctx)).wan_rx_ring_size;
                    } else {
                        {
                            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                            {
                                __init_work((((&raw mut (*(sys)).repl_work)) as *mut work_struct), (0 as i32));
                                (*((((&raw mut (*(sys)).repl_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(sys)).repl_work)) as *mut work_struct))).entry)) as *mut list_head));
                                (*((((&raw mut (*(sys)).repl_work)) as *mut work_struct))).func = Some(ipa3_wq_repl_rx);
                            }
                        }
                        (*(sys)).pyld_hdlr = Some(ipa3_wan_rx_pyld_hdlr);
                        (*(sys)).free_rx_wrapper = Some(ipa3_free_rx_wrapper);
                        (*(sys)).rx_pool_sz = (*(ipa3_ctx)).wan_rx_ring_size;
                        if ((nr_cpu_ids) > ((((1 as i32)) as u32))) {
                            (*(sys)).repl_hdlr = Some(ipa3_fast_replenish_rx_cache);
                        } else {
                            (*(sys)).repl_hdlr = Some(ipa3_replenish_rx_cache);
                        }
                        if ((!((*(r#in)).napi_obj).is_null()) && (((((*(r#in)).recycle_enabled) as i32)) != 0)) {
                            (*(sys)).repl_hdlr = Some(ipa3_replenish_rx_cache_recycle);
                        }
                    }
                    (((*(r#in)).ipa_ep_cfg).aggr).aggr_sw_eof_active = ((1 as i32)) != 0;
                    if apps_wan_cons_agg_gro_flag {
                        ipa3_set_aggr_limit(r#in, sys);
                    } else {
                        (((*(r#in)).ipa_ep_cfg).aggr).aggr_byte_limit = (((6 as i32)) as u32);
                        (((*(r#in)).ipa_ep_cfg).aggr).aggr_pkt_limit = (0 as u32);
                    }
                } else {
                    if (((*(r#in)).client) == ((((105 as i32)) as u32))) {
                        {
                            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                            {
                                __init_work((((&raw mut (*(sys)).repl_work)) as *mut work_struct), (0 as i32));
                                (*((((&raw mut (*(sys)).repl_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(sys)).repl_work)) as *mut work_struct))).entry)) as *mut list_head));
                                (*((((&raw mut (*(sys)).repl_work)) as *mut work_struct))).func = Some(ipa3_wq_repl_rx);
                            }
                        }
                        ((*((*(sys)).ep)).status).status_en = ((0 as i32)) != 0;
                        (*(sys)).rx_buff_sz = (((((((576 as i32)) as u64)).wrapping_sub((((((((((((((576 as i32)).wrapping_add({ let mut __UNIQUE_ID_x__1036: i32 = (32 as i32);
let mut __UNIQUE_ID_y__1037: i32 = (64 as i32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1036) > (__UNIQUE_ID_y__1037)) { __UNIQUE_ID_x__1036 } else { __UNIQUE_ID_y__1037 }) }))).wrapping_add((63 as i32)))) & ((!((63 as i32)))))) as u64)).wrapping_add((320 as u64)))).wrapping_sub((((576 as i32)) as u64)))))) as u32);
                        (*(sys)).pyld_hdlr = Some(ipa3_low_lat_rx_pyld_hdlr);
                        (*(sys)).repl_hdlr = Some(ipa3_fast_replenish_rx_cache);
                        (*(sys)).free_rx_wrapper = Some(ipa3_free_rx_wrapper);
                        (*(sys)).rx_pool_sz = (*(ipa3_ctx)).wan_rx_ring_size;
                    }
                }
            }
        } else {
            if (((((((((((*(r#in)).client) == ((((11 as i32)) as u32)))) || ((((*(r#in)).client) == ((((13 as i32)) as u32)))))) || ((((*(r#in)).client) == ((((15 as i32)) as u32)))))) || ((((*(r#in)).client) == ((((119 as i32)) as u32)))))) || ((((*(r#in)).client) == ((((17 as i32)) as u32))))) {
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d assigning policy to client:%d\0".as_ptr()) as *const u8), ((b"ipa3_assign_policy\0".as_ptr()) as *const u8), (5997 as i32), (*(r#in)).client);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d assigning policy to client:%d\0".as_ptr()) as *const u8), ((b"ipa3_assign_policy\0".as_ptr()) as *const u8), (5997 as i32), (*(r#in)).client);
                            }
                        }
                    }
                }
                (*(sys)).policy = (((2 as i32)) as u32);
                {
                    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                    {
                        __init_work((((&raw mut (*(sys)).work)) as *mut work_struct), (0 as i32));
                        (*((((&raw mut (*(sys)).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(sys)).work)) as *mut work_struct))).entry)) as *mut list_head));
                        (*((((&raw mut (*(sys)).work)) as *mut work_struct))).func = Some(ipa3_wq_handle_rx);
                    }
                }
                {
                    {
                        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                        {
                            __init_work((((&raw mut (*((((&raw mut (*(sys)).switch_to_intr_work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                            (*((((&raw mut (*((((&raw mut (*(sys)).switch_to_intr_work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(sys)).switch_to_intr_work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                            (*((((&raw mut (*((((&raw mut (*(sys)).switch_to_intr_work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(ipa3_switch_to_intr_rx_work_func);
                        }
                    }
                    timer_init_key((((&raw mut (*((((&raw mut (*(sys)).switch_to_intr_work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
                }
                {
                    {
                        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                        {
                            __init_work((((&raw mut (*((((&raw mut (*(sys)).replenish_rx_work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                            (*((((&raw mut (*((((&raw mut (*(sys)).replenish_rx_work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(sys)).replenish_rx_work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                            (*((((&raw mut (*((((&raw mut (*(sys)).replenish_rx_work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(ipa3_replenish_rx_work_func);
                        }
                    }
                    timer_init_key((((&raw mut (*((((&raw mut (*(sys)).replenish_rx_work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
                }
                atomic_set((((&raw mut (*(sys)).curr_polling_state)) as *mut atomic_t), (0 as i32));
                (*(sys)).rx_buff_sz = (((2048 as i32)) as u32);
                (*(sys)).rx_pool_sz = (({ let __a: u32 = (*(r#in)).desc_fifo_sz; let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_sub((((1 as i32)) as u32)));
                if (((*(sys)).rx_pool_sz) > ((((100 as i32)) as u32))) {
                    (*(sys)).rx_pool_sz = (((100 as i32)) as u32);
                }
                (*(sys)).pyld_hdlr = (Option::<unsafe extern "C" fn(*mut sk_buff, *mut ipa3_sys_context) -> i32>::None);
                (*(sys)).repl_hdlr = Some(ipa3_replenish_wlan_rx_cache);
                (*(sys)).get_skb = Some(ipa3_get_skb_ipa_rx);
                (*(sys)).free_skb = Some(ipa_free_skb_rx);
                (*(sys)).free_rx_wrapper = Some(ipa3_free_rx_wrapper);
                (((*(r#in)).ipa_ep_cfg).aggr).aggr_en = (0 as u32);
            } else {
                if (((((*(r#in)).client) == ((((39 as i32)) as u32)))) || ((((*(r#in)).client) == ((((41 as i32)) as u32))))) {
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d assigning policy to client:%d\0".as_ptr()) as *const u8), ((b"ipa3_assign_policy\0".as_ptr()) as *const u8), (6019 as i32), (*(r#in)).client);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d assigning policy to client:%d\0".as_ptr()) as *const u8), ((b"ipa3_assign_policy\0".as_ptr()) as *const u8), (6019 as i32), (*(r#in)).client);
                                }
                            }
                        }
                    }
                    (*(sys)).policy = (((2 as i32)) as u32);
                    {
                        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                        {
                            __init_work((((&raw mut (*(sys)).work)) as *mut work_struct), (0 as i32));
                            (*((((&raw mut (*(sys)).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(sys)).work)) as *mut work_struct))).entry)) as *mut list_head));
                            (*((((&raw mut (*(sys)).work)) as *mut work_struct))).func = Some(ipa3_wq_handle_rx);
                        }
                    }
                    {
                        {
                            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                            {
                                __init_work((((&raw mut (*((((&raw mut (*(sys)).switch_to_intr_work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                                (*((((&raw mut (*((((&raw mut (*(sys)).switch_to_intr_work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(sys)).switch_to_intr_work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                                (*((((&raw mut (*((((&raw mut (*(sys)).switch_to_intr_work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(ipa3_switch_to_intr_rx_work_func);
                            }
                        }
                        timer_init_key((((&raw mut (*((((&raw mut (*(sys)).switch_to_intr_work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
                    }
                    {
                        {
                            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                            {
                                __init_work((((&raw mut (*((((&raw mut (*(sys)).replenish_rx_work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                                (*((((&raw mut (*((((&raw mut (*(sys)).replenish_rx_work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(sys)).replenish_rx_work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                                (*((((&raw mut (*((((&raw mut (*(sys)).replenish_rx_work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(ipa3_replenish_rx_work_func);
                            }
                        }
                        timer_init_key((((&raw mut (*((((&raw mut (*(sys)).replenish_rx_work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
                    }
                    atomic_set((((&raw mut (*(sys)).curr_polling_state)) as *mut atomic_t), (0 as i32));
                    (*(sys)).rx_pool_sz = (({ let __a: u32 = (*(r#in)).desc_fifo_sz; let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_sub((((1 as i32)) as u32)));
                    if (((*(sys)).rx_pool_sz) > ((((64 as i32)) as u32))) {
                        (*(sys)).rx_pool_sz = (((64 as i32)) as u32);
                    }
                    (*(sys)).pyld_hdlr = Some(ipa3_odu_rx_pyld_hdlr);
                    (*(sys)).get_skb = Some(ipa3_get_skb_ipa_rx);
                    (*(sys)).free_skb = Some(ipa_free_skb_rx);
                    if (((*(ipa3_ctx)).ipa_hw_type) >= ((((14 as i32)) as u32))) {
                        (*(sys)).free_rx_wrapper = Some(ipa3_free_rx_wrapper);
                        (*(sys)).repl_hdlr = Some(ipa3_replenish_rx_cache);
                        (*(sys)).rx_buff_sz = (((((((16384 as i32)) as u64)).wrapping_sub((((((((((((((16384 as i32)).wrapping_add({ let mut __UNIQUE_ID_x__1039: i32 = (32 as i32);
let mut __UNIQUE_ID_y__1040: i32 = (64 as i32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1039) > (__UNIQUE_ID_y__1040)) { __UNIQUE_ID_x__1039 } else { __UNIQUE_ID_y__1040 }) }))).wrapping_add((63 as i32)))) & ((!((63 as i32)))))) as u64)).wrapping_add((320 as u64)))).wrapping_sub((((16384 as i32)) as u64)))))) as u32);
                        (((*(r#in)).ipa_ep_cfg).aggr).aggr_byte_limit = (((14 as i32)) as u32);
                    } else {
                        (*(sys)).free_rx_wrapper = Some(ipa3_free_rx_wrapper);
                        (*(sys)).repl_hdlr = Some(ipa3_replenish_rx_cache);
                        (*(sys)).rx_buff_sz = (((2048 as i32)) as u32);
                    }
                } else {
                    if (((*(r#in)).client) == ((((47 as i32)) as u32))) {
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d assigning policy to client:%d\0".as_ptr()) as *const u8), ((b"ipa3_assign_policy\0".as_ptr()) as *const u8), (6055 as i32), (*(r#in)).client);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d assigning policy to client:%d\0".as_ptr()) as *const u8), ((b"ipa3_assign_policy\0".as_ptr()) as *const u8), (6055 as i32), (*(r#in)).client);
                                    }
                                }
                            }
                        }
                        (*(sys)).policy = (((2 as i32)) as u32);
                        {
                            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                            {
                                __init_work((((&raw mut (*(sys)).work)) as *mut work_struct), (0 as i32));
                                (*((((&raw mut (*(sys)).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(sys)).work)) as *mut work_struct))).entry)) as *mut list_head));
                                (*((((&raw mut (*(sys)).work)) as *mut work_struct))).func = Some(ipa3_wq_handle_rx);
                            }
                        }
                        {
                            {
                                static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                                {
                                    __init_work((((&raw mut (*((((&raw mut (*(sys)).switch_to_intr_work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                                    (*((((&raw mut (*((((&raw mut (*(sys)).switch_to_intr_work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                    INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(sys)).switch_to_intr_work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                                    (*((((&raw mut (*((((&raw mut (*(sys)).switch_to_intr_work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(ipa3_switch_to_intr_rx_work_func);
                                }
                            }
                            timer_init_key((((&raw mut (*((((&raw mut (*(sys)).switch_to_intr_work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
                        }
                    } else {
                        if (((*(r#in)).client) == ((((45 as i32)) as u32))) {
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d assigning policy to client:%d\0".as_ptr()) as *const u8), ((b"ipa3_assign_policy\0".as_ptr()) as *const u8), (6064 as i32), (*(r#in)).client);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d assigning policy to client:%d\0".as_ptr()) as *const u8), ((b"ipa3_assign_policy\0".as_ptr()) as *const u8), (6064 as i32), (*(r#in)).client);
                                        }
                                    }
                                }
                            }
                            (*(sys)).policy = (((1 as i32)) as u32);
                        } else {
                            if (((*(r#in)).client) == ((((83 as i32)) as u32))) {
                                {
                                    (0 as i32);
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d assigning policy to ODL client:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_assign_policy\0".as_ptr()) as *const u8), (6069 as i32), (*(r#in)).client);
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d assigning policy to ODL client:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_assign_policy\0".as_ptr()) as *const u8), (6069 as i32), (*(r#in)).client);
                                            }
                                        }
                                    }
                                }
                                if (((((((*(ipa3_ctx)).platform_type) == ((((2 as i32)) as u32)))) && ((ipa3_is_mhip_offload_enabled()) != 0))) || ((((*(ipa3_ctx)).ipa_hw_type) >= ((((17 as i32)) as u32))))) {
                                    ((*((*(sys)).ep)).status).status_en = ((0 as i32)) != 0;
                                } else {
                                    ((*((*(sys)).ep)).status).status_en = ((1 as i32)) != 0;
                                }
                                (*(sys)).policy = (((2 as i32)) as u32);
                                {
                                    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                                    {
                                        __init_work((((&raw mut (*(sys)).work)) as *mut work_struct), (0 as i32));
                                        (*((((&raw mut (*(sys)).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(sys)).work)) as *mut work_struct))).entry)) as *mut list_head));
                                        (*((((&raw mut (*(sys)).work)) as *mut work_struct))).func = Some(ipa3_wq_handle_rx);
                                    }
                                }
                                {
                                    {
                                        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                                        {
                                            __init_work((((&raw mut (*((((&raw mut (*(sys)).switch_to_intr_work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                                            (*((((&raw mut (*((((&raw mut (*(sys)).switch_to_intr_work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(sys)).switch_to_intr_work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                                            (*((((&raw mut (*((((&raw mut (*(sys)).switch_to_intr_work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(ipa3_switch_to_intr_rx_work_func);
                                        }
                                    }
                                    timer_init_key((((&raw mut (*((((&raw mut (*(sys)).switch_to_intr_work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
                                }
                                {
                                    {
                                        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                                        {
                                            __init_work((((&raw mut (*((((&raw mut (*(sys)).replenish_rx_work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                                            (*((((&raw mut (*((((&raw mut (*(sys)).replenish_rx_work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(sys)).replenish_rx_work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                                            (*((((&raw mut (*((((&raw mut (*(sys)).replenish_rx_work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(ipa3_replenish_rx_work_func);
                                        }
                                    }
                                    timer_init_key((((&raw mut (*((((&raw mut (*(sys)).replenish_rx_work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
                                }
                                atomic_set((((&raw mut (*(sys)).curr_polling_state)) as *mut atomic_t), (0 as i32));
                                (*(sys)).rx_buff_sz = (((((((16384 as i32)) as u64)).wrapping_sub((((((((((((((16384 as i32)).wrapping_add({ let mut __UNIQUE_ID_x__1042: i32 = (32 as i32);
let mut __UNIQUE_ID_y__1043: i32 = (64 as i32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1042) > (__UNIQUE_ID_y__1043)) { __UNIQUE_ID_x__1042 } else { __UNIQUE_ID_y__1043 }) }))).wrapping_add((63 as i32)))) & ((!((63 as i32)))))) as u64)).wrapping_add((320 as u64)))).wrapping_sub((((16384 as i32)) as u64)))))) as u32);
                                (*(sys)).pyld_hdlr = Some(ipa3_odl_dpl_rx_pyld_hdlr);
                                (*(sys)).get_skb = Some(ipa3_get_skb_ipa_rx);
                                (*(sys)).free_skb = Some(ipa_free_skb_rx);
                                (*(sys)).free_rx_wrapper = Some(ipa3_recycle_rx_wrapper);
                                (*(sys)).repl_hdlr = Some(ipa3_replenish_rx_cache_recycle);
                                (*(sys)).rx_pool_sz = (({ let __a: u32 = (*(r#in)).desc_fifo_sz; let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_sub((((1 as i32)) as u32)));
                            } else {
                                { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"Need to install a RX pipe hdlr\n\0".as_ptr()) as *const u8));
    __kabi_asm_ipam_ipa_dp_54();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                                return ((22 as i32)).wrapping_neg();
                            }
                        }
                    }
                }
            }
        }
    }
    return (0 as i32);
}

// source line 6118
unsafe extern "C" fn ipa3_tx_client_rx_notify_release(mut user1: *mut core::ffi::c_void, mut user2: i32) {
    let mut dd: *mut ipa_tx_data_desc = ((user1) as *mut ipa_tx_data_desc);
    let mut ep_idx: i32 = user2;
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Received data desc anchor:%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_tx_client_rx_notify_release\0".as_ptr()) as *const u8), (6123 as i32), dd);
            }
        }
    }
    atomic_inc((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ep_idx) as isize))).avail_fifo_desc)) as *mut atomic_t));
    { let __lp = ((&raw mut (((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ep_idx) as isize))).wstats).rx_pkts_status_rcvd)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ep=%d fifo_desc_free_count=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_tx_client_rx_notify_release\0".as_ptr()) as *const u8), (6130 as i32), ep_idx, atomic_read((((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ep_idx) as isize))).avail_fifo_desc)) as *mut atomic_t)) as *const atomic_t)));
            }
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d calling client notify callback with priv:%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_tx_client_rx_notify_release\0".as_ptr()) as *const u8), (6132 as i32), ((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ep_idx) as isize))).r#priv);
            }
        }
    }
    if (((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ep_idx) as isize))).client_notify).is_some() {
        ((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ep_idx) as isize))).client_notify).unwrap_unchecked())(((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ep_idx) as isize))).r#priv, (((1 as i32)) as u32), ((user1) as u64));
        { let __lp = ((&raw mut (((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ep_idx) as isize))).wstats).rx_hd_reply)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
}

// source line 6151
unsafe extern "C" fn ipa3_tx_client_rx_pkt_status(mut user1: *mut core::ffi::c_void, mut user2: i32) {
    let mut ep_idx: i32 = user2;
    atomic_inc((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ep_idx) as isize))).avail_fifo_desc)) as *mut atomic_t));
    { let __lp = ((&raw mut (((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ep_idx) as isize))).wstats).rx_pkts_status_rcvd)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
}

// source line 6177
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_tx_dp_mul(mut src: u32, mut data_desc: *mut ipa_tx_data_desc) -> i32 {
    let mut entry: *mut ipa_tx_data_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_tx_data_desc);
    let mut sys: *mut ipa3_sys_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_sys_context);
    let mut desc: [ipa3_desc; 2] = core::mem::zeroed::<[ipa3_desc; 2]>();
    let mut num_desc: u32 = 0 as u32;
    let mut cnt: u32 = 0 as u32;
    let mut ep_idx: i32 = 0 as i32;
    '__lbl_fail_send: {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Received data desc anchor:%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_tx_dp_mul\0".as_ptr()) as *const u8), (6188 as i32), data_desc);
                }
            }
        }
        spin_lock_bh((((&raw mut ((*(ipa3_ctx)).wc_memb).ipa_tx_mul_spinlock)) as *mut spinlock));
        ep_idx = ipa_get_ep_mapping(src);
        if core::hint::unlikely(((ep_idx) == (((1 as i32)).wrapping_neg()))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d dest EP does not exist.\n\0".as_ptr()) as *const u8), ((b"ipa3_tx_dp_mul\0".as_ptr()) as *const u8), (6194 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d dest EP does not exist.\n\0".as_ptr()) as *const u8), ((b"ipa3_tx_dp_mul\0".as_ptr()) as *const u8), (6194 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d dest EP does not exist.\n\0".as_ptr()) as *const u8), ((b"ipa3_tx_dp_mul\0".as_ptr()) as *const u8), (6194 as i32));
                        }
                    }
                }
            }
            break '__lbl_fail_send;
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ep idx:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_tx_dp_mul\0".as_ptr()) as *const u8), (6197 as i32), ep_idx);
                }
            }
        }
        sys = ((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ep_idx) as isize))).sys;
        if core::hint::unlikely(((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ep_idx) as isize))).valid) == ((0 as i32)))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d dest EP not valid.\n\0".as_ptr()) as *const u8), ((b"ipa3_tx_dp_mul\0".as_ptr()) as *const u8), (6201 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d dest EP not valid.\n\0".as_ptr()) as *const u8), ((b"ipa3_tx_dp_mul\0".as_ptr()) as *const u8), (6201 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d dest EP not valid.\n\0".as_ptr()) as *const u8), ((b"ipa3_tx_dp_mul\0".as_ptr()) as *const u8), (6201 as i32));
                        }
                    }
                }
            }
            break '__lbl_fail_send;
        }
        { let __lp = ((&raw mut ((*((*(sys)).ep)).wstats).rx_hd_rcvd)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        num_desc = (0 as u32);
        {
            entry = { {
}
((((((((*((((&raw mut (*(data_desc)).link)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_tx_data_desc) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut ipa_tx_data_desc = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_tx_data_desc) }; entry = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(data_desc)).link)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                { let __old = num_desc; let __nv = (__old).wrapping_add(1); num_desc = __nv; __old };
            }
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Number of Data Descriptors:%d\0".as_ptr()) as *const u8), ((b"ipa3_tx_dp_mul\0".as_ptr()) as *const u8), (6211 as i32), num_desc);
                }
            }
        }
        if ((((atomic_read((((((&raw mut (*((*(sys)).ep)).avail_fifo_desc)) as *mut atomic_t)) as *const atomic_t))) as u32)) < (num_desc)) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Insufficient data descriptors available\n\0".as_ptr()) as *const u8), ((b"ipa3_tx_dp_mul\0".as_ptr()) as *const u8), (6214 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Insufficient data descriptors available\n\0".as_ptr()) as *const u8), ((b"ipa3_tx_dp_mul\0".as_ptr()) as *const u8), (6214 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Insufficient data descriptors available\n\0".as_ptr()) as *const u8), ((b"ipa3_tx_dp_mul\0".as_ptr()) as *const u8), (6214 as i32));
                        }
                    }
                }
            }
            break '__lbl_fail_send;
        }
        cnt = (0 as u32);
        {
            entry = { {
}
((((((((*((((&raw mut (*(data_desc)).link)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_tx_data_desc) };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut ipa_tx_data_desc = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_tx_data_desc) }; entry = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(data_desc)).link)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                memset((((((&raw mut (desc))) as *mut ipa3_desc)) as *mut core::ffi::c_void), (0 as i32), (208 as u64));
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Parsing data desc :%d\n\0".as_ptr()) as *const u8), ((b"ipa3_tx_dp_mul\0".as_ptr()) as *const u8), (6223 as i32), cnt);
                        }
                    }
                }
                { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old };
                (*((((*(entry)).pyld_buffer) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((*((*(sys)).ep)).cfg).meta).qmap_id) as u8);
                ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset(((0 as i32)) as isize))).is_tag_status = ((1 as i32)) != 0;
                ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset(((1 as i32)) as isize))).pyld = (*(entry)).pyld_buffer;
                ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset(((1 as i32)) as isize))).len = (*(entry)).pyld_len;
                ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset(((1 as i32)) as isize))).r#type = (((1 as i32)) as u32);
                ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset(((1 as i32)) as isize))).user1 = ((data_desc) as *mut core::ffi::c_void);
                ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset(((1 as i32)) as isize))).user2 = ep_idx;
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d priv:%pK pyld_buf:0x%pK pyld_len:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_tx_dp_mul\0".as_ptr()) as *const u8), (6236 as i32), (*(entry)).r#priv, ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset(((1 as i32)) as isize))).pyld, ((((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset(((1 as i32)) as isize))).len) as i32));
                        }
                    }
                }
                if ((cnt) == (num_desc)) {
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d data desc:%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_tx_dp_mul\0".as_ptr()) as *const u8), (6240 as i32), data_desc);
                            }
                        }
                    }
                    ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset(((1 as i32)) as isize))).callback = Some(ipa3_tx_client_rx_notify_release);
                } else {
                    ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset(((1 as i32)) as isize))).callback = Some(ipa3_tx_client_rx_pkt_status);
                }
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d calling ipa3_send()\n\0".as_ptr()) as *const u8), ((b"ipa3_tx_dp_mul\0".as_ptr()) as *const u8), (6246 as i32));
                        }
                    }
                }
                if (ipa3_send(sys, (((2 as i32)) as u32), (((&raw mut (desc))) as *mut ipa3_desc), ((1 as i32)) != 0)) != 0 {
                    {
                        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_tx_dp_mul\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d fail to send skb\n\0".as_ptr()) as *const u8), ((b"ipa3_tx_dp_mul\0".as_ptr()) as *const u8), (6248 as i32)) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to send skb\n\0".as_ptr()) as *const u8), ((b"ipa3_tx_dp_mul\0".as_ptr()) as *const u8), (6248 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to send skb\n\0".as_ptr()) as *const u8), ((b"ipa3_tx_dp_mul\0".as_ptr()) as *const u8), (6248 as i32));
                                }
                            }
                        }
                    }
                    { let __lp = ((&raw mut ((*((*(sys)).ep)).wstats).rx_pkt_leak)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((cnt).wrapping_sub((((1 as i32)) as u32)))); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*((*(sys)).ep)).wstats).rx_dp_fail)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    break '__lbl_fail_send;
                }
                if ((atomic_read((((((&raw mut (*((*(sys)).ep)).avail_fifo_desc)) as *mut atomic_t)) as *const atomic_t))) >= ((0 as i32))) {
                    atomic_dec((((&raw mut (*((*(sys)).ep)).avail_fifo_desc)) as *mut atomic_t));
                }
                { let __lp = ((&raw mut ((*((*(sys)).ep)).wstats).rx_pkts_rcvd)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ep=%d fifo desc=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_tx_dp_mul\0".as_ptr()) as *const u8), (6259 as i32), ep_idx, atomic_read((((((&raw mut (*((*(sys)).ep)).avail_fifo_desc)) as *mut atomic_t)) as *const atomic_t)));
                        }
                    }
                }
            }
        }
        { let __lp = ((&raw mut ((*((*(sys)).ep)).wstats).rx_hd_processed)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        spin_unlock_bh((((&raw mut ((*(ipa3_ctx)).wc_memb).ipa_tx_mul_spinlock)) as *mut spinlock));
        return (0 as i32);
    } // label: fail_send
    spin_unlock_bh((((&raw mut ((*(ipa3_ctx)).wc_memb).ipa_tx_mul_spinlock)) as *mut spinlock));
    return ((14 as i32)).wrapping_neg();
    0 as i32
}

// source line 6272
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_free_skb(mut data: *mut ipa_rx_data) {
    let mut rx_pkt: *mut ipa3_rx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rx_pkt_wrapper);
    spin_lock_bh((((&raw mut ((*(ipa3_ctx)).wc_memb).wlan_spinlock)) as *mut spinlock));
    { let __lp = ((&raw mut ((*(ipa3_ctx)).wc_memb).total_tx_pkts_freed)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    rx_pkt = { {
}
(((((((data) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rx_pkt_wrapper) };
    ipa3_skb_recycle(core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).skb)) as *const *mut sk_buff));
    skb_put(core::ptr::read_unaligned(((&raw mut (*((ipa3_rx_pkt_wrapper::__fld_ptr_data(((rx_pkt) as *mut ipa3_rx_pkt_wrapper))) as *mut ipa_rx_data)).skb)) as *const *mut sk_buff), (((2048 as i32)) as u32));
    list_add_tail((((&raw mut (*(rx_pkt)).link)) as *mut list_head), (((&raw mut ((*(ipa3_ctx)).wc_memb).wlan_comm_desc_list)) as *mut list_head));
    { let __lp = ((&raw mut ((*(ipa3_ctx)).wc_memb).wlan_comm_free_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    spin_unlock_bh((((&raw mut ((*(ipa3_ctx)).wc_memb).wlan_spinlock)) as *mut spinlock));
}

// source line 6294
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_sys_setup(mut sys_in: *mut ipa_sys_connect_params, mut ipa_transport_hdl: *mut u64, mut ipa_pipe_num: *mut u32, mut clnt_hdl: *mut u32, mut en_status: bool) -> i32 {
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut ipa_ep_idx: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__2: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__3: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_fail_gen: {
        '__lbl_fail_and_disable_clocks: {
            '__lbl_fail_gen2: {
                result = ((22 as i32)).wrapping_neg();
                if ((((sys_in) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_sys_connect_params)))) || (((clnt_hdl) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))))) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d NULL args\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6303 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d NULL args\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6303 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d NULL args\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6303 as i32));
                                }
                            }
                        }
                    }
                    break '__lbl_fail_gen;
                }
                if ((((ipa_transport_hdl) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u64)))) || (((ipa_pipe_num) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))))) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d NULL args\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6308 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d NULL args\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6308 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d NULL args\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6308 as i32));
                                }
                            }
                        }
                    }
                    break '__lbl_fail_gen;
                }
                if (((*(sys_in)).client) >= ((((134 as i32)) as u32))) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d bad parm client:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6312 as i32), (*(sys_in)).client) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm client:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6312 as i32), (*(sys_in)).client);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm client:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6312 as i32), (*(sys_in)).client);
                                }
                            }
                        }
                    }
                    break '__lbl_fail_gen;
                }
                ipa_ep_idx = ipa_get_ep_mapping((*(sys_in)).client);
                if ((ipa_ep_idx) == (((1 as i32)).wrapping_neg())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d Invalid client :%d\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6318 as i32), (*(sys_in)).client) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid client :%d\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6318 as i32), (*(sys_in)).client);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid client :%d\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6318 as i32), (*(sys_in)).client);
                                }
                            }
                        }
                    }
                    break '__lbl_fail_gen;
                }
                ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_ep_context);
                {
                    (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
                    (log_info).line = (6323 as i32);
                    (log_info).r#type = (0 as u32);
                    (log_info).id_string = (if (((((*(sys_in)).client) < ((0 as u32)))) || ((((*(sys_in)).client) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset(((*(sys_in)).client) as isize)) });
                    ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                }
                if (((*(ep)).valid) == ((1 as i32))) {
                    if (((*(sys_in)).client) != ((((34 as i32)) as u32))) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d EP %d already allocated\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6327 as i32), ipa_ep_idx) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d EP %d already allocated\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6327 as i32), ipa_ep_idx);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d EP %d already allocated\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6327 as i32), ipa_ep_idx);
                                    }
                                }
                            }
                        }
                        break '__lbl_fail_and_disable_clocks;
                    } else {
                        if (ipa3_cfg_ep_hdr(((ipa_ep_idx) as u32), (((((&raw mut ((*(sys_in)).ipa_ep_cfg).hdr)) as *mut ipa_ep_cfg_hdr)) as *const ipa_ep_cfg_hdr))) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d fail to configure hdr prop of EP %d\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6333 as i32), ipa_ep_idx) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to configure hdr prop of EP %d\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6333 as i32), ipa_ep_idx);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to configure hdr prop of EP %d\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6333 as i32), ipa_ep_idx);
                                        }
                                    }
                                }
                            }
                            result = ((14 as i32)).wrapping_neg();
                            break '__lbl_fail_and_disable_clocks;
                        }
                        if (ipa3_cfg_ep_hdr_ext(((ipa_ep_idx) as u32), (((((&raw mut ((*(sys_in)).ipa_ep_cfg).hdr_ext)) as *mut ipa_ep_cfg_hdr_ext)) as *const ipa_ep_cfg_hdr_ext))) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d fail config hdr_ext prop of EP %d\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6340 as i32), ipa_ep_idx) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail config hdr_ext prop of EP %d\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6340 as i32), ipa_ep_idx);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail config hdr_ext prop of EP %d\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6340 as i32), ipa_ep_idx);
                                        }
                                    }
                                }
                            }
                            result = ((14 as i32)).wrapping_neg();
                            break '__lbl_fail_and_disable_clocks;
                        }
                        if (ipa3_cfg_ep_cfg(((ipa_ep_idx) as u32), (((((&raw mut ((*(sys_in)).ipa_ep_cfg).cfg)) as *mut ipa_ep_cfg_cfg)) as *const ipa_ep_cfg_cfg))) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d fail to configure cfg prop of EP %d\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6347 as i32), ipa_ep_idx) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to configure cfg prop of EP %d\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6347 as i32), ipa_ep_idx);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to configure cfg prop of EP %d\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6347 as i32), ipa_ep_idx);
                                        }
                                    }
                                }
                            }
                            result = ((14 as i32)).wrapping_neg();
                            break '__lbl_fail_and_disable_clocks;
                        }
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d client %d (ep: %d) overlay ok sys=%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6352 as i32), (*(sys_in)).client, ipa_ep_idx, (*(ep)).sys) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client %d (ep: %d) overlay ok sys=%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6352 as i32), (*(sys_in)).client, ipa_ep_idx, (*(ep)).sys);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client %d (ep: %d) overlay ok sys=%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6352 as i32), (*(sys_in)).client, ipa_ep_idx, (*(ep)).sys);
                                    }
                                }
                            }
                        }
                        (*(ep)).client_notify = (*(sys_in)).notify;
                        (*(ep)).r#priv = (*(sys_in)).r#priv;
                        (*(clnt_hdl)) = ((ipa_ep_idx) as u32);
                        if (!((*(ep)).keep_ipa_awake)) {
                            (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
                            (log_info__1).line = (6357 as i32);
                            (log_info__1).r#type = (0 as u32);
                            (log_info__1).id_string = (if (((((*(sys_in)).client) < ((0 as u32)))) || ((((*(sys_in)).client) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset(((*(sys_in)).client) as isize)) });
                            ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
                        }
                        return (0 as i32);
                    }
                }
                memset(((ep) as *mut core::ffi::c_void), (0 as i32), (472 as u64));
                (*(ep)).valid = (1 as i32);
                (*(ep)).client = (*(sys_in)).client;
                (*(ep)).client_notify = (*(sys_in)).notify;
                (*(ep)).r#priv = (*(sys_in)).r#priv;
                (*(ep)).keep_ipa_awake = ((1 as i32)) != 0;
                if en_status {
                    ((*(ep)).status).status_en = ((1 as i32)) != 0;
                    ((*(ep)).status).status_ep = ((ipa_ep_idx) as u8);
                }
                result = ipa3_enable_data_path(((ipa_ep_idx) as u32));
                if (result) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d enable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6378 as i32), result, ipa_ep_idx) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d enable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6378 as i32), result, ipa_ep_idx);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d enable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6378 as i32), result, ipa_ep_idx);
                                }
                            }
                        }
                    }
                    break '__lbl_fail_gen2;
                }
                if (!((*(ep)).skip_ep_cfg)) {
                    if (ipa3_cfg_ep(((ipa_ep_idx) as u32), (((((&raw mut (*(sys_in)).ipa_ep_cfg)) as *mut ipa_ep_cfg)) as *const ipa_ep_cfg))) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d fail to configure EP.\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6384 as i32)) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to configure EP.\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6384 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to configure EP.\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6384 as i32));
                                    }
                                }
                            }
                        }
                        break '__lbl_fail_gen2;
                    }
                    if (ipa3_cfg_ep_status(((ipa_ep_idx) as u32), (((((&raw mut (*(ep)).status)) as *mut ipahal_reg_ep_cfg_status)) as *const ipahal_reg_ep_cfg_status))) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d fail to configure status of EP.\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6388 as i32)) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to configure status of EP.\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6388 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to configure status of EP.\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6388 as i32));
                                    }
                                }
                            }
                        }
                        break '__lbl_fail_gen2;
                    }
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ep configuration successful\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6391 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ep configuration successful\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6391 as i32));
                                }
                            }
                        }
                    }
                } else {
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d skipping ep configuration\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6393 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d skipping ep configuration\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6393 as i32));
                                }
                            }
                        }
                    }
                }
                (*(clnt_hdl)) = ((ipa_ep_idx) as u32);
                (*(ipa_pipe_num)) = ((ipa_ep_idx) as u32);
                (*(ipa_transport_hdl)) = (*(ipa3_ctx)).gsi_dev_hdl;
                if (!((*(ep)).keep_ipa_awake)) {
                    (log_info__2).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
                    (log_info__2).line = (6402 as i32);
                    (log_info__2).r#type = (0 as u32);
                    (log_info__2).id_string = (if (((((*(sys_in)).client) < ((0 as u32)))) || ((((*(sys_in)).client) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset(((*(sys_in)).client) as isize)) });
                    ipa3_dec_client_disable_clks((((&raw mut (log_info__2))) as *mut ipa_active_client_logging_info));
                }
                (*((((&raw mut (*(ipa3_ctx)).skip_ep_cfg_shadow)) as *mut bool)).wrapping_offset((ipa_ep_idx) as isize)) = (*(ep)).skip_ep_cfg;
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client %d (ep: %d) connected sys=%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6406 as i32), (*(sys_in)).client, ipa_ep_idx, (*(ep)).sys);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client %d (ep: %d) connected sys=%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_setup\0".as_ptr()) as *const u8), (6406 as i32), (*(sys_in)).client, ipa_ep_idx, (*(ep)).sys);
                            }
                        }
                    }
                }
                return (0 as i32);
            } // label: fail_gen2
        } // label: fail_and_disable_clocks
        {
            (log_info__3).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
            (log_info__3).line = (6412 as i32);
            (log_info__3).r#type = (0 as u32);
            (log_info__3).id_string = (if (((((*(sys_in)).client) < ((0 as u32)))) || ((((*(sys_in)).client) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset(((*(sys_in)).client) as isize)) });
            ipa3_dec_client_disable_clks((((&raw mut (log_info__3))) as *mut ipa_active_client_logging_info));
        }
    } // label: fail_gen
    return result;
    0 as i32
}

// source line 6418
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_sys_teardown(mut clnt_hdl: u32) -> i32 {
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    if ((((clnt_hdl) >= ((*(ipa3_ctx)).ipa_num_pipes))) || (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))).valid) == ((0 as i32))))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d bad parm(Either endpoint or client hdl invalid)\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_teardown\0".as_ptr()) as *const u8), (6424 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm(Either endpoint or client hdl invalid)\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_teardown\0".as_ptr()) as *const u8), (6424 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm(Either endpoint or client hdl invalid)\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_teardown\0".as_ptr()) as *const u8), (6424 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))) as *mut ipa3_ep_context);
    if (!((*(ep)).keep_ipa_awake)) {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (6431 as i32);
        (log_info).r#type = (0 as u32);
        (log_info).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    ipa3_disable_data_path(clnt_hdl);
    (*(ep)).valid = (0 as i32);
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (6436 as i32);
        (log_info).r#type = (0 as u32);
        (log_info).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (ep: %d) disconnected\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_teardown\0".as_ptr()) as *const u8), (6438 as i32), clnt_hdl);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (ep: %d) disconnected\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_teardown\0".as_ptr()) as *const u8), (6438 as i32), clnt_hdl);
                }
            }
        }
    }
    return (0 as i32);
}

// source line 6444
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_sys_update_gsi_hdls(mut clnt_hdl: u32, mut gsi_ch_hdl: u64, mut gsi_ev_hdl: u64) -> i32 {
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    if ((((clnt_hdl) >= ((*(ipa3_ctx)).ipa_num_pipes))) || (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))).valid) == ((0 as i32))))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d bad parm(Either endpoint or client hdl invalid)\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_update_gsi_hdls\0".as_ptr()) as *const u8), (6451 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm(Either endpoint or client hdl invalid)\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_update_gsi_hdls\0".as_ptr()) as *const u8), (6451 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm(Either endpoint or client hdl invalid)\n\0".as_ptr()) as *const u8), ((b"ipa3_sys_update_gsi_hdls\0".as_ptr()) as *const u8), (6451 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))) as *mut ipa3_ep_context);
    (*(ep)).gsi_chan_hdl = gsi_ch_hdl;
    (*(ep)).gsi_evt_ring_hdl = gsi_ev_hdl;
    return (0 as i32);
}

// source line 6464
unsafe extern "C" fn ipa_gsi_evt_ring_err_cb(mut notify: *mut gsi_evt_err_notify) {
    match (((*(notify)).evt_id) as i128) {
        0 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Got GSI_EVT_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (6468 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_EVT_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (6468 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_EVT_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (6468 as i32));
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
_printk(((b"\x013ipa %s:%d Got GSI_EVT_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (6471 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_EVT_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (6471 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_EVT_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (6471 as i32));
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
_printk(((b"\x013ipa %s:%d Got GSI_EVT_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (6474 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_EVT_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (6474 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_EVT_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (6474 as i32));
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
_printk(((b"\x013ipa %s:%d Got GSI_EVT_EVT_RING_EMPTY_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (6477 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_EVT_EVT_RING_EMPTY_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (6477 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_EVT_EVT_RING_EMPTY_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (6477 as i32));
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
_printk(((b"\x013ipa %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (6480 as i32), (*(notify)).evt_id) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (6480 as i32), (*(notify)).evt_id);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (6480 as i32), (*(notify)).evt_id);
                        }
                    }
                }
            }
        },
    }
}

// source line 6484
unsafe extern "C" fn ipa_gsi_chan_err_cb(mut notify: *mut gsi_chan_err_notify) {
    match (((*(notify)).evt_id) as i128) {
        0 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Got GSI_CHAN_INVALID_TRE_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (6488 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_CHAN_INVALID_TRE_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (6488 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_CHAN_INVALID_TRE_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (6488 as i32));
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
_printk(((b"\x013ipa %s:%d Got GSI_CHAN_NON_ALLOCATED_EVT_ACCESS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (6491 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_CHAN_NON_ALLOCATED_EVT_ACCESS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (6491 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_CHAN_NON_ALLOCATED_EVT_ACCESS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (6491 as i32));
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
_printk(((b"\x013ipa %s:%d Got GSI_CHAN_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (6494 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_CHAN_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (6494 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_CHAN_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (6494 as i32));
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
_printk(((b"\x013ipa %s:%d Got GSI_CHAN_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (6497 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_CHAN_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (6497 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_CHAN_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (6497 as i32));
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
_printk(((b"\x013ipa %s:%d Got GSI_CHAN_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (6500 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_CHAN_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (6500 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_CHAN_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (6500 as i32));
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
_printk(((b"\x013ipa %s:%d Got GSI_CHAN_HWO_1_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (6503 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_CHAN_HWO_1_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (6503 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_CHAN_HWO_1_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (6503 as i32));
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
_printk(((b"\x013ipa %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (6506 as i32), (*(notify)).evt_id) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (6506 as i32), (*(notify)).evt_id);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (6506 as i32), (*(notify)).evt_id);
                        }
                    }
                }
            }
        },
    }
}

// source line 6510
unsafe extern "C" fn ipa_gsi_irq_tx_notify_cb(mut notify: *mut gsi_chan_xfer_notify) {
    let mut tx_pkt: *mut ipa3_tx_pkt_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_tx_pkt_wrapper);
    let mut sys: *mut ipa3_sys_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_sys_context);
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d event %d notified\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_irq_tx_notify_cb\0".as_ptr()) as *const u8), (6515 as i32), (*(notify)).evt_id);
            }
        }
    }
    match (((*(notify)).evt_id) as i128) {
        2 => '__kf_sw_1: {
            atomic_set((((&raw mut ((*(ipa3_ctx)).transport_pm).eot_activity)) as *mut atomic_t), (1 as i32));
            tx_pkt = (((*(notify)).xfer_user_data) as *mut ipa3_tx_pkt_wrapper);
            (*(tx_pkt)).xmit_done = ((1 as i32)) != 0;
            sys = (*(tx_pkt)).sys;
            if (*(sys)).tx_poll {
                if (!((atomic_read((((((&raw mut (*(sys)).curr_polling_state)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
                    if ({ let mut __ret: i32 = (0 as i32);
{
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
    (log_info).line = (6527 as i32);
    (log_info).r#type = (0 as u32);
    (log_info).id_string = (if (((((*((*(sys)).ep)).client) < ((0 as u32)))) || ((((*((*(sys)).ep)).client) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset(((*((*(sys)).ep)).client) as isize)) });
    __ret = ipa3_inc_client_enable_clks_no_block((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
}
__ret }) != 0 {
                        {
                            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_gsi_irq_tx_notify_cb\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d clk off, event likely handled in NAPI contxt\0".as_ptr()) as *const u8), ((b"ipa_gsi_irq_tx_notify_cb\0".as_ptr()) as *const u8), (6528 as i32)) };
}
 };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d clk off, event likely handled in NAPI contxt\0".as_ptr()) as *const u8), ((b"ipa_gsi_irq_tx_notify_cb\0".as_ptr()) as *const u8), (6528 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d clk off, event likely handled in NAPI contxt\0".as_ptr()) as *const u8), ((b"ipa_gsi_irq_tx_notify_cb\0".as_ptr()) as *const u8), (6528 as i32));
                                    }
                                }
                            }
                        }
                        return;
                    }
                    gsi_config_channel_mode((*((*(sys)).ep)).gsi_chan_hdl, (((1 as i32)) as u32));
                    atomic_set((((&raw mut (*(sys)).curr_polling_state)) as *mut atomic_t), (1 as i32));
                    __ipa3_update_curr_poll_state((*((*(sys)).ep)).client, (1 as i32));
                    napi_schedule((((&raw mut (*((*(tx_pkt)).sys)).napi_tx)) as *mut napi_struct));
                }
            } else {
                if (((((ipa_net_initialized) as i32)) != 0) && (((((*(sys)).napi_tx_enable) as i32)) != 0)) {
                    if (!((atomic_cmpxchg((((&raw mut (*((*(tx_pkt)).sys)).in_napi_context)) as *mut atomic_t), (0 as i32), (1 as i32))) != 0)) {
                        napi_schedule((((&raw mut (*((*(tx_pkt)).sys)).napi_tx)) as *mut napi_struct));
                    }
                } else {
                    atomic_inc((((&raw mut (*((*(tx_pkt)).sys)).xmit_eot_cnt)) as *mut atomic_t));
                    tasklet_schedule((((&raw mut (*((*(tx_pkt)).sys)).tasklet)) as *mut tasklet_struct));
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d received unexpected event id %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_irq_tx_notify_cb\0".as_ptr()) as *const u8), (6547 as i32), (*(notify)).evt_id) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d received unexpected event id %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_irq_tx_notify_cb\0".as_ptr()) as *const u8), (6547 as i32), (*(notify)).evt_id);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d received unexpected event id %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_irq_tx_notify_cb\0".as_ptr()) as *const u8), (6547 as i32), (*(notify)).evt_id);
                        }
                    }
                }
            }
        },
    }
}

// source line 6551
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __ipa_gsi_irq_rx_scedule_poll(mut sys: *mut ipa3_sys_context) {
    let mut clk_off: bool = ((1 as i32)) != 0;
    let mut client_type: u32 = 0 as u32;
    atomic_set((((&raw mut (*(sys)).curr_polling_state)) as *mut atomic_t), (1 as i32));
    __ipa3_update_curr_poll_state((*((*(sys)).ep)).client, (1 as i32));
    ipa3_inc_acquire_wakelock();
    if (((((*((*(sys)).ep)).client) == ((((35 as i32)) as u32)))) || ((((*((*(sys)).ep)).client) == ((((95 as i32)) as u32))))) {
        client_type = (((95 as i32)) as u32);
    } else {
        if (((((*((*(sys)).ep)).client) == ((((33 as i32)) as u32)))) || ((((*((*(sys)).ep)).client) == ((((127 as i32)) as u32))))) {
            client_type = (((127 as i32)) as u32);
        } else {
            client_type = (*((*(sys)).ep)).client;
        }
    }
    if (((((((((ipa_net_initialized) as i32)) != 0) && (!((*(sys)).napi_obj).is_null()))) || ((((*((*(sys)).ep)).client) == ((((105 as i32)) as u32)))))) || ((((*((*(sys)).ep)).client) == ((((121 as i32)) as u32))))) {
        clk_off = ({ let mut __ret: i32 = (0 as i32);
{
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
    (log_info).line = (6578 as i32);
    (log_info).r#type = (0 as u32);
    (log_info).id_string = (if ((((client_type) < ((0 as u32)))) || (((client_type) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((client_type) as isize)) });
    __ret = ipa3_inc_client_enable_clks_no_block((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
}
__ret }) != 0;
    }
    if (((((!(clk_off))) && ((((ipa_net_initialized) as i32)) != 0))) && (!((*(sys)).napi_obj).is_null())) {
        trace_ipa3_napi_schedule((((*((*(sys)).ep)).client) as u64));
        napi_schedule((*(sys)).napi_obj);
    } else {
        if (((!(clk_off))) && ((((*((*(sys)).ep)).client) == ((((121 as i32)) as u32))))) {
            trace_ipa3_napi_schedule((((*((*(sys)).ep)).client) as u64));
            napi_schedule((((&raw mut (*(sys)).napi_rx)) as *mut napi_struct));
        } else {
            if (((!(clk_off))) && ((((*((*(sys)).ep)).client) == ((((105 as i32)) as u32))))) {
                tasklet_schedule((((&raw mut (*(sys)).tasklet)) as *mut tasklet_struct));
            } else {
                queue_work((*(sys)).wq, (((&raw mut (*(sys)).work)) as *mut work_struct));
            }
        }
    }
}

// source line 6593
unsafe extern "C" fn ipa_gsi_irq_rx_notify_cb(mut notify: *mut gsi_chan_xfer_notify) {
    let mut sys: *mut ipa3_sys_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_sys_context);
    if (!(!(notify).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d gsi notify is NULL.\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_irq_rx_notify_cb\0".as_ptr()) as *const u8), (6598 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d gsi notify is NULL.\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_irq_rx_notify_cb\0".as_ptr()) as *const u8), (6598 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d gsi notify is NULL.\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_irq_rx_notify_cb\0".as_ptr()) as *const u8), (6598 as i32));
                    }
                }
            }
        }
        return;
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d event %d notified\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_irq_rx_notify_cb\0".as_ptr()) as *const u8), (6601 as i32), (*(notify)).evt_id);
            }
        }
    }
    sys = (((*(notify)).chan_user_data) as *mut ipa3_sys_context);
    (*((*(sys)).ep)).xfer_notify_valid = ((0 as i32)) != 0;
    (*((*(sys)).ep)).xfer_notify = (*(notify));
    match (((*(notify)).evt_id) as i128) {
        2 | 4 => '__kf_sw_1: {
            atomic_set((((&raw mut ((*(ipa3_ctx)).transport_pm).eot_activity)) as *mut atomic_t), (1 as i32));
            if (!((atomic_read((((((&raw mut (*(sys)).curr_polling_state)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
                gsi_config_channel_mode((*((*(sys)).ep)).gsi_chan_hdl, (((1 as i32)) as u32));
                __ipa_gsi_irq_rx_scedule_poll(sys);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d received unexpected event id %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_irq_rx_notify_cb\0".as_ptr()) as *const u8), (6627 as i32), (*(notify)).evt_id) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d received unexpected event id %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_irq_rx_notify_cb\0".as_ptr()) as *const u8), (6627 as i32), (*(notify)).evt_id);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d received unexpected event id %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_irq_rx_notify_cb\0".as_ptr()) as *const u8), (6627 as i32), (*(notify)).evt_id);
                        }
                    }
                }
            }
        },
    }
}

// source line 6631
unsafe extern "C" fn ipa_dma_gsi_irq_rx_notify_cb(mut notify: *mut gsi_chan_xfer_notify) {
    let mut sys: *mut ipa3_sys_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_sys_context);
    if (!(!(notify).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d gsi notify is NULL.\n\0".as_ptr()) as *const u8), ((b"ipa_dma_gsi_irq_rx_notify_cb\0".as_ptr()) as *const u8), (6636 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d gsi notify is NULL.\n\0".as_ptr()) as *const u8), ((b"ipa_dma_gsi_irq_rx_notify_cb\0".as_ptr()) as *const u8), (6636 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d gsi notify is NULL.\n\0".as_ptr()) as *const u8), ((b"ipa_dma_gsi_irq_rx_notify_cb\0".as_ptr()) as *const u8), (6636 as i32));
                    }
                }
            }
        }
        return;
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d event %d notified\n\0".as_ptr()) as *const u8), ((b"ipa_dma_gsi_irq_rx_notify_cb\0".as_ptr()) as *const u8), (6639 as i32), (*(notify)).evt_id);
            }
        }
    }
    sys = (((*(notify)).chan_user_data) as *mut ipa3_sys_context);
    if (((*((*(sys)).ep)).client) == ((((45 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d IRQ_RX Callback was called for DMA_SYNC_CONS.\n\0".as_ptr()) as *const u8), ((b"ipa_dma_gsi_irq_rx_notify_cb\0".as_ptr()) as *const u8), (6643 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IRQ_RX Callback was called for DMA_SYNC_CONS.\n\0".as_ptr()) as *const u8), ((b"ipa_dma_gsi_irq_rx_notify_cb\0".as_ptr()) as *const u8), (6643 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IRQ_RX Callback was called for DMA_SYNC_CONS.\n\0".as_ptr()) as *const u8), ((b"ipa_dma_gsi_irq_rx_notify_cb\0".as_ptr()) as *const u8), (6643 as i32));
                    }
                }
            }
        }
        return;
    }
    (*((*(sys)).ep)).xfer_notify_valid = ((0 as i32)) != 0;
    (*((*(sys)).ep)).xfer_notify = (*(notify));
    match (((*(notify)).evt_id) as i128) {
        2 => '__kf_sw_1: {
            if (!((atomic_read((((((&raw mut (*(sys)).curr_polling_state)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
                gsi_config_channel_mode((*((*(sys)).ep)).gsi_chan_hdl, (((1 as i32)) as u32));
                ipa3_inc_acquire_wakelock();
                atomic_set((((&raw mut (*(sys)).curr_polling_state)) as *mut atomic_t), (1 as i32));
                queue_work((*(sys)).wq, (((&raw mut (*(sys)).work)) as *mut work_struct));
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d received unexpected event id %d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_gsi_irq_rx_notify_cb\0".as_ptr()) as *const u8), (6662 as i32), (*(notify)).evt_id) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d received unexpected event id %d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_gsi_irq_rx_notify_cb\0".as_ptr()) as *const u8), (6662 as i32), (*(notify)).evt_id);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d received unexpected event id %d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_gsi_irq_rx_notify_cb\0".as_ptr()) as *const u8), (6662 as i32), (*(notify)).evt_id);
                        }
                    }
                }
            }
        },
    }
}

// source line 6666
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_dealloc_common_event_ring() {
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (6668 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_dealloc_common_event_ring\0".as_ptr()) as *const u8);
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    gsi_dealloc_evt_ring((*(ipa3_ctx)).gsi_evt_comm_hdl);
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (6670 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_dealloc_common_event_ring\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
}

// source line 6673
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_alloc_common_event_ring() -> i32 {
    let mut gsi_evt_ring_props: gsi_evt_ring_props = core::mem::zeroed::<gsi_evt_ring_props>();
    let mut evt_dma_addr: u64 = 0 as u64;
    let mut evt_rp_dma_addr: u64 = 0 as u64;
    let mut result: i32 = 0 as i32;
    '__lbl_fail_alloc_rp: {
        '__lbl_fail_alloc_evt_ring: {
            evt_dma_addr = (0 as u64);
            evt_rp_dma_addr = (0 as u64);
            memset((((((&raw mut (gsi_evt_ring_props))) as *mut gsi_evt_ring_props)) as *mut core::ffi::c_void), (0 as i32), (128u64));
            (gsi_evt_ring_props).intf = (((2 as i32)) as u32);
            (gsi_evt_ring_props).intr = (((1 as i32)) as u32);
            (gsi_evt_ring_props).re_size = (((16 as i32)) as u32);
            (gsi_evt_ring_props).ring_len = (((31744 as i32)) as u32);
            (gsi_evt_ring_props).ring_base_vaddr = dma_alloc_coherent((*(ipa3_ctx)).pdev, (((gsi_evt_ring_props).ring_len) as u64), (((&raw mut (evt_dma_addr))) as *mut u64), (3264 as u32));
            if (!(!((gsi_evt_ring_props).ring_base_vaddr).is_null())) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d fail to dma alloc %u bytes\n\0".as_ptr()) as *const u8), ((b"ipa3_alloc_common_event_ring\0".as_ptr()) as *const u8), (6692 as i32), (gsi_evt_ring_props).ring_len) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to dma alloc %u bytes\n\0".as_ptr()) as *const u8), ((b"ipa3_alloc_common_event_ring\0".as_ptr()) as *const u8), (6692 as i32), (gsi_evt_ring_props).ring_len);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to dma alloc %u bytes\n\0".as_ptr()) as *const u8), ((b"ipa3_alloc_common_event_ring\0".as_ptr()) as *const u8), (6692 as i32), (gsi_evt_ring_props).ring_len);
                            }
                        }
                    }
                }
                return ((12 as i32)).wrapping_neg();
            }
            (gsi_evt_ring_props).ring_base_addr = evt_dma_addr;
            (gsi_evt_ring_props).int_modt = (0 as u16);
            (gsi_evt_ring_props).int_modc = (((1 as i32)) as u8);
            if (*(ipa3_ctx)).ipa_gpi_event_rp_ddr {
                (gsi_evt_ring_props).rp_update_vaddr = dma_alloc_coherent((*(ipa3_ctx)).pdev, (((8 as i32)) as u64), (((&raw mut (evt_rp_dma_addr))) as *mut u64), (3264 as u32));
                if (!(!((gsi_evt_ring_props).rp_update_vaddr).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d fail to dma alloc %u bytes\n\0".as_ptr()) as *const u8), ((b"ipa3_alloc_common_event_ring\0".as_ptr()) as *const u8), (6706 as i32), (8 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to dma alloc %u bytes\n\0".as_ptr()) as *const u8), ((b"ipa3_alloc_common_event_ring\0".as_ptr()) as *const u8), (6706 as i32), (8 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to dma alloc %u bytes\n\0".as_ptr()) as *const u8), ((b"ipa3_alloc_common_event_ring\0".as_ptr()) as *const u8), (6706 as i32), (8 as i32));
                                }
                            }
                        }
                    }
                    result = ((12 as i32)).wrapping_neg();
                    break '__lbl_fail_alloc_rp;
                }
                (gsi_evt_ring_props).rp_update_addr = evt_rp_dma_addr;
            } else {
                (gsi_evt_ring_props).rp_update_addr = (0 as u64);
            }
            (gsi_evt_ring_props).exclusive = ((0 as i32)) != 0;
            (gsi_evt_ring_props).err_cb = Some(ipa_gsi_evt_ring_err_cb);
            (gsi_evt_ring_props).user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            result = gsi_alloc_evt_ring((((&raw mut (gsi_evt_ring_props))) as *mut gsi_evt_ring_props), (*(ipa3_ctx)).gsi_dev_hdl, (((&raw mut (*(ipa3_ctx)).gsi_evt_comm_hdl)) as *mut u64));
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d gsi_alloc_evt_ring failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_alloc_common_event_ring\0".as_ptr()) as *const u8), (6722 as i32), result) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d gsi_alloc_evt_ring failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_alloc_common_event_ring\0".as_ptr()) as *const u8), (6722 as i32), result);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d gsi_alloc_evt_ring failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_alloc_common_event_ring\0".as_ptr()) as *const u8), (6722 as i32), result);
                            }
                        }
                    }
                }
                break '__lbl_fail_alloc_evt_ring;
            }
            (*(ipa3_ctx)).gsi_evt_comm_ring_rem = (((31744 as i32)) as u32);
            return (0 as i32);
        } // label: fail_alloc_evt_ring
        if !((gsi_evt_ring_props).rp_update_vaddr).is_null() {
            dma_free_coherent((*(ipa3_ctx)).pdev, (((8 as i32)) as u64), (gsi_evt_ring_props).rp_update_vaddr, evt_rp_dma_addr);
        }
    } // label: fail_alloc_rp
    dma_free_coherent((*(ipa3_ctx)).pdev, (((gsi_evt_ring_props).ring_len) as u64), (gsi_evt_ring_props).ring_base_vaddr, evt_dma_addr);
    return result;
    0 as i32
}

// source line 6741
unsafe extern "C" fn ipa_gsi_setup_channel(mut r#in: *mut ipa_sys_connect_params, mut ep: *mut ipa3_ep_context) -> i32 {
    let mut ring_size: u32 = 0 as u32;
    let mut result: i32 = 0 as i32;
    let mut mem_flag: u32 = 0 as u32;
    let mut wan_coal_ep_id: u32 = 0 as u32;
    let mut lan_coal_ep_id: u32 = 0 as u32;
    let mut __ret_warn_on: i32 = 0 as i32;
    '__lbl_fail_setup_event_ring: {
        '__lbl_fail_setup_transfer_ring: {
            mem_flag = (3264 as u32);
            if (((((((((((((((((*(r#in)).client) == ((((35 as i32)) as u32)))) || ((((*(r#in)).client) == ((((95 as i32)) as u32)))))) || ((((((*(r#in)).client) == ((((33 as i32)) as u32)))) || ((((*(r#in)).client) == ((((127 as i32)) as u32)))))))) || ((((*(r#in)).client) == ((((105 as i32)) as u32)))))) || ((((*(r#in)).client) == ((((104 as i32)) as u32)))))) || ((((*(r#in)).client) == ((((121 as i32)) as u32)))))) || ((((*(r#in)).client) == ((((120 as i32)) as u32)))))) || ((((*(r#in)).client) == ((((34 as i32)) as u32))))) {
                mem_flag = (2080 as u32);
            }
            if (!(!(ep).is_null())) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d EP context is empty\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_channel\0".as_ptr()) as *const u8), (6759 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d EP context is empty\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_channel\0".as_ptr()) as *const u8), (6759 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d EP context is empty\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_channel\0".as_ptr()) as *const u8), (6759 as i32));
                            }
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            ring_size = (((((2 as i32)) as u32)).wrapping_mul((*(r#in)).desc_fifo_sz));
            (*(ep)).gsi_evt_ring_hdl = (((!((0 as i32)))) as u64);
            if ((!((*(ep)).sys).is_null()) && (((((*((*(ep)).sys)).use_comm_evt_ring) as i32)) != 0)) {
                if (((*(ipa3_ctx)).gsi_evt_comm_ring_rem) < (ring_size)) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d not enough space in common event ring\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_channel\0".as_ptr()) as *const u8), (6772 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d not enough space in common event ring\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_channel\0".as_ptr()) as *const u8), (6772 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d not enough space in common event ring\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_channel\0".as_ptr()) as *const u8), (6772 as i32));
                                }
                            }
                        }
                    }
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d available: %d needed: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_channel\0".as_ptr()) as *const u8), (6775 as i32), (*(ipa3_ctx)).gsi_evt_comm_ring_rem, ring_size) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d available: %d needed: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_channel\0".as_ptr()) as *const u8), (6775 as i32), (*(ipa3_ctx)).gsi_evt_comm_ring_rem, ring_size);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d available: %d needed: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_channel\0".as_ptr()) as *const u8), (6775 as i32), (*(ipa3_ctx)).gsi_evt_comm_ring_rem, ring_size);
                                }
                            }
                        }
                    }
                    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_dp_55();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                    return ((14 as i32)).wrapping_neg();
                }
                { let __lp = ((&raw mut (*(ipa3_ctx)).gsi_evt_comm_ring_rem)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(ring_size); *__lp = __nv; __nv };
                (*(ep)).gsi_evt_ring_hdl = (*(ipa3_ctx)).gsi_evt_comm_hdl;
            } else {
                if (((*(r#in)).client) == ((((95 as i32)) as u32))) {
                    result = ipa_gsi_setup_event_ring(ep, (((31744 as i32)) as u32), mem_flag);
                    if (result) != 0 {
                        break '__lbl_fail_setup_event_ring;
                    }
                } else {
                    if (((((*(r#in)).client) == ((((35 as i32)) as u32)))) && ((((({ let __v: u32 = ((ipa_get_ep_mapping((((95 as i32)) as u32))) as u32); wan_coal_ep_id = __v; __v }) != (((((1 as i32)).wrapping_neg()) as u32)))) && (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((wan_coal_ep_id) as isize))).valid) == ((1 as i32))))))) {
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Wan consumer pipe configured\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_channel\0".as_ptr()) as *const u8), (6789 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Wan consumer pipe configured\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_channel\0".as_ptr()) as *const u8), (6789 as i32));
                                    }
                                }
                            }
                        }
                        result = ipa_gsi_setup_coal_def_channel(r#in, ep, (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((wan_coal_ep_id) as isize))) as *mut ipa3_ep_context));
                        if (result) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d Failed to setup default coal GSI channel\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_channel\0".as_ptr()) as *const u8), (6793 as i32)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to setup default coal GSI channel\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_channel\0".as_ptr()) as *const u8), (6793 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to setup default coal GSI channel\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_channel\0".as_ptr()) as *const u8), (6793 as i32));
                                        }
                                    }
                                }
                            }
                            break '__lbl_fail_setup_event_ring;
                        }
                        return result;
                    } else {
                        if (((*(r#in)).client) == ((((127 as i32)) as u32))) {
                            result = ipa_gsi_setup_event_ring(ep, (((31744 as i32)) as u32), mem_flag);
                            if (result) != 0 {
                                break '__lbl_fail_setup_event_ring;
                            }
                        } else {
                            if (((((*(r#in)).client) == ((((33 as i32)) as u32)))) && ((((({ let __v: u32 = ((ipa_get_ep_mapping((((127 as i32)) as u32))) as u32); lan_coal_ep_id = __v; __v }) != (((((1 as i32)).wrapping_neg()) as u32)))) && (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((lan_coal_ep_id) as isize))).valid) == ((1 as i32))))))) {
                                {
                                    (0 as i32);
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Lan consumer pipe configured\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_channel\0".as_ptr()) as *const u8), (6804 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Lan consumer pipe configured\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_channel\0".as_ptr()) as *const u8), (6804 as i32));
                                            }
                                        }
                                    }
                                }
                                result = ipa_gsi_setup_coal_def_channel(r#in, ep, (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((lan_coal_ep_id) as isize))) as *mut ipa3_ep_context));
                                if (result) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d Failed to setup default coal GSI channel\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_channel\0".as_ptr()) as *const u8), (6808 as i32)) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to setup default coal GSI channel\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_channel\0".as_ptr()) as *const u8), (6808 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to setup default coal GSI channel\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_channel\0".as_ptr()) as *const u8), (6808 as i32));
                                                }
                                            }
                                        }
                                    }
                                    break '__lbl_fail_setup_event_ring;
                                }
                                return result;
                            } else {
                                if ((((!((*(ep)).sys).is_null()) && ((((*((*(ep)).sys)).policy) != ((((1 as i32)) as u32)))))) || ((((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))))) {
                                    result = ipa_gsi_setup_event_ring(ep, ring_size, mem_flag);
                                    if (result) != 0 {
                                        break '__lbl_fail_setup_event_ring;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            result = ipa_gsi_setup_transfer_ring(ep, ring_size, (*(ep)).sys, mem_flag);
            if (result) != 0 {
                break '__lbl_fail_setup_transfer_ring;
            }
            if (((*(ep)).client) == ((((45 as i32)) as u32))) {
                gsi_config_channel_mode((*(ep)).gsi_chan_hdl, (((1 as i32)) as u32));
            }
            return (0 as i32);
        } // label: fail_setup_transfer_ring
        if !(((*(ep)).gsi_mem_info).evt_ring_base_vaddr).is_null() {
            dma_free_coherent((*(ipa3_ctx)).pdev, ((((*(ep)).gsi_mem_info).evt_ring_len) as u64), ((*(ep)).gsi_mem_info).evt_ring_base_vaddr, ((*(ep)).gsi_mem_info).evt_ring_base_addr);
        }
    } // label: fail_setup_event_ring
    {
        { {
}
_printk(((b"\x013ipa %s:%d Return with err: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_channel\0".as_ptr()) as *const u8), (6834 as i32), result) };
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Return with err: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_channel\0".as_ptr()) as *const u8), (6834 as i32), result);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Return with err: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_channel\0".as_ptr()) as *const u8), (6834 as i32), result);
                }
            }
        }
    }
    return result;
    0 as i32
}

// source line 6838
unsafe extern "C" fn ipa3_ring_alloc(mut dev: *mut device, mut size: u64, mut dma_handle: *mut u64, mut gfp: u32) -> *mut core::ffi::c_void {
    let mut va_addr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut retry_cnt: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                retry_cnt = (0 as i32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: alloc
            1 => {
                va_addr = dma_alloc_coherent(dev, size, dma_handle, gfp);
                if (!(!(va_addr).is_null())) {
                    if ((retry_cnt) < ((5 as i32))) {
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Fail to dma alloc retry cnt = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_ring_alloc\0".as_ptr()) as *const u8), (6849 as i32), retry_cnt);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Fail to dma alloc retry cnt = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_ring_alloc\0".as_ptr()) as *const u8), (6849 as i32), retry_cnt);
                                    }
                                }
                            }
                        }
                        { let __old = retry_cnt; let __nv = (__old).wrapping_add(1); retry_cnt = __nv; __old };
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                    if ((gfp) == ((2080 as u32))) {
                        gfp = (3264 as u32);
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d fail to dma alloc %zu bytes\n\0".as_ptr()) as *const u8), ((b"ipa3_ring_alloc\0".as_ptr()) as *const u8), (6858 as i32), size) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to dma alloc %zu bytes\n\0".as_ptr()) as *const u8), ((b"ipa3_ring_alloc\0".as_ptr()) as *const u8), (6858 as i32), size);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to dma alloc %zu bytes\n\0".as_ptr()) as *const u8), ((b"ipa3_ring_alloc\0".as_ptr()) as *const u8), (6858 as i32), size);
                                }
                            }
                        }
                    }
                    ipa_assert();
                }
                return va_addr;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 6865
unsafe extern "C" fn ipa_gsi_setup_event_ring(mut ep: *mut ipa3_ep_context, mut ring_size: u32, mut mem_flag: u32) -> i32 {
    let mut gsi_evt_ring_props: gsi_evt_ring_props = core::mem::zeroed::<gsi_evt_ring_props>();
    let mut evt_dma_addr: u64 = 0 as u64;
    let mut evt_rp_dma_addr: u64 = 0 as u64;
    let mut result: i32 = 0 as i32;
    '__lbl_fail_alloc_rp: {
        '__lbl_fail_alloc_evt_ring: {
            evt_dma_addr = (0 as u64);
            evt_rp_dma_addr = (0 as u64);
            memset((((((&raw mut (gsi_evt_ring_props))) as *mut gsi_evt_ring_props)) as *mut core::ffi::c_void), (0 as i32), (128u64));
            (gsi_evt_ring_props).intf = (((2 as i32)) as u32);
            if ((((*(ipa3_ctx)).gsi_msi_addr) != 0) && ((((((*(ep)).client) == ((((121 as i32)) as u32)))) || ((((*(ep)).client) == ((((105 as i32)) as u32))))))) {
                (gsi_evt_ring_props).intr = (0 as u32);
            } else {
                (gsi_evt_ring_props).intr = (((1 as i32)) as u32);
            }
            (gsi_evt_ring_props).re_size = (((16 as i32)) as u32);
            (gsi_evt_ring_props).ring_len = ring_size;
            (gsi_evt_ring_props).ring_base_vaddr = ipa3_ring_alloc((*(ipa3_ctx)).pdev, (((gsi_evt_ring_props).ring_len) as u64), (((&raw mut (evt_dma_addr))) as *mut u64), mem_flag);
            (gsi_evt_ring_props).ring_base_addr = evt_dma_addr;
            ((*(ep)).gsi_mem_info).evt_ring_len = (gsi_evt_ring_props).ring_len;
            ((*(ep)).gsi_mem_info).evt_ring_base_addr = (gsi_evt_ring_props).ring_base_addr;
            ((*(ep)).gsi_mem_info).evt_ring_base_vaddr = (gsi_evt_ring_props).ring_base_vaddr;
            if ((!((*(ep)).sys).is_null()) && (!((*((*(ep)).sys)).napi_obj).is_null())) {
                (gsi_evt_ring_props).int_modt = (((16 as i32)) as u16);
                (gsi_evt_ring_props).int_modc = (((20 as i32)) as u8);
            } else {
                (gsi_evt_ring_props).int_modt = (((16 as i32)) as u16);
                (gsi_evt_ring_props).int_modc = (((1 as i32)) as u8);
            }
            if ((((!((*(ep)).sys).is_null()) && (((((*((*(ep)).sys)).ext_ioctl_v2) as i32)) != 0))) && ((((((((((((((((*(ep)).client) == ((((34 as i32)) as u32)))) || ((((*(ep)).client) == ((((35 as i32)) as u32)))))) || ((((*(ep)).client) == ((((95 as i32)) as u32)))))) || ((((*(ep)).client) == ((((104 as i32)) as u32)))))) || ((((*(ep)).client) == ((((105 as i32)) as u32)))))) || ((((*(ep)).client) == ((((120 as i32)) as u32)))))) || ((((*(ep)).client) == ((((121 as i32)) as u32))))))) {
                (gsi_evt_ring_props).int_modt = (((*((*(ep)).sys)).int_modt) as u16);
                (gsi_evt_ring_props).int_modc = (((*((*(ep)).sys)).int_modc) as u8);
            }
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client=%d moderation threshold cycles=%u cnt=%u\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_event_ring\0".as_ptr()) as *const u8), (6919 as i32), (*(ep)).client, (((gsi_evt_ring_props).int_modt) as i32), (((gsi_evt_ring_props).int_modc) as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client=%d moderation threshold cycles=%u cnt=%u\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_event_ring\0".as_ptr()) as *const u8), (6919 as i32), (*(ep)).client, (((gsi_evt_ring_props).int_modt) as i32), (((gsi_evt_ring_props).int_modc) as i32));
                        }
                    }
                }
            }
            if (*(ipa3_ctx)).ipa_gpi_event_rp_ddr {
                (gsi_evt_ring_props).rp_update_vaddr = dma_alloc_coherent((*(ipa3_ctx)).pdev, (((8 as i32)) as u64), (((&raw mut (evt_rp_dma_addr))) as *mut u64), (3264 as u32));
                if (!(!((gsi_evt_ring_props).rp_update_vaddr).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d fail to dma alloc %u bytes\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_event_ring\0".as_ptr()) as *const u8), (6927 as i32), (8 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to dma alloc %u bytes\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_event_ring\0".as_ptr()) as *const u8), (6927 as i32), (8 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to dma alloc %u bytes\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_event_ring\0".as_ptr()) as *const u8), (6927 as i32), (8 as i32));
                                }
                            }
                        }
                    }
                    result = ((12 as i32)).wrapping_neg();
                    break '__lbl_fail_alloc_rp;
                }
                (gsi_evt_ring_props).rp_update_addr = evt_rp_dma_addr;
            } else {
                (gsi_evt_ring_props).rp_update_addr = (0 as u64);
            }
            ((*(ep)).gsi_mem_info).evt_ring_rp_addr = (gsi_evt_ring_props).rp_update_addr;
            ((*(ep)).gsi_mem_info).evt_ring_rp_vaddr = (gsi_evt_ring_props).rp_update_vaddr;
            (gsi_evt_ring_props).exclusive = ((1 as i32)) != 0;
            (gsi_evt_ring_props).err_cb = Some(ipa_gsi_evt_ring_err_cb);
            (gsi_evt_ring_props).user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            result = gsi_alloc_evt_ring((((&raw mut (gsi_evt_ring_props))) as *mut gsi_evt_ring_props), (*(ipa3_ctx)).gsi_dev_hdl, (((&raw mut (*(ep)).gsi_evt_ring_hdl)) as *mut u64));
            if ((result) != ((0 as i32))) {
                break '__lbl_fail_alloc_evt_ring;
            }
            return (0 as i32);
        } // label: fail_alloc_evt_ring
        if !((gsi_evt_ring_props).rp_update_vaddr).is_null() {
            dma_free_coherent((*(ipa3_ctx)).pdev, (((8 as i32)) as u64), (gsi_evt_ring_props).rp_update_vaddr, evt_rp_dma_addr);
            ((*(ep)).gsi_mem_info).evt_ring_rp_addr = (0 as u64);
            ((*(ep)).gsi_mem_info).evt_ring_rp_vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        }
    } // label: fail_alloc_rp
    if !(((*(ep)).gsi_mem_info).evt_ring_base_vaddr).is_null() {
        dma_free_coherent((*(ipa3_ctx)).pdev, ((((*(ep)).gsi_mem_info).evt_ring_len) as u64), ((*(ep)).gsi_mem_info).evt_ring_base_vaddr, ((*(ep)).gsi_mem_info).evt_ring_base_addr);
    }
    {
        { {
}
_printk(((b"\x013ipa %s:%d Return with err: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_event_ring\0".as_ptr()) as *const u8), (6966 as i32), result) };
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Return with err: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_event_ring\0".as_ptr()) as *const u8), (6966 as i32), result);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Return with err: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_event_ring\0".as_ptr()) as *const u8), (6966 as i32), result);
                }
            }
        }
    }
    return result;
    0 as i32
}

// source line 6970
unsafe extern "C" fn ipa_gsi_setup_transfer_ring(mut ep: *mut ipa3_ep_context, mut ring_size: u32, mut user_data: *mut ipa3_sys_context, mut mem_flag: u32) -> i32 {
    let mut dma_addr: u64 = 0 as u64;
    let mut ch_scratch: gsi_channel_scratch = core::mem::zeroed::<gsi_channel_scratch>();
    let mut gsi_channel_props: gsi_chan_props = core::mem::zeroed::<gsi_chan_props>();
    let mut gsi_ep_info: *const ipa_gsi_ep_config = (core::ptr::null_mut::<core::ffi::c_void>() as *const ipa_gsi_ep_config);
    let mut result: i32 = 0 as i32;
    let mut __ret_warn_on: i32 = 0 as i32;
    '__lbl_fail_get_gsi_ep_info: {
        '__lbl_fail_alloc_channel: {
            '__lbl_fail_write_channel_scratch: {
                memset((((((&raw mut (gsi_channel_props))) as *mut gsi_chan_props)) as *mut core::ffi::c_void), (0 as i32), (120u64));
                if (((((*(ep)).client) == ((((127 as i32)) as u32)))) || ((((*(ep)).client) == ((((95 as i32)) as u32))))) {
                    (gsi_channel_props).prot = (((5 as i32)) as u32);
                } else {
                    (gsi_channel_props).prot = (((2 as i32)) as u32);
                }
                if (((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((0 as u32))))) {
                    (gsi_channel_props).dir = (((1 as i32)) as u32);
                    if (((((((*(ep)).client) == ((((34 as i32)) as u32)))) || ((((*(ep)).client) == ((((32 as i32)) as u32)))))) || ((((*(ep)).client) == ((((120 as i32)) as u32))))) {
                        (gsi_channel_props).tx_poll = (*(ipa3_ctx)).tx_poll;
                    } else {
                        (gsi_channel_props).tx_poll = ((0 as i32)) != 0;
                    }
                } else {
                    (gsi_channel_props).dir = (0 as u32);
                    if !((*(ep)).sys).is_null() {
                        (gsi_channel_props).max_re_expected = (((*((*(ep)).sys)).rx_pool_sz) as u16);
                    }
                }
                gsi_ep_info = ipa_get_gsi_ep_info((*(ep)).client);
                if (!(!(gsi_ep_info).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d Failed getting GSI EP info for client=%d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_transfer_ring\0".as_ptr()) as *const u8), (7001 as i32), (*(ep)).client) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed getting GSI EP info for client=%d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_transfer_ring\0".as_ptr()) as *const u8), (7001 as i32), (*(ep)).client);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed getting GSI EP info for client=%d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_transfer_ring\0".as_ptr()) as *const u8), (7001 as i32), (*(ep)).client);
                                }
                            }
                        }
                    }
                    result = ((22 as i32)).wrapping_neg();
                    break '__lbl_fail_get_gsi_ep_info;
                } else {
                    (gsi_channel_props).ch_id = (((*(gsi_ep_info)).ipa_gsi_chan_num) as u8);
                }
                (gsi_channel_props).evt_ring_hdl = (*(ep)).gsi_evt_ring_hdl;
                (gsi_channel_props).re_size = (((16 as i32)) as u32);
                (gsi_channel_props).ring_len = ring_size;
                (gsi_channel_props).ring_base_vaddr = ipa3_ring_alloc((*(ipa3_ctx)).pdev, (((gsi_channel_props).ring_len) as u64), (((&raw mut (dma_addr))) as *mut u64), mem_flag);
                (gsi_channel_props).ring_base_addr = dma_addr;
                ((*(ep)).gsi_mem_info).chan_ring_len = (gsi_channel_props).ring_len;
                ((*(ep)).gsi_mem_info).chan_ring_base_addr = (gsi_channel_props).ring_base_addr;
                ((*(ep)).gsi_mem_info).chan_ring_base_vaddr = (gsi_channel_props).ring_base_vaddr;
                if (((*(ipa3_ctx)).ipa_hw_type) >= ((((14 as i32)) as u32))) {
                    (gsi_channel_props).use_db_eng = (0 as u32);
                } else {
                    (gsi_channel_props).use_db_eng = (((1 as i32)) as u32);
                }
                (gsi_channel_props).max_prefetch = (0 as u32);
                if (((*(ep)).client) == ((((36 as i32)) as u32))) {
                    (gsi_channel_props).low_weight = (((15 as i32)) as u8);
                } else {
                    (gsi_channel_props).low_weight = (((1 as i32)) as u8);
                }
                (gsi_channel_props).db_in_bytes = (((1 as i32)) as u8);
                if (((((*(ep)).client) == ((((120 as i32)) as u32)))) || ((((*(ep)).client) == ((((121 as i32)) as u32))))) {
                    (gsi_channel_props).low_latency_en = (((1 as i32)) as u8);
                }
                (gsi_channel_props).prefetch_mode = (*(gsi_ep_info)).prefetch_mode;
                (gsi_channel_props).empty_lvl_threshold = (*(gsi_ep_info)).prefetch_threshold;
                (gsi_channel_props).chan_user_data = ((user_data) as *mut core::ffi::c_void);
                (gsi_channel_props).err_cb = Some(ipa_gsi_chan_err_cb);
                if (((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((0 as u32))))) {
                    (gsi_channel_props).xfer_cb = Some(ipa_gsi_irq_tx_notify_cb);
                } else {
                    (gsi_channel_props).xfer_cb = Some(ipa_gsi_irq_rx_notify_cb);
                }
                if (((((*(ep)).client) == ((((45 as i32)) as u32)))) || ((((*(ep)).client) == ((((47 as i32)) as u32))))) {
                    (gsi_channel_props).xfer_cb = Some(ipa_dma_gsi_irq_rx_notify_cb);
                }
                if (((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))) {
                    (gsi_channel_props).cleanup_cb = Some(free_rx_pkt);
                }
                if ((((((*(ipa3_ctx)).ipa_wan_skb_page) as i32)) != 0) && ((((((((*(ep)).client) == ((((35 as i32)) as u32)))) || ((((*(ep)).client) == ((((95 as i32)) as u32)))))) || ((((*(ep)).client) == ((((121 as i32)) as u32))))))) {
                    (gsi_channel_props).cleanup_cb = Some(free_rx_page);
                }
                result = gsi_alloc_channel((((&raw mut (gsi_channel_props))) as *mut gsi_chan_props), (*(ipa3_ctx)).gsi_dev_hdl, (((&raw mut (*(ep)).gsi_chan_hdl)) as *mut u64));
                if ((result) != ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d Failed to alloc GSI chan.\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_transfer_ring\0".as_ptr()) as *const u8), (7061 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to alloc GSI chan.\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_transfer_ring\0".as_ptr()) as *const u8), (7061 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to alloc GSI chan.\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_transfer_ring\0".as_ptr()) as *const u8), (7061 as i32));
                                }
                            }
                        }
                    }
                    break '__lbl_fail_alloc_channel;
                }
                memset((((((&raw mut (ch_scratch))) as *mut gsi_channel_scratch)) as *mut core::ffi::c_void), (0 as i32), (24u64));
                if (((*(ipa3_ctx)).ipa_hw_type) < ((((14 as i32)) as u32))) {
                    gsi_gpi_channel_scratch::__bf_set_max_outstanding_tre((((&raw mut (ch_scratch).gpi)) as *mut gsi_gpi_channel_scratch), (((((*(gsi_ep_info)).ipa_if_tlv).wrapping_mul((16 as i32)))) as u32));
                    gsi_gpi_channel_scratch::__bf_set_outstanding_threshold((((&raw mut (ch_scratch).gpi)) as *mut gsi_gpi_channel_scratch), (((32 as i32)) as u32));
                }
                if (((*(ipa3_ctx)).ipa_hw_type) >= ((((17 as i32)) as u32))) {
                    gsi_gpi_channel_scratch::__bf_set_dl_nlo_channel((((&raw mut (ch_scratch).gpi)) as *mut gsi_gpi_channel_scratch), (0 as u64));
                }
                result = gsi_write_channel_scratch((*(ep)).gsi_chan_hdl, ch_scratch);
                if ((result) != ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed to write scratch %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_transfer_ring\0".as_ptr()) as *const u8), (7082 as i32), result) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to write scratch %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_transfer_ring\0".as_ptr()) as *const u8), (7082 as i32), result);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to write scratch %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_transfer_ring\0".as_ptr()) as *const u8), (7082 as i32), result);
                                }
                            }
                        }
                    }
                    break '__lbl_fail_write_channel_scratch;
                }
                return (0 as i32);
            } // label: fail_write_channel_scratch
            if ((gsi_dealloc_channel((*(ep)).gsi_chan_hdl)) != ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Failed to dealloc GSI chan.\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_transfer_ring\0".as_ptr()) as *const u8), (7090 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to dealloc GSI chan.\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_transfer_ring\0".as_ptr()) as *const u8), (7090 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to dealloc GSI chan.\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_transfer_ring\0".as_ptr()) as *const u8), (7090 as i32));
                            }
                        }
                    }
                }
                { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_dp_56();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
            }
        } // label: fail_alloc_channel
        dma_free_coherent((*(ipa3_ctx)).pdev, ((((*(ep)).gsi_mem_info).chan_ring_len) as u64), ((*(ep)).gsi_mem_info).chan_ring_base_vaddr, ((*(ep)).gsi_mem_info).chan_ring_base_addr);
    } // label: fail_get_gsi_ep_info
    if (((*(ep)).gsi_evt_ring_hdl) != ((((!((0 as i32)))) as u64))) {
        gsi_dealloc_evt_ring((*(ep)).gsi_evt_ring_hdl);
        (*(ep)).gsi_evt_ring_hdl = (((!((0 as i32)))) as u64);
    }
    return result;
    0 as i32
}

// source line 7105
unsafe extern "C" fn ipa_gsi_setup_coal_def_channel(mut r#in: *mut ipa_sys_connect_params, mut ep: *mut ipa3_ep_context, mut coal_ep: *mut ipa3_ep_context) -> i32 {
    let mut ring_size: u32 = 0 as u32;
    let mut result: i32 = 0 as i32;
    ring_size = (((((2 as i32)) as u32)).wrapping_mul((*(r#in)).desc_fifo_sz));
    (*(ep)).gsi_evt_ring_hdl = (*(coal_ep)).gsi_evt_ring_hdl;
    result = ipa_gsi_setup_transfer_ring(ep, ring_size, (*(coal_ep)).sys, (2080 as u32));
    if (result) != 0 {
        if !(((*(ep)).gsi_mem_info).evt_ring_base_vaddr).is_null() {
            dma_free_coherent((*(ipa3_ctx)).pdev, ((((*(ep)).gsi_mem_info).chan_ring_len) as u64), ((*(ep)).gsi_mem_info).chan_ring_base_vaddr, ((*(ep)).gsi_mem_info).chan_ring_base_addr);
        }
        {
            { {
}
_printk(((b"\x013ipa %s:%d Destroying WAN_COAL_CONS evt_ring\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_coal_def_channel\0".as_ptr()) as *const u8), (7124 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Destroying WAN_COAL_CONS evt_ring\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_coal_def_channel\0".as_ptr()) as *const u8), (7124 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Destroying WAN_COAL_CONS evt_ring\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_coal_def_channel\0".as_ptr()) as *const u8), (7124 as i32));
                    }
                }
            }
        }
        if (((*(ep)).gsi_evt_ring_hdl) != ((((!((0 as i32)))) as u64))) {
            gsi_dealloc_evt_ring((*(ep)).gsi_evt_ring_hdl);
            (*(ep)).gsi_evt_ring_hdl = (((!((0 as i32)))) as u64);
        }
        {
            { {
}
_printk(((b"\x013ipa %s:%d Return with err: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_coal_def_channel\0".as_ptr()) as *const u8), (7129 as i32), result) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Return with err: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_coal_def_channel\0".as_ptr()) as *const u8), (7129 as i32), result);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Return with err: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_setup_coal_def_channel\0".as_ptr()) as *const u8), (7129 as i32), result);
                    }
                }
            }
        }
        return result;
    }
    return (0 as i32);
}

// source line 7135
unsafe extern "C" fn ipa_populate_tag_field(mut desc: *mut ipa3_desc, mut tx_pkt: *mut ipa3_tx_pkt_wrapper, mut tag_pyld_ret: *mut *mut ipahal_imm_cmd_pyld) -> i32 {
    let mut tag_pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut tag_cmd: ipahal_imm_cmd_ip_packet_tag_status = { let mut __init: ipahal_imm_cmd_ip_packet_tag_status = core::mem::zeroed();
__init.tag = (0 as u64);
__init };
    if (((*(desc)).pyld) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        (tag_cmd).tag = pointer_to_tag_wa(tx_pkt);
        tag_pyld = ipahal_construct_imm_cmd((((12 as i32)) as u32), (((((&raw mut (tag_cmd))) as *mut ipahal_imm_cmd_ip_packet_tag_status)) as *const core::ffi::c_void), ((1 as i32)) != 0);
        if core::hint::unlikely((!(!(tag_pyld).is_null()))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Failed to construct ip_packet_tag_status\n\0".as_ptr()) as *const u8), ((b"ipa_populate_tag_field\0".as_ptr()) as *const u8), (7148 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to construct ip_packet_tag_status\n\0".as_ptr()) as *const u8), ((b"ipa_populate_tag_field\0".as_ptr()) as *const u8), (7148 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to construct ip_packet_tag_status\n\0".as_ptr()) as *const u8), ((b"ipa_populate_tag_field\0".as_ptr()) as *const u8), (7148 as i32));
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d tx_pkt sent in tag: 0x%pK\n\0".as_ptr()) as *const u8), ((b"ipa_populate_tag_field\0".as_ptr()) as *const u8), (7155 as i32), tx_pkt);
                }
            }
        }
        (*(desc)).pyld = (((((&raw mut (*(tag_pyld)).data)) as *mut u8)) as *mut core::ffi::c_void);
        (*(desc)).opcode = (*(tag_pyld)).opcode;
        (*(desc)).len = (*(tag_pyld)).len;
        (*(desc)).user1 = ((tag_pyld) as *mut core::ffi::c_void);
        (*(desc)).r#type = (((3 as i32)) as u32);
        (*(desc)).callback = Some(ipa3_tag_destroy_imm);
        (*(tag_pyld_ret)) = tag_pyld;
    }
    return (0 as i32);
}

// source line 7168
unsafe extern "C" fn ipa_poll_gsi_pkt(mut sys: *mut ipa3_sys_context, mut notify: *mut gsi_chan_xfer_notify) -> i32 {
    let mut unused_var: i32 = 0 as i32;
    return ipa_poll_gsi_n_pkt(sys, notify, (1 as i32), (((&raw mut (unused_var))) as *mut i32));
}

// source line 7177
unsafe extern "C" fn ipa_poll_gsi_n_pkt(mut sys: *mut ipa3_sys_context, mut notify: *mut gsi_chan_xfer_notify, mut expected_num: i32, mut actual_num: *mut i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut idx: i32 = (0 as i32);
    let mut poll_num: i32 = (0 as i32);
    if (*((*(sys)).ep)).xfer_notify_valid {
        (*(notify)) = (*((*(sys)).ep)).xfer_notify;
        (*((*(sys)).ep)).xfer_notify_valid = ((0 as i32)) != 0;
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
    }
    if ((expected_num) == (idx)) {
        (*(actual_num)) = idx;
        return (0 as i32);
    }
    ret = gsi_poll_n_channel((*((*(sys)).ep)).gsi_chan_hdl, ((((notify).wrapping_offset((idx) as isize))) as *mut gsi_chan_xfer_notify), ((expected_num).wrapping_sub(idx)), (((&raw mut (poll_num))) as *mut i32));
    if ((ret) == ((9 as i32))) {
        if (idx) != 0 {
            (*(actual_num)) = idx;
            return (0 as i32);
        }
        (*(actual_num)) = (0 as i32);
        return ret;
    } else {
        if ((ret) != ((0 as i32))) {
            if (idx) != 0 {
                (*(actual_num)) = idx;
                return (0 as i32);
            }
            (*(actual_num)) = (0 as i32);
            {
                { {
}
_printk(((b"\x013ipa %s:%d Poll channel err: %d\n\0".as_ptr()) as *const u8), ((b"ipa_poll_gsi_n_pkt\0".as_ptr()) as *const u8), (7212 as i32), ret) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Poll channel err: %d\n\0".as_ptr()) as *const u8), ((b"ipa_poll_gsi_n_pkt\0".as_ptr()) as *const u8), (7212 as i32), ret);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Poll channel err: %d\n\0".as_ptr()) as *const u8), ((b"ipa_poll_gsi_n_pkt\0".as_ptr()) as *const u8), (7212 as i32), ret);
                        }
                    }
                }
            }
            return ret;
        }
    }
    (*(actual_num)) = ((idx).wrapping_add(poll_num));
    return ret;
}

// source line 7229
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_lan_rx_poll(mut clnt_hdl: u32, mut weight: i32) -> i32 {
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut ret: i32 = 0 as i32;
    let mut cnt: i32 = 0 as i32;
    let mut num: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut remain_aggr_weight: i32 = 0 as i32;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                cnt = (0 as i32);
                num = (0 as i32);
                if core::hint::unlikely(((((clnt_hdl) >= ((*(ipa3_ctx)).ipa_num_pipes))) || (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))).valid) == ((0 as i32)))))) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d bad param 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_poll\0".as_ptr()) as *const u8), (7240 as i32), clnt_hdl) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad param 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_poll\0".as_ptr()) as *const u8), (7240 as i32), clnt_hdl);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad param 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_poll\0".as_ptr()) as *const u8), (7240 as i32), clnt_hdl);
                                }
                            }
                        }
                    }
                    return cnt;
                }
                remain_aggr_weight = { let __a: i32 = weight; let __b: i32 = (1 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
                if core::hint::unlikely(((remain_aggr_weight) > ((64 as i32)))) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d NAPI weight is higher than expected\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_poll\0".as_ptr()) as *const u8), (7245 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d NAPI weight is higher than expected\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_poll\0".as_ptr()) as *const u8), (7245 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d NAPI weight is higher than expected\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_poll\0".as_ptr()) as *const u8), (7245 as i32));
                                }
                            }
                        }
                    }
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d expected %d got %d\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_poll\0".as_ptr()) as *const u8), (7247 as i32), (64 as i32), remain_aggr_weight) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d expected %d got %d\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_poll\0".as_ptr()) as *const u8), (7247 as i32), (64 as i32), remain_aggr_weight);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d expected %d got %d\n\0".as_ptr()) as *const u8), ((b"ipa3_lan_rx_poll\0".as_ptr()) as *const u8), (7247 as i32), (64 as i32), remain_aggr_weight);
                                }
                            }
                        }
                    }
                    return cnt;
                }
                ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))) as *mut ipa3_ep_context);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: start_poll
            1 => {
                ipa_pm_activate((*((*(ep)).sys)).pm_hdl);
                '__kf_loop_1: while ((((remain_aggr_weight) > ((0 as i32)))) && ((atomic_read((((((&raw mut (*((*(ep)).sys)).curr_polling_state)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
                    atomic_set((((&raw mut ((*(ipa3_ctx)).transport_pm).eot_activity)) as *mut atomic_t), (1 as i32));
                    ret = ipa_poll_gsi_n_pkt((*(ep)).sys, (((&raw mut (g_lan_rx_notify))) as *mut gsi_chan_xfer_notify), remain_aggr_weight, (((&raw mut (num))) as *mut i32));
                    if (ret) != 0 {
                        break '__kf_loop_1;
                    }
                    {
                        i = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < (num))) { break '__kf_loop_2; }
                            if (((((*(ep)).client) == ((((45 as i32)) as u32)))) || ((((*(ep)).client) == ((((47 as i32)) as u32))))) {
                                ipa3_dma_memcpy_notify((*(ep)).sys);
                            } else {
                                if (((((((((((*(ep)).client) == ((((11 as i32)) as u32)))) || ((((*(ep)).client) == ((((13 as i32)) as u32)))))) || ((((*(ep)).client) == ((((15 as i32)) as u32)))))) || ((((*(ep)).client) == ((((119 as i32)) as u32)))))) || ((((*(ep)).client) == ((((17 as i32)) as u32))))) {
                                    ipa3_wlan_wq_rx_common((*(ep)).sys, ((((&raw mut (g_lan_rx_notify))) as *mut gsi_chan_xfer_notify)).wrapping_offset((i) as isize));
                                } else {
                                    ipa3_wq_rx_common((*(ep)).sys, ((((&raw mut (g_lan_rx_notify))) as *mut gsi_chan_xfer_notify)).wrapping_offset((i) as isize));
                                }
                            }
                        }
                    }
                    { let __old = remain_aggr_weight; let __nv = __old.wrapping_sub(num); remain_aggr_weight = __nv; __nv };
                    if (((*((*(ep)).sys)).len) == ((0 as u32))) {
                        if ((remain_aggr_weight) == ((0 as i32))) {
                            { let __old = cnt; let __nv = (__old).wrapping_sub(1); cnt = __nv; __old };
                        }
                        break '__kf_loop_1;
                    }
                }
                { let __old = cnt; let __nv = __old.wrapping_add(((weight).wrapping_sub(remain_aggr_weight))); cnt = __nv; __nv };
                if ((cnt) < (weight)) {
                    napi_complete((*((*(ep)).sys)).napi_obj);
                    ret = ipa3_rx_switch_to_intr_mode((*(ep)).sys);
                    if ((((ret) == (((13 as i32)).wrapping_neg()))) && ((((napi_schedule((*((*(ep)).sys)).napi_obj)) as i32)) != 0)) {
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                    {
                        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
                        (log_info).line = (7295 as i32);
                        (log_info).r#type = (0 as u32);
                        (log_info).id_string = (if (((((*(ep)).client) < ((0 as u32)))) || ((((*(ep)).client) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset(((*(ep)).client) as isize)) });
                        ipa3_dec_client_disable_clks_no_block((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                    }
                }
                return cnt;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 7310
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_rx_poll(mut clnt_hdl: u32, mut weight: i32) -> i32 {
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut wan_def_sys: *mut ipa3_sys_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_sys_context);
    let mut ret: i32 = 0 as i32;
    let mut cnt: i32 = 0 as i32;
    let mut num: i32 = 0 as i32;
    let mut remain_aggr_weight: i32 = 0 as i32;
    let mut ipa_ep_idx: i32 = 0 as i32;
    let mut log: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    static mut notify: [gsi_chan_xfer_notify; 64] = [unsafe { core::mem::zeroed() }; 64];
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                cnt = (0 as i32);
                num = (0 as i32);
                (log).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
                (log).line = (7322 as i32);
                (log).r#type = (((3 as i32)) as u32);
                (log).id_string = ((b"NAPI\0".as_ptr()) as *const u8);
                if ((((clnt_hdl) >= ((*(ipa3_ctx)).ipa_num_pipes))) || (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))).valid) == ((0 as i32))))) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d bad parm 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_rx_poll\0".as_ptr()) as *const u8), (7326 as i32), clnt_hdl) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_rx_poll\0".as_ptr()) as *const u8), (7326 as i32), clnt_hdl);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_rx_poll\0".as_ptr()) as *const u8), (7326 as i32), clnt_hdl);
                                }
                            }
                        }
                    }
                    return cnt;
                }
                ipa_ep_idx = ipa_get_ep_mapping((((35 as i32)) as u32));
                if ((ipa_ep_idx) == (((1 as i32)).wrapping_neg())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa3_rx_poll\0".as_ptr()) as *const u8), (7334 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa3_rx_poll\0".as_ptr()) as *const u8), (7334 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa3_rx_poll\0".as_ptr()) as *const u8), (7334 as i32));
                                }
                            }
                        }
                    }
                    return cnt;
                }
                ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))) as *mut ipa3_ep_context);
                trace_ipa3_napi_poll_entry((((*(ep)).client) as u64));
                wan_def_sys = ((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))).sys;
                remain_aggr_weight = (({ let __a: u32 = ((weight) as u32); let __b: u32 = (*(ipa3_ctx)).ipa_wan_aggr_pkt_cnt; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
                if ((remain_aggr_weight) > ((64 as i32))) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d NAPI weight is higher than expected\n\0".as_ptr()) as *const u8), ((b"ipa3_rx_poll\0".as_ptr()) as *const u8), (7344 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d NAPI weight is higher than expected\n\0".as_ptr()) as *const u8), ((b"ipa3_rx_poll\0".as_ptr()) as *const u8), (7344 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d NAPI weight is higher than expected\n\0".as_ptr()) as *const u8), ((b"ipa3_rx_poll\0".as_ptr()) as *const u8), (7344 as i32));
                                }
                            }
                        }
                    }
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d expected %d got %d\n\0".as_ptr()) as *const u8), ((b"ipa3_rx_poll\0".as_ptr()) as *const u8), (7346 as i32), (64 as i32), remain_aggr_weight) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d expected %d got %d\n\0".as_ptr()) as *const u8), ((b"ipa3_rx_poll\0".as_ptr()) as *const u8), (7346 as i32), (64 as i32), remain_aggr_weight);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d expected %d got %d\n\0".as_ptr()) as *const u8), ((b"ipa3_rx_poll\0".as_ptr()) as *const u8), (7346 as i32), (64 as i32), remain_aggr_weight);
                                }
                            }
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                { let __lp = ((&raw mut (*((*((*(ep)).sys)).common_sys)).napi_sort_page_thrshld_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: start_poll
            1 => {
                ipa_pm_activate((*((*(ep)).sys)).pm_hdl);
                '__kf_loop_1: while ((((remain_aggr_weight) > ((0 as i32)))) && ((atomic_read((((((&raw mut (*((*(ep)).sys)).curr_polling_state)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
                    atomic_set((((&raw mut ((*(ipa3_ctx)).transport_pm).eot_activity)) as *mut atomic_t), (1 as i32));
                    if ((*(ipa3_ctx)).enable_napi_chain) != 0 {
                        ret = ipa_poll_gsi_n_pkt((*(ep)).sys, (((&raw mut (notify))) as *mut gsi_chan_xfer_notify), remain_aggr_weight, (((&raw mut (num))) as *mut i32));
                    } else {
                        ret = ipa_poll_gsi_n_pkt((*(ep)).sys, (((&raw mut (notify))) as *mut gsi_chan_xfer_notify), (1 as i32), (((&raw mut (num))) as *mut i32));
                    }
                    if (ret) != 0 {
                        break '__kf_loop_1;
                    }
                    trace_ipa3_napi_rx_poll_num((((*(ep)).client) as u64), num);
                    ipa3_rx_napi_chain((*(ep)).sys, (((&raw mut (notify))) as *mut gsi_chan_xfer_notify), ((num) as u32));
                    { let __old = remain_aggr_weight; let __nv = __old.wrapping_sub(num); remain_aggr_weight = __nv; __nv };
                    trace_ipa3_napi_rx_poll_cnt((((*(ep)).client) as u64), (((*((*(ep)).sys)).len) as i32));
                    if (((*((*(ep)).sys)).len) == ((0 as u32))) {
                        if ((remain_aggr_weight) == ((0 as i32))) {
                            { let __old = cnt; let __nv = (__old).wrapping_sub(1); cnt = __nv; __old };
                        }
                        break '__kf_loop_1;
                    }
                }
                { let __old = cnt; let __nv = __old.wrapping_add(((((((weight) as u32)).wrapping_sub(((((remain_aggr_weight) as u32)).wrapping_mul((*(ipa3_ctx)).ipa_wan_aggr_pkt_cnt))))) as i32)); cnt = __nv; __nv };
                (((*((*(ep)).sys)).repl_hdlr).unwrap_unchecked())((*(ep)).sys);
                (((*(wan_def_sys)).repl_hdlr).unwrap_unchecked())(wan_def_sys);
                queue_delayed_work((*(ipa3_ctx)).collect_recycle_stats_wq, (((&raw mut (ipa3_collect_default_coal_recycle_stats_wq_work))) as *mut delayed_work), msecs_to_jiffies((((10 as i32)) as u32)));
                if ((((((cnt) < (weight))) && ((((*((*(ep)).sys)).len) > ((((32 as i32)) as u32)))))) && ((((*(wan_def_sys)).len) > ((((32 as i32)) as u32))))) {
                    napi_complete((*((*(ep)).sys)).napi_obj);
                    ret = ipa3_rx_switch_to_intr_mode((*(ep)).sys);
                    if ((((ret) == (((13 as i32)).wrapping_neg()))) && ((((napi_schedule((*((*(ep)).sys)).napi_obj)) as i32)) != 0)) {
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                    {
                        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
                        (log_info).line = (7404 as i32);
                        (log_info).r#type = (0 as u32);
                        (log_info).id_string = (if (((((*(ep)).client) < ((0 as u32)))) || ((((*(ep)).client) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset(((*(ep)).client) as isize)) });
                        ipa3_dec_client_disable_clks_no_block((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                    }
                } else {
                    cnt = weight;
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Client = %d not replenished free descripotrs\n\0".as_ptr()) as *const u8), ((b"ipa3_rx_poll\0".as_ptr()) as *const u8), (7408 as i32), (*(ep)).client);
                            }
                        }
                    }
                }
                trace_ipa3_napi_poll_exit((((*(ep)).client) as u64));
                return cnt;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 7414
unsafe extern "C" fn tag_to_pointer_wa(mut tag: u64) -> u64 {
    return (((18446462598732840960 as u64)) | (tag));
}

// source line 7419
unsafe extern "C" fn pointer_to_tag_wa(mut tx_pkt: *mut ipa3_tx_pkt_wrapper) -> u64 {
    let mut temp: u16 = 0 as u16;
    {
        temp = (((((!(((((tx_pkt) as u64)) & ((18446462598732840960 as u64)))))) >> (((48 as i32)) as u32))) as u16);
        if (temp) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d The 16 prefix is not all 1s (%pK)\n\0".as_ptr()) as *const u8), ((b"pointer_to_tag_wa\0".as_ptr()) as *const u8), (7428 as i32), tx_pkt) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d The 16 prefix is not all 1s (%pK)\n\0".as_ptr()) as *const u8), ((b"pointer_to_tag_wa\0".as_ptr()) as *const u8), (7428 as i32), tx_pkt);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d The 16 prefix is not all 1s (%pK)\n\0".as_ptr()) as *const u8), ((b"pointer_to_tag_wa\0".as_ptr()) as *const u8), (7428 as i32), tx_pkt);
                        }
                    }
                }
            }
            ipa_assert();
        }
    }
    return ((((tx_pkt) as u64)) & ((((281474976710655 as i64)) as u64)));
}

// source line 7448
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_gsi_ch20_wa() -> i32 {
    let mut gsi_channel_props: gsi_chan_props = core::mem::zeroed::<gsi_chan_props>();
    let mut dma_addr: u64 = 0 as u64;
    let mut result: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut chan_hdl: [u64; 10] = core::mem::zeroed::<[u64; 10]>();
    let mut chan_hdl_to_keep: u64 = 0 as u64;
    memset((((((&raw mut (gsi_channel_props))) as *mut gsi_chan_props)) as *mut core::ffi::c_void), (0 as i32), (120u64));
    (gsi_channel_props).prot = (((2 as i32)) as u32);
    (gsi_channel_props).dir = (((1 as i32)) as u32);
    (gsi_channel_props).evt_ring_hdl = (((!((0 as i32)))) as u64);
    (gsi_channel_props).re_size = (((16 as i32)) as u32);
    (gsi_channel_props).ring_len = (((((4 as i32)) as u32)).wrapping_mul((gsi_channel_props).re_size));
    (gsi_channel_props).ring_base_vaddr = dma_alloc_coherent((*(ipa3_ctx)).pdev, (((gsi_channel_props).ring_len) as u64), (((&raw mut (dma_addr))) as *mut u64), (0 as u32));
    (gsi_channel_props).ring_base_addr = dma_addr;
    if (((*(ipa3_ctx)).ipa_hw_type) >= ((((14 as i32)) as u32))) {
        (gsi_channel_props).use_db_eng = (0 as u32);
    } else {
        (gsi_channel_props).use_db_eng = (((1 as i32)) as u32);
    }
    (gsi_channel_props).db_in_bytes = (((1 as i32)) as u8);
    (gsi_channel_props).max_prefetch = (0 as u32);
    (gsi_channel_props).low_weight = (((1 as i32)) as u8);
    (gsi_channel_props).err_cb = Some(ipa_gsi_chan_err_cb);
    (gsi_channel_props).xfer_cb = Some(ipa_gsi_irq_tx_notify_cb);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((10 as i32)))) { break '__kf_loop_1; }
            (gsi_channel_props).ch_id = ((i) as u8);
            result = gsi_alloc_channel((((&raw mut (gsi_channel_props))) as *mut gsi_chan_props), (*(ipa3_ctx)).gsi_dev_hdl, (((((((&raw mut (chan_hdl))) as *mut u64)).wrapping_offset((i) as isize))) as *mut u64));
            if ((result) != ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed to alloc channel %d err %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_ch20_wa\0".as_ptr()) as *const u8), (7488 as i32), i, result) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to alloc channel %d err %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_ch20_wa\0".as_ptr()) as *const u8), (7488 as i32), i, result);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to alloc channel %d err %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_ch20_wa\0".as_ptr()) as *const u8), (7488 as i32), i, result);
                            }
                        }
                    }
                }
                return result;
            }
        }
    }
    (gsi_channel_props).ch_id = (((29 as i32)) as u8);
    result = gsi_alloc_channel((((&raw mut (gsi_channel_props))) as *mut gsi_chan_props), (*(ipa3_ctx)).gsi_dev_hdl, (((&raw mut (chan_hdl_to_keep))) as *mut u64));
    if ((result) != ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d failed to alloc channel %d err %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_ch20_wa\0".as_ptr()) as *const u8), (7499 as i32), i, result) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to alloc channel %d err %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_ch20_wa\0".as_ptr()) as *const u8), (7499 as i32), i, result);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to alloc channel %d err %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_ch20_wa\0".as_ptr()) as *const u8), (7499 as i32), i, result);
                    }
                }
            }
        }
        return result;
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((10 as i32)))) { break '__kf_loop_2; }
            result = gsi_dealloc_channel((*((((&raw mut (chan_hdl))) as *mut u64)).wrapping_offset((i) as isize)));
            if ((result) != ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed to dealloc channel %d err %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_ch20_wa\0".as_ptr()) as *const u8), (7508 as i32), i, result) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to dealloc channel %d err %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_ch20_wa\0".as_ptr()) as *const u8), (7508 as i32), i, result);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to dealloc channel %d err %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_ch20_wa\0".as_ptr()) as *const u8), (7508 as i32), i, result);
                            }
                        }
                    }
                }
                return result;
            }
        }
    }
    return (0 as i32);
}

// source line 7523
unsafe extern "C" fn ipa_adjust_ra_buff_base_sz(mut aggr_byte_limit: u32) -> u32 {
    { let __old = aggr_byte_limit; let __nv = __old.wrapping_add((((1500 as i32)) as u32)); aggr_byte_limit = __nv; __nv };
    { let __old = aggr_byte_limit; let __nv = __old.wrapping_add((((((((((((((((8192 as i32)).wrapping_add({ let mut __UNIQUE_ID_x__1049: i32 = (32 as i32);
let mut __UNIQUE_ID_y__1050: i32 = (64 as i32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1049) > (__UNIQUE_ID_y__1050)) { __UNIQUE_ID_x__1049 } else { __UNIQUE_ID_y__1050 }) }))).wrapping_add((63 as i32)))) & ((!((63 as i32)))))) as u64)).wrapping_add((320 as u64)))).wrapping_sub((((8192 as i32)) as u64)))) as u32)); aggr_byte_limit = __nv; __nv };
    { let __old = aggr_byte_limit; let __nv = (__old).wrapping_sub(1); aggr_byte_limit = __nv; __old };
    { let __old = aggr_byte_limit; let __nv = (__old | (((aggr_byte_limit) >> (((1 as i32)) as u32)))); aggr_byte_limit = __nv; __nv };
    { let __old = aggr_byte_limit; let __nv = (__old | (((aggr_byte_limit) >> (((2 as i32)) as u32)))); aggr_byte_limit = __nv; __nv };
    { let __old = aggr_byte_limit; let __nv = (__old | (((aggr_byte_limit) >> (((4 as i32)) as u32)))); aggr_byte_limit = __nv; __nv };
    { let __old = aggr_byte_limit; let __nv = (__old | (((aggr_byte_limit) >> (((8 as i32)) as u32)))); aggr_byte_limit = __nv; __nv };
    { let __old = aggr_byte_limit; let __nv = (__old | (((aggr_byte_limit) >> (((16 as i32)) as u32)))); aggr_byte_limit = __nv; __nv };
    { let __old = aggr_byte_limit; let __nv = (__old).wrapping_add(1); aggr_byte_limit = __nv; __old };
    return ((aggr_byte_limit) >> (((1 as i32)) as u32));
}

// source line 7537
unsafe extern "C" fn ipa3_tasklet_rx_notify(mut data: u64) {
    let mut sys: *mut ipa3_sys_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_sys_context);
    let mut rx_skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut notify: gsi_chan_xfer_notify = core::mem::zeroed::<gsi_chan_xfer_notify>();
    let mut ret: i32 = 0 as i32;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                sys = ((data) as *mut ipa3_sys_context);
                atomic_set((((&raw mut ((*(ipa3_ctx)).transport_pm).eot_activity)) as *mut atomic_t), (1 as i32));
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: start_poll
            1 => {
                ipa_pm_activate((*(sys)).pm_hdl);
                '__kf_loop_1: while ((1 as i32)) != 0 {
                    ret = ipa_poll_gsi_pkt(sys, (((&raw mut (notify))) as *mut gsi_chan_xfer_notify));
                    if (ret) != 0 {
                        break '__kf_loop_1;
                    }
                    rx_skb = handle_skb_completion((((&raw mut (notify))) as *mut gsi_chan_xfer_notify), ((1 as i32)) != 0, (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut ipa3_rx_pkt_wrapper));
                    if !(rx_skb).is_null() {
                        (((*(sys)).pyld_hdlr).unwrap_unchecked())(rx_skb, sys);
                        (((*(sys)).repl_hdlr).unwrap_unchecked())(sys);
                    }
                }
                ret = ipa3_rx_switch_to_intr_mode(sys);
                if ((ret) == (((13 as i32)).wrapping_neg())) {
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                {
                    (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
                    (log_info).line = (7566 as i32);
                    (log_info).r#type = (0 as u32);
                    (log_info).id_string = (if (((((*((*(sys)).ep)).client) < ((0 as u32)))) || ((((*((*(sys)).ep)).client) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset(((*((*(sys)).ep)).client) as isize)) });
                    ipa3_dec_client_disable_clks_no_block((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                }
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 7569
unsafe extern "C" fn ipa3_rmnet_ll_rx_poll(mut napi_rx: *mut napi_struct, mut budget: i32) -> i32 {
    let mut sys: *mut ipa3_sys_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_sys_context);
    let mut remain_aggr_weight: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut cnt: i32 = 0 as i32;
    let mut num: i32 = 0 as i32;
    let mut log: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    static mut notify: [gsi_chan_xfer_notify; 64] = [unsafe { core::mem::zeroed() }; 64];
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                sys = { {
}
(((((((napi_rx) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1200 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_sys_context) };
                cnt = (0 as i32);
                num = (0 as i32);
                (log).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
                (log).line = (7580 as i32);
                (log).r#type = (((3 as i32)) as u32);
                (log).id_string = ((b"NAPI_LL\0".as_ptr()) as *const u8);
                remain_aggr_weight = (({ let __a: u32 = ((budget) as u32); let __b: u32 = (*(ipa3_ctx)).ipa_wan_aggr_pkt_cnt; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
                if ((remain_aggr_weight) > ((64 as i32))) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d NAPI weight is higher than expected\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_ll_rx_poll\0".as_ptr()) as *const u8), (7584 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d NAPI weight is higher than expected\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_ll_rx_poll\0".as_ptr()) as *const u8), (7584 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d NAPI weight is higher than expected\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_ll_rx_poll\0".as_ptr()) as *const u8), (7584 as i32));
                                }
                            }
                        }
                    }
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d expected %d got %d\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_ll_rx_poll\0".as_ptr()) as *const u8), (7586 as i32), (64 as i32), remain_aggr_weight) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d expected %d got %d\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_ll_rx_poll\0".as_ptr()) as *const u8), (7586 as i32), (64 as i32), remain_aggr_weight);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d expected %d got %d\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_ll_rx_poll\0".as_ptr()) as *const u8), (7586 as i32), (64 as i32), remain_aggr_weight);
                                }
                            }
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                { let __lp = ((&raw mut (*(sys)).napi_sort_page_thrshld_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                trace_ipa3_napi_poll_entry((((*((*(sys)).ep)).client) as u64));
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: start_poll
            1 => {
                ipa_pm_activate((*(sys)).pm_hdl);
                '__kf_loop_1: while ((((remain_aggr_weight) > ((0 as i32)))) && ((atomic_read((((((&raw mut (*(sys)).curr_polling_state)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
                    atomic_set((((&raw mut ((*(ipa3_ctx)).transport_pm).eot_activity)) as *mut atomic_t), (1 as i32));
                    ret = ipa_poll_gsi_n_pkt(sys, (((&raw mut (notify))) as *mut gsi_chan_xfer_notify), remain_aggr_weight, (((&raw mut (num))) as *mut i32));
                    if (ret) != 0 {
                        break '__kf_loop_1;
                    }
                    trace_ipa3_napi_rx_poll_num((((*((*(sys)).ep)).client) as u64), num);
                    ipa3_rx_napi_chain(sys, (((&raw mut (notify))) as *mut gsi_chan_xfer_notify), ((num) as u32));
                    { let __old = remain_aggr_weight; let __nv = __old.wrapping_sub(num); remain_aggr_weight = __nv; __nv };
                    trace_ipa3_napi_rx_poll_cnt((((*((*(sys)).ep)).client) as u64), (((*(sys)).len) as i32));
                    if (((*(sys)).len) == ((0 as u32))) {
                        if ((remain_aggr_weight) == ((0 as i32))) {
                            { let __old = cnt; let __nv = (__old).wrapping_sub(1); cnt = __nv; __old };
                        }
                        break '__kf_loop_1;
                    }
                }
                { let __old = cnt; let __nv = __old.wrapping_add(((((((budget) as u32)).wrapping_sub(((((remain_aggr_weight) as u32)).wrapping_mul((*(ipa3_ctx)).ipa_wan_aggr_pkt_cnt))))) as i32)); cnt = __nv; __nv };
                (((*(sys)).repl_hdlr).unwrap_unchecked())(sys);
                queue_delayed_work((*(ipa3_ctx)).collect_recycle_stats_wq, (((&raw mut (ipa3_collect_low_lat_data_recycle_stats_wq_work))) as *mut delayed_work), msecs_to_jiffies((((10 as i32)) as u32)));
                if ((((cnt) < (budget))) && ((((*(sys)).len) > ((((32 as i32)) as u32))))) {
                    napi_complete(napi_rx);
                    ret = ipa3_rx_switch_to_intr_mode(sys);
                    if ((((ret) == (((13 as i32)).wrapping_neg()))) && ((((napi_schedule(napi_rx)) as i32)) != 0)) {
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                    {
                        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dp.c\0".as_ptr()) as *mut u8) });
                        (log_info).line = (7639 as i32);
                        (log_info).r#type = (0 as u32);
                        (log_info).id_string = (if (((((*((*(sys)).ep)).client) < ((0 as u32)))) || ((((*((*(sys)).ep)).client) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset(((*((*(sys)).ep)).client) as isize)) });
                        ipa3_dec_client_disable_clks_no_block((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                    }
                } else {
                    cnt = budget;
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Client = %d not replenished free descripotrs\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_ll_rx_poll\0".as_ptr()) as *const u8), (7643 as i32), (*((*(sys)).ep)).client);
                            }
                        }
                    }
                }
                return cnt;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

