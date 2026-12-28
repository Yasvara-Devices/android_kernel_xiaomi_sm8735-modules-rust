// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_map_command
// Source: qcom/opensource/datarmnet/core/rmnet_map_command.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_map_flow_command: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_map_flow_command ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_map_dl_ind_register: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_map_dl_ind_register ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_map_dl_ind_deregister: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_map_dl_ind_deregister ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_map_pb_ind_register: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_map_pb_ind_register ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_map_pb_ind_deregister: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_map_pb_ind_deregister ; .previous");

// source line 35
unsafe extern "C" fn rmnet_map_do_flow_control(mut skb: *mut sk_buff, mut port: *mut rmnet_port, mut enable: i32) -> u8 {
    let mut qmap: *mut rmnet_map_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_header);
    let mut cmd: *mut rmnet_map_control_command = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_control_command);
    let mut ep: *mut rmnet_endpoint = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint);
    let mut vnd: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut ip_family: u16 = 0 as u16;
    let mut fc_seq: u16 = 0 as u16;
    let mut qos_id: u32 = 0 as u32;
    let mut mux_id: u8 = 0 as u8;
    let mut r: i32 = 0 as i32;
    qmap = ((rmnet_map_data_ptr(skb)) as *mut rmnet_map_header);
    mux_id = (*(qmap)).mux_id;
    cmd = rmnet_map_get_cmd_start(skb);
    if ((((mux_id) as i32)) >= ((255 as i32))) {
        kfree_skb(skb);
        return (0 as u8);
    }
    ep = rmnet_get_endpoint(port, mux_id);
    if (!(!(ep).is_null())) {
        kfree_skb(skb);
        return (0 as u8);
    }
    vnd = (*(ep)).egress_dev;
    ip_family = __anon_rec_edcbbbfdc353::__bf_get_ip_family((((&raw mut (*(cmd)).flow_control)) as *const __anon_rec_edcbbbfdc353));
    fc_seq = ((((__fswab16(((*(cmd)).flow_control).flow_control_seq_num)) as i32)) as u16);
    qos_id = __fswab32(((*(cmd)).flow_control).qos_id);
    r = rmnet_vnd_do_flow_control(vnd, enable);
    if (r) != 0 {
        kfree_skb(skb);
        return (((2 as i32)) as u8);
    } else {
        return (((1 as i32)) as u8);
    }
    0 as u8
}

