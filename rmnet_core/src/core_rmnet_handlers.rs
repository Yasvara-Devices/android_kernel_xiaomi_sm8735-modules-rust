// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_handlers
// Source: qcom/opensource/datarmnet/core/rmnet_handlers.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_rmnet_core_t1_trace_rmnet_low"]
    fn trace_rmnet_low(func: u8, evt: u8, uint1: u32, uint2: u32, ulong1: u64, ulong2: u64, ptr1: *mut core::ffi::c_void, ptr2: *mut core::ffi::c_void);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(link_section = "__tracepoint_check")]
    #[used(compiler)]
    pub static __trace_check_rmnet_shs_low: [u8; 14] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 115u8, 104u8, 115u8, 95u8, 108u8, 111u8, 119u8, 0u8];
    #[unsafe(link_section = "__tracepoint_check")]
    #[used(compiler)]
    pub static __trace_check_rmnet_shs_high: [u8; 15] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 115u8, 104u8, 115u8, 95u8, 104u8, 105u8, 103u8, 104u8, 0u8];
    #[unsafe(link_section = "__tracepoint_check")]
    #[used(compiler)]
    pub static __trace_check_rmnet_shs_err: [u8; 14] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 115u8, 104u8, 115u8, 95u8, 101u8, 114u8, 114u8, 0u8];
    #[unsafe(link_section = "__tracepoint_check")]
    #[used(compiler)]
    pub static __trace_check_rmnet_shs_wq_low: [u8; 17] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 115u8, 104u8, 115u8, 95u8, 119u8, 113u8, 95u8, 108u8, 111u8, 119u8, 0u8];
    #[unsafe(link_section = "__tracepoint_check")]
    #[used(compiler)]
    pub static __trace_check_rmnet_shs_wq_high: [u8; 18] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 115u8, 104u8, 115u8, 95u8, 119u8, 113u8, 95u8, 104u8, 105u8, 103u8, 104u8, 0u8];
    #[unsafe(link_section = "__tracepoint_check")]
    #[used(compiler)]
    pub static __trace_check_rmnet_shs_wq_err: [u8; 17] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 115u8, 104u8, 115u8, 95u8, 119u8, 113u8, 95u8, 101u8, 114u8, 114u8, 0u8];
    #[unsafe(link_section = "__tracepoint_check")]
    #[used(compiler)]
    pub static __trace_check_rmnet_perf_low: [u8; 15] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 112u8, 101u8, 114u8, 102u8, 95u8, 108u8, 111u8, 119u8, 0u8];
    #[unsafe(link_section = "__tracepoint_check")]
    #[used(compiler)]
    pub static __trace_check_rmnet_perf_high: [u8; 16] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 112u8, 101u8, 114u8, 102u8, 95u8, 104u8, 105u8, 103u8, 104u8, 0u8];
    #[unsafe(link_section = "__tracepoint_check")]
    #[used(compiler)]
    pub static __trace_check_rmnet_perf_err: [u8; 15] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 112u8, 101u8, 114u8, 102u8, 95u8, 101u8, 114u8, 114u8, 0u8];
    #[unsafe(link_section = "__tracepoint_check")]
    #[used(compiler)]
    pub static __trace_check_rmnet_low: [u8; 10] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 108u8, 111u8, 119u8, 0u8];
    #[unsafe(link_section = "__tracepoint_check")]
    #[used(compiler)]
    pub static __trace_check_rmnet_high: [u8; 11] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 104u8, 105u8, 103u8, 104u8, 0u8];
    #[unsafe(link_section = "__tracepoint_check")]
    #[used(compiler)]
    pub static __trace_check_rmnet_err: [u8; 10] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 101u8, 114u8, 114u8, 0u8];
    #[unsafe(link_section = "__tracepoint_check")]
    #[used(compiler)]
    pub static __trace_check_rmnet_freq_update: [u8; 18] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 102u8, 114u8, 101u8, 113u8, 95u8, 117u8, 112u8, 100u8, 97u8, 116u8, 101u8, 0u8];
    #[unsafe(link_section = "__tracepoint_check")]
    #[used(compiler)]
    pub static __trace_check_rmnet_freq_reset: [u8; 17] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 102u8, 114u8, 101u8, 113u8, 95u8, 114u8, 101u8, 115u8, 101u8, 116u8, 0u8];
    #[unsafe(link_section = "__tracepoint_check")]
    #[used(compiler)]
    pub static __trace_check_rmnet_freq_boost: [u8; 17] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 102u8, 114u8, 101u8, 113u8, 95u8, 98u8, 111u8, 111u8, 115u8, 116u8, 0u8];
    #[unsafe(link_section = "__tracepoint_check")]
    #[used(compiler)]
    pub static __trace_check_print_icmp_rx: [u8; 14] = [112u8, 114u8, 105u8, 110u8, 116u8, 95u8, 105u8, 99u8, 109u8, 112u8, 95u8, 114u8, 120u8, 0u8];
}
use __globals::__trace_check_rmnet_shs_low;
use __globals::__trace_check_rmnet_shs_high;
use __globals::__trace_check_rmnet_shs_err;
use __globals::__trace_check_rmnet_shs_wq_low;
use __globals::__trace_check_rmnet_shs_wq_high;
use __globals::__trace_check_rmnet_shs_wq_err;
use __globals::__trace_check_rmnet_perf_low;
use __globals::__trace_check_rmnet_perf_high;
use __globals::__trace_check_rmnet_perf_err;
use __globals::__trace_check_rmnet_low;
use __globals::__trace_check_rmnet_high;
use __globals::__trace_check_rmnet_err;
use __globals::__trace_check_rmnet_freq_update;
use __globals::__trace_check_rmnet_freq_reset;
use __globals::__trace_check_rmnet_freq_boost;
use __globals::__trace_check_print_icmp_rx;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___tracepoint_rmnet_shs_low: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __tracepoint_rmnet_shs_low ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___traceiter_rmnet_shs_low: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __traceiter_rmnet_shs_low ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___SCK__tp_func_rmnet_shs_low: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __SCK__tp_func_rmnet_shs_low ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___tracepoint_rmnet_shs_high: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __tracepoint_rmnet_shs_high ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___traceiter_rmnet_shs_high: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __traceiter_rmnet_shs_high ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___SCK__tp_func_rmnet_shs_high: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __SCK__tp_func_rmnet_shs_high ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___tracepoint_rmnet_shs_err: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __tracepoint_rmnet_shs_err ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___traceiter_rmnet_shs_err: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __traceiter_rmnet_shs_err ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___SCK__tp_func_rmnet_shs_err: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __SCK__tp_func_rmnet_shs_err ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___tracepoint_rmnet_shs_wq_low: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __tracepoint_rmnet_shs_wq_low ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___traceiter_rmnet_shs_wq_low: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __traceiter_rmnet_shs_wq_low ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___SCK__tp_func_rmnet_shs_wq_low: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __SCK__tp_func_rmnet_shs_wq_low ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___tracepoint_rmnet_shs_wq_high: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __tracepoint_rmnet_shs_wq_high ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___traceiter_rmnet_shs_wq_high: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __traceiter_rmnet_shs_wq_high ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___SCK__tp_func_rmnet_shs_wq_high: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __SCK__tp_func_rmnet_shs_wq_high ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___tracepoint_rmnet_shs_wq_err: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __tracepoint_rmnet_shs_wq_err ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___traceiter_rmnet_shs_wq_err: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __traceiter_rmnet_shs_wq_err ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___SCK__tp_func_rmnet_shs_wq_err: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __SCK__tp_func_rmnet_shs_wq_err ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___tracepoint_rmnet_perf_low: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __tracepoint_rmnet_perf_low ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___traceiter_rmnet_perf_low: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __traceiter_rmnet_perf_low ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___SCK__tp_func_rmnet_perf_low: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __SCK__tp_func_rmnet_perf_low ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___tracepoint_rmnet_perf_high: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __tracepoint_rmnet_perf_high ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___traceiter_rmnet_perf_high: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __traceiter_rmnet_perf_high ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___SCK__tp_func_rmnet_perf_high: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __SCK__tp_func_rmnet_perf_high ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___tracepoint_rmnet_perf_err: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __tracepoint_rmnet_perf_err ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___traceiter_rmnet_perf_err: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __traceiter_rmnet_perf_err ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___SCK__tp_func_rmnet_perf_err: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __SCK__tp_func_rmnet_perf_err ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___tracepoint_rmnet_low: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __tracepoint_rmnet_low ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___traceiter_rmnet_low: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __traceiter_rmnet_low ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___SCK__tp_func_rmnet_low: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __SCK__tp_func_rmnet_low ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___tracepoint_rmnet_high: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __tracepoint_rmnet_high ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___traceiter_rmnet_high: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __traceiter_rmnet_high ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___SCK__tp_func_rmnet_high: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __SCK__tp_func_rmnet_high ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___tracepoint_rmnet_err: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __tracepoint_rmnet_err ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___traceiter_rmnet_err: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __traceiter_rmnet_err ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___SCK__tp_func_rmnet_err: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __SCK__tp_func_rmnet_err ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___tracepoint_rmnet_freq_update: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __tracepoint_rmnet_freq_update ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___traceiter_rmnet_freq_update: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __traceiter_rmnet_freq_update ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___SCK__tp_func_rmnet_freq_update: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __SCK__tp_func_rmnet_freq_update ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___tracepoint_rmnet_freq_reset: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __tracepoint_rmnet_freq_reset ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___traceiter_rmnet_freq_reset: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __traceiter_rmnet_freq_reset ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___SCK__tp_func_rmnet_freq_reset: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __SCK__tp_func_rmnet_freq_reset ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___tracepoint_rmnet_freq_boost: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __tracepoint_rmnet_freq_boost ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___traceiter_rmnet_freq_boost: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __traceiter_rmnet_freq_boost ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___SCK__tp_func_rmnet_freq_boost: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __SCK__tp_func_rmnet_freq_boost ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___tracepoint_print_icmp_rx: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __tracepoint_print_icmp_rx ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___traceiter_print_icmp_rx: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __traceiter_print_icmp_rx ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___SCK__tp_func_print_icmp_rx: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __SCK__tp_func_print_icmp_rx ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_set_skb_proto: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_set_skb_proto ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_deliver_skb: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_deliver_skb ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_deliver_skb_wq: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_deliver_skb_wq ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_rx_handler: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_rx_handler ; .previous");