// source line 83
unsafe extern "C" fn rmnet_map_send_ack(mut skb: *mut sk_buff, mut r#type: u8, mut port: *mut rmnet_port) {
    let mut cmd: *mut rmnet_map_control_command = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_control_command);
    let mut dev: *mut net_device = (*(skb)).dev;
    if ((((*(port)).data_format) & ((4 as u32)))) != 0 {
        pskb_trim(skb, (((((((*(skb)).len) as u64)).wrapping_sub((8u64)))) as u32));
    }
    (*(skb)).protocol = (((((((63744 as i32)) as u16)) as i32)) as u16);
    cmd = rmnet_map_get_cmd_start(skb);
    rmnet_map_control_command::__bf_set_cmd_type(((cmd) as *mut rmnet_map_control_command), ((((((r#type) as i32)) & ((3 as i32)))) as u8));
    netif_tx_lock(dev);
    (((*((*(dev)).netdev_ops)).ndo_start_xmit).unwrap_unchecked())(skb, dev);
    netif_tx_unlock(dev);
}

// source line 105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_map_dl_hdr_notify_v2(mut port: *mut rmnet_port, mut dlhdr: *mut rmnet_map_dl_ind_hdr, mut qcmd: *mut rmnet_map_control_command_header) {
    let mut tmp: *mut rmnet_map_dl_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_dl_ind);
    {
        tmp = { {
}
((((((((*((((&raw mut (*(port)).dl_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_map_dl_ind) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut rmnet_map_dl_ind = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_map_dl_ind) }; tmp = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(tmp)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(port)).dl_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            (((*(tmp)).dl_hdr_handler_v2).unwrap_unchecked())(dlhdr, qcmd);
        }
    }
}

// source line 116
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_map_dl_trl_notify_v2(mut port: *mut rmnet_port, mut dltrl: *mut rmnet_map_dl_ind_trl, mut qcmd: *mut rmnet_map_control_command_header) {
    let mut tmp: *mut rmnet_map_dl_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_dl_ind);
    {
        tmp = { {
}
((((((((*((((&raw mut (*(port)).dl_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_map_dl_ind) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut rmnet_map_dl_ind = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_map_dl_ind) }; tmp = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(tmp)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(port)).dl_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            (((*(tmp)).dl_trl_handler_v2).unwrap_unchecked())(dltrl, qcmd);
        }
    }
}

// source line 126
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_map_pb_ind_notify(mut port: *mut rmnet_port, mut pbhdr: *mut rmnet_map_pb_ind_hdr) {
    let mut tmp: *mut rmnet_map_pb_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_pb_ind);
    {
        tmp = { {
}
((((((((*((((&raw mut (*(port)).pb_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_map_pb_ind) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut rmnet_map_pb_ind = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_map_pb_ind) }; tmp = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(tmp)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(port)).pb_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            ((*(port)).stats).pb_marker_seq = ((((*(pbhdr)).le).seq_num) as u64);
            (((*(tmp)).pb_ind_handler).unwrap_unchecked())(pbhdr);
        }
    }
}

// source line 137
unsafe extern "C" fn rmnet_map_process_pb_ind(mut skb: *mut sk_buff, mut port: *mut rmnet_port, mut rmnet_perf: bool) {
    let mut pbhdr: *mut rmnet_map_pb_ind_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_pb_ind_hdr);
    let mut data_format: u32 = 0 as u32;
    let mut is_dl_mark_v2: bool = false;
    if (((((*(skb)).len) as u64)) < ((28 as u64))) {
        return;
    }
    data_format = (*(port)).data_format;
    is_dl_mark_v2 = (((((data_format) as u64)) & ((536870912 as u64)))) != 0;
    if is_dl_mark_v2 {
        pskb_pull(skb, (((12 as u64)) as u32));
    }
    pbhdr = ((rmnet_map_data_ptr(skb)) as *mut rmnet_map_pb_ind_hdr);
    { let __lp = ((&raw mut ((*(port)).stats).pb_marker_count)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if is_dl_mark_v2 {
        rmnet_map_pb_ind_notify(port, pbhdr);
    }
    if rmnet_perf {
        let mut pull_size: u32 = (((16u64)) as u32);
        if (((data_format) & ((4 as u32)))) != 0 {
            { let __old = pull_size; let __nv = __old.wrapping_add((((8u64)) as u32)); pull_size = __nv; __nv };
        }
        pskb_pull(skb, pull_size);
    }
}

// source line 171
unsafe extern "C" fn rmnet_map_process_flow_start(mut skb: *mut sk_buff, mut port: *mut rmnet_port, mut rmnet_perf: bool) {
    let mut dlhdr: *mut rmnet_map_dl_ind_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_dl_ind_hdr);
    let mut qcmd: *mut rmnet_map_control_command_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_control_command_header);
    let mut data_format: u32 = 0 as u32;
    let mut is_dl_mark_v2: bool = false;
    if (((((*(skb)).len) as u64)) < ((28 as u64))) {
        return;
    }
    data_format = (*(port)).data_format;
    is_dl_mark_v2 = (((((data_format) as u64)) & ((536870912 as u64)))) != 0;
    if is_dl_mark_v2 {
        pskb_pull(skb, (((4u64)) as u32));
        qcmd = ((rmnet_map_data_ptr(skb)) as *mut rmnet_map_control_command_header);
        ((*(port)).stats).dl_hdr_last_ep_id = ((rmnet_map_control_command_header::__bf_get_source_id(((qcmd) as *const rmnet_map_control_command_header))) as u64);
        ((*(port)).stats).dl_hdr_last_qmap_vers = ((rmnet_map_control_command_header::__bf_get_reserved(((qcmd) as *const rmnet_map_control_command_header))) as u64);
        ((*(port)).stats).dl_hdr_last_trans_id = (((*(qcmd)).transaction_id) as u64);
        pskb_pull(skb, (((8u64)) as u32));
    }
    dlhdr = ((rmnet_map_data_ptr(skb)) as *mut rmnet_map_dl_ind_hdr);
    ((*(port)).stats).dl_hdr_last_seq = ((((*(dlhdr)).le).seq) as u64);
    ((*(port)).stats).dl_hdr_last_bytes = ((((*(dlhdr)).le).bytes) as u64);
    ((*(port)).stats).dl_hdr_last_pkts = ((((*(dlhdr)).le).pkts) as u64);
    ((*(port)).stats).dl_hdr_last_flows = ((((*(dlhdr)).le).flows) as u64);
    { let __lp = ((&raw mut ((*(port)).stats).dl_hdr_total_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*(port)).stats).dl_hdr_last_bytes); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((*(port)).stats).dl_hdr_total_pkts)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*(port)).stats).dl_hdr_last_pkts); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((*(port)).stats).dl_hdr_count)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if is_dl_mark_v2 {
        rmnet_map_dl_hdr_notify_v2(port, dlhdr, qcmd);
    }
    if rmnet_perf {
        let mut pull_size: u32 = (((16u64)) as u32);
        if (((data_format) & ((4 as u32)))) != 0 {
            { let __old = pull_size; let __nv = __old.wrapping_add((((8u64)) as u32)); pull_size = __nv; __nv };
        }
        pskb_pull(skb, pull_size);
    }
}

// source line 218
unsafe extern "C" fn rmnet_map_process_flow_end(mut skb: *mut sk_buff, mut port: *mut rmnet_port, mut rmnet_perf: bool) {
    let mut dltrl: *mut rmnet_map_dl_ind_trl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_dl_ind_trl);
    let mut qcmd: *mut rmnet_map_control_command_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_control_command_header);
    let mut data_format: u32 = 0 as u32;
    let mut is_dl_mark_v2: bool = false;
    if (((((*(skb)).len) as u64)) < ((16 as u64))) {
        return;
    }
    data_format = (*(port)).data_format;
    is_dl_mark_v2 = (((((data_format) as u64)) & ((536870912 as u64)))) != 0;
    if is_dl_mark_v2 {
        pskb_pull(skb, (((4u64)) as u32));
        qcmd = ((rmnet_map_data_ptr(skb)) as *mut rmnet_map_control_command_header);
        pskb_pull(skb, (((8u64)) as u32));
    }
    dltrl = ((rmnet_map_data_ptr(skb)) as *mut rmnet_map_dl_ind_trl);
    ((*(port)).stats).dl_trl_last_seq = (((*(dltrl)).seq_le) as u64);
    { let __lp = ((&raw mut ((*(port)).stats).dl_trl_count)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if is_dl_mark_v2 {
        rmnet_map_dl_trl_notify_v2(port, dltrl, qcmd);
    }
    if rmnet_perf {
        let mut pull_size: u32 = (((4u64)) as u32);
        if (((data_format) & ((4 as u32)))) != 0 {
            { let __old = pull_size; let __nv = __old.wrapping_add((((8u64)) as u32)); pull_size = __nv; __nv };
        }
        pskb_pull(skb, pull_size);
    }
}

// source line 260
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_map_command(mut skb: *mut sk_buff, mut port: *mut rmnet_port) {
    let mut cmd: *mut rmnet_map_control_command = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_control_command);
    let mut command_name: u8 = 0 as u8;
    let mut rc: u8 = (0 as u8);
    cmd = rmnet_map_get_cmd_start(skb);
    command_name = (*(cmd)).command_name;
    match ((((command_name) as i32)) as i128) {
        2 => '__kf_sw_1: {
            rc = rmnet_map_do_flow_control(skb, port, (1 as i32));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            rc = rmnet_map_do_flow_control(skb, port, (0 as i32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            rc = (((2 as i32)) as u8);
            kfree_skb(skb);
            break '__kf_sw_1;
        },
    }
    if ((((rc) as i32)) == ((1 as i32))) {
        rmnet_map_send_ack(skb, rc, port);
    }
}

// source line 287
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_map_flow_command(mut skb: *mut sk_buff, mut port: *mut rmnet_port, mut rmnet_perf: bool) -> i32 {
    let mut cmd: *mut rmnet_map_control_command = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_control_command);
    let mut command_name: u8 = 0 as u8;
    cmd = rmnet_map_get_cmd_start(skb);
    command_name = (*(cmd)).command_name;
    if (((((*(skb)).priority) == ((((55834 as i32)) as u32)))) && (((((((command_name) as i32)) == ((7 as i32)))) || (((((command_name) as i32)) == ((8 as i32))))))) {
        if (!(rmnet_perf)) {
            consume_skb(skb);
        }
        return (0 as i32);
    }
    match ((((command_name) as i32)) as i128) {
        7 => '__kf_sw_1: {
            rmnet_map_process_flow_start(skb, port, rmnet_perf);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            rmnet_map_process_flow_end(skb, port, rmnet_perf);
            break '__kf_sw_1;
        },
        35 => '__kf_sw_1: {
            rmnet_map_process_pb_ind(skb, port, rmnet_perf);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return (1 as i32);
        },
    }
    if (!(rmnet_perf)) {
        consume_skb(skb);
    }
    return (0 as i32);
}

// source line 331
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_map_cmd_exit(mut port: *mut rmnet_port) {
    let mut tmp: *mut rmnet_map_dl_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_dl_ind);
    let mut idx: *mut rmnet_map_dl_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_dl_ind);
    {
        { { let __v: *mut rmnet_map_dl_ind = { {
}
((((((((*((((&raw mut (*(port)).dl_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_map_dl_ind) }; tmp = __v; __v }; { let __v: *mut rmnet_map_dl_ind = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_map_dl_ind) }; idx = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut rmnet_map_dl_ind = idx; tmp = __v; __v }; { let __v: *mut rmnet_map_dl_ind = { {
}
(((((((((*(idx)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_map_dl_ind) }; idx = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(tmp)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(port)).dl_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del_rcu((((&raw mut (*(tmp)).list)) as *mut list_head));
        }
    }
    {
        { { let __v: *mut rmnet_map_dl_ind = { {
}
((((((((*((((&raw mut (*(port)).pb_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_map_dl_ind) }; tmp = __v; __v }; { let __v: *mut rmnet_map_dl_ind = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_map_dl_ind) }; idx = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut rmnet_map_dl_ind = idx; tmp = __v; __v }; { let __v: *mut rmnet_map_dl_ind = { {
}
(((((((((*(idx)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_map_dl_ind) }; idx = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(tmp)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(port)).pb_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            list_del_rcu((((&raw mut (*(tmp)).list)) as *mut list_head));
        }
    }
}

// source line 342
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_map_cmd_init(mut port: *mut rmnet_port) {
    INIT_LIST_HEAD((((&raw mut (*(port)).dl_list)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(port)).pb_list)) as *mut list_head));
}

// source line 349
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_map_dl_ind_register(mut port: *mut rmnet_port, mut new_node: *mut rmnet_map_dl_ind) -> i32 {
    let mut curr: *mut rmnet_map_dl_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_dl_ind);
    let mut inserted: bool = ((0 as i32)) != 0;
    if (((((((!(!(port).is_null()))) || ((!(!(new_node).is_null()))))) || ((!(((*(new_node)).dl_hdr_handler_v2).is_some()))))) || ((!(((*(new_node)).dl_trl_handler_v2).is_some())))) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        { {  }; { let __v: *mut rmnet_map_dl_ind = { {
}
((((((({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*((((&raw mut (*(port)).dl_list)) as *mut list_head))).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) }) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_map_dl_ind) }; curr = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut rmnet_map_dl_ind = { {
}
((((((({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut ((*(curr)).list).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) }) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_map_dl_ind) }; curr = __v; __v }; }
            if !((((((&raw mut (*(curr)).list)) as *mut list_head)) != ((((&raw mut (*(port)).dl_list)) as *mut list_head)))) { break '__kf_loop_1; }
            if (((((*(new_node)).priority) as i32)) <= ((((*(curr)).priority) as i32))) {
                list_add_tail_rcu((((&raw mut (*(new_node)).list)) as *mut list_head), (((&raw mut (*(curr)).list)) as *mut list_head));
                inserted = ((1 as i32)) != 0;
            }
        }
    }
    if (!(inserted)) {
        list_add_tail_rcu((((&raw mut (*(new_node)).list)) as *mut list_head), (((&raw mut (*(port)).dl_list)) as *mut list_head));
    }
    return (0 as i32);
}

// source line 377
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_map_dl_ind_deregister(mut port: *mut rmnet_port, mut dl_ind: *mut rmnet_map_dl_ind) -> i32 {
    let mut tmp: *mut rmnet_map_dl_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_dl_ind);
    '__lbl_done: {
        if (((((!(!(port).is_null()))) || ((!(!(dl_ind).is_null()))))) || ((!(!(((*(port)).dl_list).next).is_null())))) {
            return ((22 as i32)).wrapping_neg();
        }
        {
            tmp = { {
}
((((((((*((((&raw mut (*(port)).dl_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_map_dl_ind) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut rmnet_map_dl_ind = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_map_dl_ind) }; tmp = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(tmp)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(port)).dl_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if ((tmp) == (dl_ind)) {
                    list_del_rcu((((&raw mut (*(dl_ind)).list)) as *mut list_head));
                    break '__lbl_done;
                }
            }
        }
    } // label: done
    return (0 as i32);
    0 as i32
}

// source line 397
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_map_pb_ind_register(mut port: *mut rmnet_port, mut new_node: *mut rmnet_map_pb_ind) -> i32 {
    let mut curr: *mut rmnet_map_pb_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_pb_ind);
    let mut inserted: bool = ((0 as i32)) != 0;
    if (((((!(!(port).is_null()))) || ((!(!(new_node).is_null()))))) || ((!(((*(new_node)).pb_ind_handler).is_some())))) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        { {  }; { let __v: *mut rmnet_map_pb_ind = { {
}
((((((({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*((((&raw mut (*(port)).pb_list)) as *mut list_head))).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) }) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_map_pb_ind) }; curr = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut rmnet_map_pb_ind = { {
}
((((((({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut ((*(curr)).list).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) }) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_map_pb_ind) }; curr = __v; __v }; }
            if !((((((&raw mut (*(curr)).list)) as *mut list_head)) != ((((&raw mut (*(port)).pb_list)) as *mut list_head)))) { break '__kf_loop_1; }
            if (((((*(new_node)).priority) as i32)) <= ((((*(curr)).priority) as i32))) {
                list_add_tail_rcu((((&raw mut (*(new_node)).list)) as *mut list_head), (((&raw mut (*(curr)).list)) as *mut list_head));
                inserted = ((1 as i32)) != 0;
            }
        }
    }
    if (!(inserted)) {
        list_add_tail_rcu((((&raw mut (*(new_node)).list)) as *mut list_head), (((&raw mut (*(port)).pb_list)) as *mut list_head));
    }
    return (0 as i32);
}

// source line 424
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_map_pb_ind_deregister(mut port: *mut rmnet_port, mut pb_ind: *mut rmnet_map_pb_ind) -> i32 {
    let mut tmp: *mut rmnet_map_pb_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_pb_ind);
    '__lbl_done: {
        if (((((!(!(port).is_null()))) || ((!(!(pb_ind).is_null()))))) || ((!(!(((*(port)).pb_list).next).is_null())))) {
            return ((22 as i32)).wrapping_neg();
        }
        {
            tmp = { {
}
((((((((*((((&raw mut (*(port)).pb_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_map_pb_ind) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut rmnet_map_pb_ind = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_map_pb_ind) }; tmp = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(tmp)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(port)).pb_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if ((tmp) == (pb_ind)) {
                    list_del_rcu((((&raw mut (*(pb_ind)).list)) as *mut list_head));
                    break '__lbl_done;
                }
            }
        }
    } // label: done
    return (0 as i32);
    0 as i32
}