// source line 64
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_set_skb_proto(mut skb: *mut sk_buff) {
    match (((((((*(rmnet_map_data_ptr(skb)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((240 as i32)))) as i128) {
        64 => '__kf_sw_1: {
            (*(skb)).protocol = (((((((8 as i32)) as u16)) as i32)) as u16);
            break '__kf_sw_1;
        },
        96 => '__kf_sw_1: {
            (*(skb)).protocol = (((((((56710 as i32)) as u16)) as i32)) as u16);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            (*(skb)).protocol = (((((((63744 as i32)) as u16)) as i32)) as u16);
            break '__kf_sw_1;
        },
    }
}

// source line 83
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_deliver_skb(mut skb: *mut sk_buff, mut port: *mut rmnet_port) {
    '__lbl_skip_shs: {
        trace_rmnet_low((0 as u8), (0 as u8), (((3567 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), ((skb) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        skb_reset_network_header(skb);
        rmnet_vnd_rx_fixup((*(skb)).dev, (*(skb)).len);
        sk_buff::__bf_set_pkt_type(((skb) as *mut sk_buff), (0 as u8));
        skb_set_mac_header(skb, (0 as i32));
        if (((*(skb)).priority) == ((((55834 as i32)) as u32))) {
            break '__lbl_skip_shs;
        }
        if (rmnet_module_hook_shs_skb_entry((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32), skb, (((&raw mut (*(port)).shs_cfg)) as *mut rmnet_shs_clnt_s))) != 0 {
            return;
        }
    } // label: skip_shs
    if (rmnet_module_hook_shs_skb_ll_entry((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32), skb, (((&raw mut (*(port)).shs_cfg)) as *mut rmnet_shs_clnt_s))) != 0 {
        return;
    }
    netif_receive_skb(skb);
}

// source line 110
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_deliver_skb_wq(mut skb: *mut sk_buff, mut port: *mut rmnet_port, mut ctx: u32) {
    let mut r#priv: *mut rmnet_priv = ((netdev_priv((((*(skb)).dev) as *const net_device))) as *mut rmnet_priv);
    trace_rmnet_low((0 as u8), (0 as u8), (((3567 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), ((skb) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    skb_reset_transport_header(skb);
    skb_reset_network_header(skb);
    rmnet_vnd_rx_fixup((*(skb)).dev, (*(skb)).len);
    sk_buff::__bf_set_pkt_type(((skb) as *mut sk_buff), (0 as u8));
    skb_set_mac_header(skb, (0 as i32));
    if (!((ctx) != 0)) {
        if (rmnet_module_hook_shs_skb_entry((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32), skb, (((&raw mut (*(port)).shs_cfg)) as *mut rmnet_shs_clnt_s))) != 0 {
            return;
        }
    }
    if ((ctx) == ((0 as u32))) {
        netif_receive_skb(skb);
    } else {
        gro_cells_receive((((&raw mut (*(r#priv)).gro_cells)) as *mut gro_cells), skb);
    }
}

// source line 140
unsafe extern "C" fn rmnet_deliver_skb_list(mut head: *mut sk_buff_head, mut port: *mut rmnet_port) {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    '__kf_loop_1: while !({ let __v: *mut sk_buff = __skb_dequeue(head); skb = __v; __v }).is_null() {
        rmnet_set_skb_proto(skb);
        rmnet_deliver_skb(skb, port);
    }
}

// source line 154
unsafe extern "C" fn __rmnet_map_ingress_handler(mut skb: *mut sk_buff, mut port: *mut rmnet_port) {
    let mut qmap: *mut rmnet_map_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_header);
    let mut ep: *mut rmnet_endpoint = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint);
    let mut list: sk_buff_head = core::mem::zeroed::<sk_buff_head>();
    let mut len: u16 = 0 as u16;
    let mut pad: u16 = 0 as u16;
    let mut mux_id: u8 = 0 as u8;
    let mut needed: u32 = 0 as u32;
    '__lbl_free_skb: {
        __skb_queue_head_init((((&raw mut (list))) as *mut sk_buff_head));
        if (((((*(skb)).len) as u64)) < ((4u64))) {
            break '__lbl_free_skb;
        }
        qmap = ((rmnet_map_data_ptr(skb)) as *mut rmnet_map_header);
        if (rmnet_map_header::__bf_get_cd_bit(((qmap) as *const rmnet_map_header))) != 0 {
            qmi_rmnet_set_dl_msg_active(((port) as *mut core::ffi::c_void));
            if ((((((*(port)).data_format) as u64)) & ((1610612736 as u64)))) != 0 {
                if (!((rmnet_map_flow_command(skb, port, ((0 as i32)) != 0)) != 0)) {
                    return;
                }
            }
            if ((((*(port)).data_format) & ((2 as u32)))) != 0 {
                rmnet_map_command(skb, port);
                return;
            }
            break '__lbl_free_skb;
        }
        mux_id = (*(qmap)).mux_id;
        pad = ((rmnet_map_header::__bf_get_pad_len(((qmap) as *const rmnet_map_header))) as u16);
        if ((((pad) as i32)) > (((((((__fswab16((*(qmap)).pkt_len)) as i32)) as u16)) as i32))) {
            break '__lbl_free_skb;
        }
        len = ((((((((((__fswab16((*(qmap)).pkt_len)) as i32)) as u16)) as i32)).wrapping_sub(((pad) as i32)))) as u16);
        if ((((mux_id) as i32)) >= ((255 as i32))) {
            break '__lbl_free_skb;
        }
        ep = rmnet_get_endpoint(port, mux_id);
        if (!(!(ep).is_null())) {
            break '__lbl_free_skb;
        }
        (*(skb)).dev = (*(ep)).egress_dev;
        if (((((rmnet_map_header::__bf_get_next_hdr(((qmap) as *const rmnet_map_header))) as i32)) != 0) && (((((((*(port)).data_format) as u64)) & ((48 as u64)))) != 0)) {
            if (rmnet_map_process_next_hdr_packet(skb, (((&raw mut (list))) as *mut sk_buff_head), len)) != 0 {
                break '__lbl_free_skb;
            }
        } else {
            needed = ((((len) as u32)).wrapping_add(((pad) as u32)));
            if ((((*(port)).data_format) & ((4 as u32)))) != 0 {
                { let __old = needed; let __nv = __old.wrapping_add((((8u64)) as u32)); needed = __nv; __nv };
            }
            if (((((*(skb)).len) as u64)) < ((((4u64)).wrapping_add(((needed) as u64))))) {
                break '__lbl_free_skb;
            }
            pskb_pull(skb, (((4u64)) as u32));
            rmnet_set_skb_proto(skb);
            if ((((*(port)).data_format) & ((4 as u32)))) != 0 {
                if (!((rmnet_map_checksum_downlink_packet(skb, ((((((len) as i32)).wrapping_add(((pad) as i32)))) as u16))) != 0)) {
                    sk_buff::__bf_set_ip_summed(((skb) as *mut sk_buff), (((1 as i32)) as u8));
                }
            }
            pskb_trim(skb, ((len) as u32));
            __skb_queue_tail((((&raw mut (list))) as *mut sk_buff_head), skb);
        }
        if ((((((*(port)).data_format) as u64)) & ((134217728 as u64)))) != 0 {
            qmi_rmnet_work_maybe_restart(((port) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), skb_peek((((((&raw mut (list))) as *mut sk_buff_head)) as *const sk_buff_head)));
        }
        rmnet_deliver_skb_list((((&raw mut (list))) as *mut sk_buff_head), port);
        return;
    } // label: free_skb
    kfree_skb(skb);
}

// source line 242
unsafe extern "C" fn rmnet_map_ingress_handler(mut skb: *mut sk_buff, mut port: *mut rmnet_port) {
    let mut is_chained_skb: i32 = 0 as i32;
    let mut skbn: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut head_skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut skb_frag: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut skb_next: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                is_chained_skb = (0 as i32);
                if (((((*((*(skb)).dev)).r#type) as i32)) == ((1 as i32))) {
                    if (pskb_expand_head(skb, (14 as i32), (0 as i32), (2080 as u32))) != 0 {
                        kfree_skb(skb);
                        return;
                    }
                    skb_push(skb, (((14 as i32)) as u32));
                }
                if ((((((*(port)).data_format) as u64)) & ((48 as u64)))) != 0 {
                    if skb_is_nonlinear(((skb) as *const sk_buff)) {
                        rmnet_frag_ingress_handler(skb, port);
                        return;
                    }
                }
                if (!(((((*(port)).data_format) & ((1 as u32)))) != 0)) {
                    __rmnet_map_ingress_handler(skb, port);
                    return;
                }
                head_skb = skb;
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            1 => {
                if (!(!(skb).is_null())) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                skb_frag = (*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).frag_list;
                skb_next = (*(skb)).next;
                (*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).frag_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                (*(skb)).next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                '__kf_loop_1: while (({ let __v: *mut sk_buff = rmnet_map_deaggregate(skb, port); skbn = __v; __v }) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff))) {
                    __rmnet_map_ingress_handler(skbn, port);
                    if ((skbn) == (skb)) {
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                }
                consume_skb(skb);
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: next_skb
            2 => {
                if ((head_skb) == (skb)) {
                    skb = skb_frag;
                    if !(skb_frag).is_null() {
                        is_chained_skb = (1 as i32);
                        { let __lp = ((&raw mut ((*(port)).stats).chained_packets_recvd)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    }
                } else {
                    skb = skb_next;
                    { let mut __ret_warn_on: i32 = (((!((!(((skb_frag) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_rmnet_core_rmnet_handlers_3();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                }
                if (is_chained_skb) != 0 {
                    { let __lp = ((&raw mut ((*(port)).stats).packets_chained)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            3 => {
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 307
unsafe extern "C" fn rmnet_map_egress_handler(mut skb: *mut sk_buff, mut port: *mut rmnet_port, mut mux_id: u8, mut orig_dev: *mut net_device, mut low_latency: bool) -> i32 {
    let mut required_headroom: i32 = 0 as i32;
    let mut additional_header_len: i32 = 0 as i32;
    let mut csum_type: i32 = 0 as i32;
    let mut tso: i32 = 0 as i32;
    let mut map_header: *mut rmnet_map_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_header);
    let mut state: *mut rmnet_aggregation_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_aggregation_state);
    '__lbl_done: {
        tso = (0 as i32);
        additional_header_len = (0 as i32);
        required_headroom = (((4u64)) as i32);
        csum_type = (0 as i32);
        if ((((*(port)).data_format) & ((8 as u32)))) != 0 {
            additional_header_len = (((4u64)) as i32);
            csum_type = (((8 as u32)) as i32);
        } else {
            if ((((((((*(port)).data_format) as u64)) & ((64 as u64)))) != 0) || (((((((*(port)).data_format) as u64)) & ((268435456 as u64)))) != 0)) {
                additional_header_len = (((4u64)) as i32);
                csum_type = (((64 as u64)) as i32);
            }
        }
        { let __old = required_headroom; let __nv = __old.wrapping_add(additional_header_len); required_headroom = __nv; __nv };
        if ((skb_headroom(((skb) as *const sk_buff))) < (((required_headroom) as u32))) {
            if (pskb_expand_head(skb, required_headroom, (0 as i32), (2080 as u32))) != 0 {
                return ((12 as i32)).wrapping_neg();
            }
        }
        if ((((((*(port)).data_format) as u64)) & ((134217728 as u64)))) != 0 {
            qmi_rmnet_work_maybe_restart(((port) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
        }
        state = (((((((&raw mut (*(port)).agg_state)) as *mut rmnet_aggregation_state)).wrapping_offset(((if (((low_latency) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as isize))) as *mut rmnet_aggregation_state);
        if (((((csum_type) != 0) && (((((*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).gso_type) & ((((131089 as i32)) as u32)))) != 0))) && (((((*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).gso_size) as i32)) != 0)) {
            spin_lock_bh((((&raw mut (*(state)).agg_lock)) as *mut spinlock));
            rmnet_map_send_agg_skb(state);
            if (rmnet_map_add_tso_header(skb, port, orig_dev)) != 0 {
                return ((22 as i32)).wrapping_neg();
            }
            csum_type = (0 as i32);
            tso = (1 as i32);
        }
        if (csum_type) != 0 {
            rmnet_map_checksum_uplink_packet(skb, port, orig_dev, csum_type);
        }
        map_header = rmnet_map_add_map_header(skb, additional_header_len, (0 as i32), port);
        if (!(!(map_header).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(map_header)).mux_id = mux_id;
        if ((((((*(port)).data_format) as u64)) & ((2147483648 as u64)))) != 0 {
            if ((((((((((*(state)).params).agg_count) as i32)) < ((2 as i32)))) || ((rmnet_map_tx_agg_skip(skb, required_headroom)) != 0))) || ((tso) != 0)) {
                break '__lbl_done;
            }
            rmnet_map_tx_aggregate(skb, port, low_latency);
            return ((115 as i32)).wrapping_neg();
        }
    } // label: done
    (*(skb)).protocol = (((((((63744 as i32)) as u16)) as i32)) as u16);
    return (0 as i32);
    0 as i32
}

// source line 380
unsafe extern "C" fn rmnet_bridge_handler(mut skb: *mut sk_buff, mut bridge_dev: *mut net_device) {
    if !(bridge_dev).is_null() {
        (*(skb)).dev = bridge_dev;
        dev_queue_xmit(skb);
    }
}

// source line 394
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_rx_handler(mut pskb: *mut *mut sk_buff) -> u32 {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut port: *mut rmnet_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_port);
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut consumed: i32 = 0 as i32;
    '__lbl_done: {
        skb = (*(pskb));
        if (!(!(skb).is_null())) {
            break '__lbl_done;
        }
        if ((((sk_buff::__bf_get_pkt_type(((skb) as *const sk_buff))) as i32)) == ((5 as i32))) {
            return (((3 as i32)) as u32);
        }
        trace_rmnet_low((0 as u8), (((1 as i32)) as u8), (((3567 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        dev = (*(skb)).dev;
        port = rmnet_get_port(dev);
        if core::hint::unlikely((!(!(port).is_null()))) {
            dev_core_stats_rx_nohandler_inc((*(skb)).dev);
            kfree_skb(skb);
            break '__lbl_done;
        }
        match (((((*(port)).rmnet_mode) as i32)) as i128) {
            1 => '__kf_sw_1: {
                if (rmnet_module_hook_shs_switch((((&raw mut (consumed))) as *mut i32), skb, (((&raw mut (*(port)).phy_shs_cfg)) as *mut rmnet_shs_clnt_s))) != 0 {
                    if (consumed) != 0 {
                        return (0 as u32);
                    }
                }
                rmnet_map_ingress_handler(skb, port);
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                rmnet_bridge_handler(skb, (*(port)).bridge_ep);
                break '__kf_sw_1;
            },
            _ => {}
        }
    } // label: done
    return (0 as u32);
    0 as u32
}

// source line 437
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_rx_priv_handler(mut pskb: *mut *mut sk_buff) -> u32 {
    let mut skb: *mut sk_buff = (*(pskb));
    let mut rc: u32 = (((3 as i32)) as u32);
    rmnet_module_hook_wlan_ingress_rx_handler((((&raw mut (rc))) as *mut u32), pskb);
    if ((rc) != ((((3 as i32)) as u32))) {
        return rc;
    }
    rmnet_module_hook_perf_ingress_rx_handler(skb);
    return (((3 as i32)) as u32);
}

// source line 455
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_egress_handler(mut skb: *mut sk_buff, mut low_latency: bool) {
    let mut orig_dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut port: *mut rmnet_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_port);
    let mut r#priv: *mut rmnet_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_priv);
    let mut mux_id: u8 = 0 as u8;
    let mut err: i32 = 0 as i32;
    let mut skb_len: u32 = 0 as u32;
    let mut __vpp_verify: *const core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void);
    let mut __vpp_verify__1: *const core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void);
    '__lbl_drop: {
        trace_rmnet_low((0 as u8), (((2 as i32)) as u8), (((3567 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), ((skb) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        sk_pacing_shift_update((*(skb)).sk, (8 as i32));
        orig_dev = (*(skb)).dev;
        r#priv = ((netdev_priv(((orig_dev) as *const net_device))) as *mut rmnet_priv);
        (*(skb)).dev = (*(r#priv)).real_dev;
        mux_id = (*(r#priv)).mux_id;
        port = rmnet_get_port((*(skb)).dev);
        if (!(!(port).is_null())) {
            break '__lbl_drop;
        }
        skb_len = (*(skb)).len;
        err = rmnet_map_egress_handler(skb, port, mux_id, orig_dev, low_latency);
        if ((((err) == (((12 as i32)).wrapping_neg()))) || (((err) == (((22 as i32)).wrapping_neg())))) {
            break '__lbl_drop;
        } else {
            if ((err) == (((115 as i32)).wrapping_neg())) {
                rmnet_vnd_tx_fixup(orig_dev, skb_len);
                return;
            }
        }
        rmnet_vnd_tx_fixup(orig_dev, skb_len);
        if low_latency {
            if (rmnet_ll_send_skb(skb)) != 0 {
                {
                    {
                        __vpp_verify = (((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32)) as *const core::ffi::c_void);
                        __vpp_verify;
                    }
                    {
                        { __percpu_add_case_32((((((&raw mut ((*((*(r#priv)).pcpu_stats)).stats).tx_drops)) as *mut u32)) as *mut core::ffi::c_void), (((1 as i32)) as u64));
 };
                    }
                }
                return;
            }
        } else {
            dev_queue_xmit(skb);
        }
        return;
    } // label: drop
    {
        {
            __vpp_verify__1 = (((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32)) as *const core::ffi::c_void);
            __vpp_verify__1;
        }
        {
            { __percpu_add_case_32((((((&raw mut ((*((*(r#priv)).pcpu_stats)).stats).tx_drops)) as *mut u32)) as *mut core::ffi::c_void), (((1 as i32)) as u64));
 };
        }
    }
    kfree_skb(skb);
}

