// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_config
// Source: qcom/opensource/datarmnet/core/rmnet_config.c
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
    pub static rmnet_policy: [nla_policy; 6] = unsafe { { let mut __init: [nla_policy; 6] = core::mem::zeroed();
__init[1].r#type = (((2 as i32)) as u8);
__init[2].len = (((8u64)) as u16);
__init[3].len = (((20u64)) as u16);
__init[4].len = (((8u64)) as u16);
__init[5].r#type = (((1 as i32)) as u8);
__init } };
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut rmnet_dev_notifier: notifier_block = unsafe { { let mut __init: notifier_block = core::mem::zeroed();
__init.notifier_call = Some(rmnet_config_notify_cb);
__init } };
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut rmnet_link_ops: rtnl_link_ops = unsafe { { let mut __init: rtnl_link_ops = core::mem::zeroed();
__init.kind = ((b"rmnet\0".as_ptr()) as *const u8);
__init.maxtype = (((5 as i32)) as u32);
__init.priv_size = (504u64);
__init.setup = Some(rmnet_vnd_setup);
__init.validate = Some(rmnet_rtnl_validate);
__init.newlink = Some(rmnet_newlink);
__init.dellink = Some(rmnet_dellink);
__init.get_size = Some(rmnet_get_size);
__init.changelink = Some(rmnet_changelink);
__init.policy = (((&raw const (rmnet_policy))) as *const nla_policy);
__init.fill_info = Some(rmnet_fill_info);
__init } };
}
use __globals::rmnet_policy;
use __globals::rmnet_dev_notifier;
pub use __globals::rmnet_link_ops;

core::arch::global_asm!(".globl init_module\n.set init_module, rmnet_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, rmnet_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_is_real_dev_registered: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_is_real_dev_registered ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_get_port: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_get_port ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_get_endpoint: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_get_endpoint ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_get_qmi_pt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_get_qmi_pt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_get_qos_pt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_get_qos_pt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_get_rmnet_port: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_get_rmnet_port ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_get_rmnet_dev: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_get_rmnet_dev ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_reset_qmi_pt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_reset_qmi_pt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_init_qmi_pt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_init_qmi_pt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_get_packets: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_get_packets ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_set_powersave_format: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_set_powersave_format ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_clear_powersave_format: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_clear_powersave_format ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_enable_all_flows: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_enable_all_flows ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_all_flows_enabled: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_all_flows_enabled ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_prepare_ps_bearers: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_prepare_ps_bearers ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_get_powersave_notif: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_get_powersave_notif ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_get_real_dev: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_get_real_dev ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_get_dlmarker_info: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_get_dlmarker_info ; .previous");

// source line 84
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_is_real_dev_registered(mut real_dev: *const net_device) -> i32 {
    return ((((((match ({ { let mut __UNIQUE_ID_rcu_877: Option<unsafe extern "C" fn(*mut *mut sk_buff) -> u32> = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw const (*(real_dev)).rx_handler)) as *const Option<unsafe extern "C" fn(*mut *mut sk_buff) -> u32>)) as *const Option<unsafe extern "C" fn(*mut *mut sk_buff) -> u32>)) as *const Option<unsafe extern "C" fn(*mut *mut sk_buff) -> u32>) };
__UNIQUE_ID_rcu_877 } }) { Some(__f) => __f as usize, None => 0usize }) as u64)) == (((rmnet_rx_handler as *const () as usize) as u64)))) as i32);
}

// source line 92
unsafe extern "C" fn rmnet_get_port_rtnl(mut real_dev: *const net_device) -> *mut rmnet_port {
    return (({ {
}
(*(real_dev)).rx_handler_data }) as *mut rmnet_port);
}

// source line 97
unsafe extern "C" fn rmnet_unregister_real_device(mut real_dev: *mut net_device, mut port: *mut rmnet_port) -> i32 {
    if ((*(port)).nr_rmnet_devs) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    netdev_rx_handler_unregister(real_dev);
    rmnet_map_cmd_exit(port);
    rmnet_map_tx_aggregate_exit(port);
    rmnet_descriptor_deinit(port);
    kfree(((port) as *const core::ffi::c_void));
    dev_put(real_dev);
    {  };
    return (0 as i32);
}

// source line 119
unsafe extern "C" fn rmnet_register_real_device(mut real_dev: *mut net_device) -> i32 {
    let mut port: *mut rmnet_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_port);
    let mut rc: i32 = 0 as i32;
    let mut entry: i32 = 0 as i32;
    let mut __ret_do_once: bool = false;
    let mut __ret_once: bool = false;
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err: {
        { let mut __ret_do_once: bool = (!((!((!((rtnl_is_locked()) != 0))))));
if ((core::hint::unlikely(__ret_do_once)) && (({ #[unsafe(link_section = ".data..once")]
#[used(compiler)]
static mut __already_done: bool = false;
let mut __ret_once: bool = ((0 as i32)) != 0;
if core::hint::unlikely((!(__already_done))) {
    __already_done = ((1 as i32)) != 0;
    __ret_once = ((1 as i32)) != 0;
}
((core::hint::unlikely(__ret_once)) as i64) }) != 0)) {
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"RTNL: assertion failed at %s (%d)\n\0".as_ptr()) as *const u8), ((b"rmnet_config.c\0".as_ptr()) as *mut u8), (124 as i32));
    __kabi_asm_rmnet_core_rmnet_config_1();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}
((core::hint::unlikely(__ret_do_once)) as i64) };
        if (rmnet_is_real_dev_registered(((real_dev) as *const net_device))) != 0 {
            return (0 as i32);
        }
        port = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((2872u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((2872u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut rmnet_port);
        if (!(!(port).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(port)).dev = real_dev;
        ((*(port)).phy_shs_cfg).config = (((7 as u64)) as u16);
        ((*(port)).phy_shs_cfg).map_mask = (((255 as i32)) as u16);
        ((*(port)).phy_shs_cfg).max_pkts = (((200 as i32)) as u16);
        rmnet_map_tx_aggregate_init(port);
        rmnet_map_cmd_init(port);
        {
            entry = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = entry; let __nv = (__old).wrapping_add(1); entry = __nv; __old }; }
                if !(((entry) < ((255 as i32)))) { break '__kf_loop_1; }
                (*((((((((&raw mut (*(port)).muxed_ep)) as *mut hlist_head)).wrapping_offset((entry) as isize))) as *mut hlist_head))).first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
            }
        }
        rc = rmnet_descriptor_init(port);
        if (rc) != 0 {
            break '__lbl_err;
        }
        rc = netdev_rx_handler_register(real_dev, Some(rmnet_rx_handler), ((port) as *mut core::ffi::c_void));
        if (rc) != 0 {
            rc = ((16 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        dev_hold(real_dev);
        {  };
        return (0 as i32);
    } // label: err
    rmnet_descriptor_deinit(port);
    kfree(((port) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 168
unsafe extern "C" fn rmnet_unregister_bridge(mut dev: *mut net_device, mut port: *mut rmnet_port) {
    let mut bridge_port: *mut rmnet_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_port);
    let mut bridge_dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    if (((((*(port)).rmnet_mode) as i32)) != ((2 as i32))) {
        return;
    }
    if (!(((*(port)).nr_rmnet_devs) != 0)) {
        bridge_dev = (*(port)).bridge_ep;
        bridge_port = rmnet_get_port_rtnl(((bridge_dev) as *const net_device));
        (*(bridge_port)).bridge_ep = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
        (*(bridge_port)).rmnet_mode = (((1 as i32)) as u8);
    } else {
        bridge_dev = (*(port)).bridge_ep;
        bridge_port = rmnet_get_port_rtnl(((bridge_dev) as *const net_device));
        rmnet_unregister_real_device(bridge_dev, bridge_port);
    }
}

// source line 192
unsafe extern "C" fn rmnet_newlink(mut dev: *mut net_device, mut params: *mut rtnl_newlink_params, mut extack: *mut netlink_ext_ack) -> i32 {
    let mut src_net: *mut net = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net);
    let mut tb: *mut *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut nlattr);
    let mut data: *mut *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut nlattr);
    let mut real_dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut mode: i32 = 0 as i32;
    let mut ep: *mut rmnet_endpoint = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint);
    let mut port: *mut rmnet_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_port);
    let mut data_format: u32 = 0 as u32;
    let mut err: i32 = 0 as i32;
    let mut mux_id: u16 = 0 as u16;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut flags: *mut ifla_rmnet_flags = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ifla_rmnet_flags);
    let mut agg_params: *mut rmnet_egress_agg_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_egress_agg_params);
    let mut state: u8 = 0 as u8;
    '__lbl_err0: {
        '__lbl_err1: {
            src_net = (*(params)).src_net;
            tb = (*(params)).tb;
            data = (*(params)).data;
            mode = (1 as i32);
            err = (0 as i32);
            real_dev = __dev_get_by_index(src_net, ((nla_get_u32((((*(tb).wrapping_offset(((5 as i32)) as isize))) as *const nlattr))) as i32));
            if (((!(!(real_dev).is_null()))) || ((!(!(dev).is_null())))) {
                return ((19 as i32)).wrapping_neg();
            }
            if (!(!((*(data).wrapping_offset(((1 as i32)) as isize))).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            ep = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((32u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((32u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut rmnet_endpoint);
            if (!(!(ep).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            mux_id = nla_get_u16((((*(data).wrapping_offset(((1 as i32)) as isize))) as *const nlattr));
            err = rmnet_register_real_device(real_dev);
            if (err) != 0 {
                break '__lbl_err0;
            }
            port = rmnet_get_port_rtnl(((real_dev) as *const net_device));
            err = rmnet_vnd_newlink(((mux_id) as u8), dev, port, real_dev, ep);
            if (err) != 0 {
                break '__lbl_err1;
            }
            (*(port)).rmnet_mode = ((mode) as u8);
            hlist_add_head_rcu((((&raw mut (*(ep)).hlnode)) as *mut hlist_node), (((((((&raw mut (*(port)).muxed_ep)) as *mut hlist_head)).wrapping_offset((mux_id) as isize))) as *mut hlist_head));
            if !((*(data).wrapping_offset(((2 as i32)) as isize))).is_null() {
                flags = ((nla_data((((*(data).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) as *mut ifla_rmnet_flags);
                data_format = (((*(flags)).flags) & ((*(flags)).mask));
                {  };
                if ((((((*(port)).data_format) as u64)) & ((134217728 as u64)))) != 0 {
                    { let __old = data_format; let __nv = (__old | ((((134217728 as u64)) as u32))); data_format = __nv; __nv };
                }
                (*(port)).data_format = data_format;
            }
            if !((*(data).wrapping_offset(((4 as i32)) as isize))).is_null() {
                state = (0 as u8);
                agg_params = ((nla_data((((*(data).wrapping_offset(((4 as i32)) as isize))) as *const nlattr))) as *mut rmnet_egress_agg_params);
                if !((*(data).wrapping_offset(((5 as i32)) as isize))).is_null() {
                    state = nla_get_u8((((*(data).wrapping_offset(((5 as i32)) as isize))) as *const nlattr));
                }
                rmnet_map_update_ul_agg_config((((((((&raw mut (*(port)).agg_state)) as *mut rmnet_aggregation_state)).wrapping_offset((state) as isize))) as *mut rmnet_aggregation_state), (*(agg_params)).agg_size, (*(agg_params)).agg_count, (*(agg_params)).agg_features, (*(agg_params)).agg_time);
            }
            return (0 as i32);
        } // label: err1
        rmnet_unregister_real_device(real_dev, port);
    } // label: err0
    kfree(((ep) as *const core::ffi::c_void));
    return err;
    0 as i32
}

// source line 268
unsafe extern "C" fn rmnet_dellink(mut dev: *mut net_device, mut head: *mut list_head) {
    let mut r#priv: *mut rmnet_priv = ((netdev_priv(((dev) as *const net_device))) as *mut rmnet_priv);
    let mut real_dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut ep: *mut rmnet_endpoint = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint);
    let mut port: *mut rmnet_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_port);
    let mut mux_id: u8 = 0 as u8;
    real_dev = (*(r#priv)).real_dev;
    if (((!(!(real_dev).is_null()))) || ((!((rmnet_is_real_dev_registered(((real_dev) as *const net_device))) != 0)))) {
        return;
    }
    port = rmnet_get_port_rtnl(((real_dev) as *const net_device));
    mux_id = rmnet_vnd_get_mux(dev);
    ep = rmnet_get_endpoint(port, mux_id);
    if !(ep).is_null() {
        hlist_del_init_rcu((((&raw mut (*(ep)).hlnode)) as *mut hlist_node));
        synchronize_rcu();
        rmnet_unregister_bridge(dev, port);
        rmnet_vnd_dellink(mux_id, port, ep);
        kfree(((ep) as *const core::ffi::c_void));
    }
    if (!(((*(port)).nr_rmnet_devs) != 0)) {
        qmi_rmnet_qmi_exit((*(port)).qmi_info, ((port) as *mut core::ffi::c_void));
    }
    unregister_netdevice(dev);
    qmi_rmnet_qos_exit_post();
    rmnet_unregister_real_device(real_dev, port);
}

// source line 304
unsafe extern "C" fn rmnet_force_unassociate_device(mut dev: *mut net_device) {
    let mut real_dev: *mut net_device = dev;
    let mut tmp_ep: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut ep: *mut rmnet_endpoint = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint);
    let mut port: *mut rmnet_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_port);
    let mut bkt_ep: u64 = 0 as u64;
    let mut list: list_head = core::mem::zeroed::<list_head>();
    list = { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (list))) as *mut list_head);
__init.prev = (((&raw mut (list))) as *mut list_head);
__init };
    let mut cleanup_list: hlist_head = { let mut __init: hlist_head = core::mem::zeroed();
__init.first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
__init };
    if (!((rmnet_is_real_dev_registered(((real_dev) as *const net_device))) != 0)) {
        return;
    }
    { let mut __ret_do_once: bool = (!((!((!((rtnl_is_locked()) != 0))))));
if ((core::hint::unlikely(__ret_do_once)) && (({ #[unsafe(link_section = ".data..once")]
#[used(compiler)]
static mut __already_done: bool = false;
let mut __ret_once: bool = ((0 as i32)) != 0;
if core::hint::unlikely((!(__already_done))) {
    __already_done = ((1 as i32)) != 0;
    __ret_once = ((1 as i32)) != 0;
}
((core::hint::unlikely(__ret_once)) as i64) }) != 0)) {
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"RTNL: assertion failed at %s (%d)\n\0".as_ptr()) as *const u8), ((b"rmnet_config.c\0".as_ptr()) as *mut u8), (317 as i32));
    __kabi_asm_rmnet_core_rmnet_config_2();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}
((core::hint::unlikely(__ret_do_once)) as i64) };
    port = rmnet_get_port_rtnl(((dev) as *const net_device));
    qmi_rmnet_qmi_exit((*(port)).qmi_info, ((port) as *mut core::ffi::c_void));
    rmnet_unregister_bridge(dev, port);
    {
        { { let __v: u64 = (0 as u64); bkt_ep = __v; __v }; { let __v: *mut rmnet_endpoint = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint); ep = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = bkt_ep; let __nv = (__old).wrapping_add(1); bkt_ep = __nv; __old }; }
            if !(((((ep) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint)))) && (((bkt_ep) < ((255 as u64)))))) { break '__kf_loop_1; }
            {
                ep = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (*(port)).muxed_ep)) as *mut hlist_head)).wrapping_offset((bkt_ep) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_endpoint) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint) }) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut rmnet_endpoint = { let mut ____ptr: *mut hlist_node = tmp_ep;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_endpoint) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint) }) }; ep = __v; __v }; }
                    if !(((!(ep).is_null()) && (((1 as i32)) != 0))) { break '__kf_loop_2; }
                    unregister_netdevice_queue((*(ep)).egress_dev, (((&raw mut (list))) as *mut list_head));
                    rmnet_vnd_dellink((*(ep)).mux_id, port, ep);
                    hlist_del_init_rcu((((&raw mut (*(ep)).hlnode)) as *mut hlist_node));
                    hlist_add_head((((&raw mut (*(ep)).hlnode)) as *mut hlist_node), (((&raw mut (cleanup_list))) as *mut hlist_head));
                }
            }
        }
    }
    synchronize_rcu();
    {
        ep = { let mut ____ptr: *mut hlist_node = (*((((&raw mut (cleanup_list))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_endpoint) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint) }) };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut rmnet_endpoint = { let mut ____ptr: *mut hlist_node = tmp_ep;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_endpoint) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint) }) }; ep = __v; __v }; }
            if !(((!(ep).is_null()) && (((1 as i32)) != 0))) { break '__kf_loop_3; }
            hlist_del((((&raw mut (*(ep)).hlnode)) as *mut hlist_node));
            kfree(((ep) as *const core::ffi::c_void));
        }
    }
    unregister_netdevice_many((((&raw mut (list))) as *mut list_head));
    qmi_rmnet_qos_exit_post();
    rmnet_unregister_real_device(real_dev, port);
}

// source line 349
unsafe extern "C" fn rmnet_config_notify_cb(mut nb: *mut notifier_block, mut event: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut dev: *mut net_device = netdev_notifier_info_to_dev(((data) as *const netdev_notifier_info));
    let mut rc: i32 = 0 as i32;
    if (!(!(dev).is_null())) {
        return (0 as i32);
    }
    match ((event) as i128) {
        5 => '__kf_sw_1: {
            if (((*(dev)).rtnl_link_ops) == ((((((&raw mut (rmnet_link_ops))) as *mut rtnl_link_ops)) as *const rtnl_link_ops))) {
                rc = netdev_rx_handler_register(dev, Some(rmnet_rx_priv_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if (rc) != 0 {
                    return (32770 as i32);
                }
            }
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            if (((*(dev)).rtnl_link_ops) == ((((((&raw mut (rmnet_link_ops))) as *mut rtnl_link_ops)) as *const rtnl_link_ops))) {
                netdev_rx_handler_unregister(dev);
                break '__kf_sw_1;
            }
            {  };
            rmnet_force_unassociate_device(dev);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            rmnet_vnd_reset_mac_addr(dev);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 393
unsafe extern "C" fn rmnet_rtnl_validate(mut tb: *mut *mut nlattr, mut data: *mut *mut nlattr, mut extack: *mut netlink_ext_ack) -> i32 {
    let mut agg_params: *mut rmnet_egress_agg_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_egress_agg_params);
    let mut mux_id: u16 = 0 as u16;
    if (!(!(data).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if !((*(data).wrapping_offset(((1 as i32)) as isize))).is_null() {
        mux_id = nla_get_u16((((*(data).wrapping_offset(((1 as i32)) as isize))) as *const nlattr));
        if ((((mux_id) as i32)) > ((254 as i32))) {
            return ((34 as i32)).wrapping_neg();
        }
    }
    if !((*(data).wrapping_offset(((4 as i32)) as isize))).is_null() {
        agg_params = ((nla_data((((*(data).wrapping_offset(((4 as i32)) as isize))) as *const nlattr))) as *mut rmnet_egress_agg_params);
        if (((*(agg_params)).agg_time) < ((((1000000 as i32)) as u32))) {
            return ((22 as i32)).wrapping_neg();
        }
        if !((*(data).wrapping_offset(((5 as i32)) as isize))).is_null() {
            let mut state: u8 = nla_get_u8((((*(data).wrapping_offset(((5 as i32)) as isize))) as *const nlattr));
            if ((((state) as i32)) >= ((2 as i32))) {
                return ((34 as i32)).wrapping_neg();
            }
        }
    }
    return (0 as i32);
}

// source line 424
unsafe extern "C" fn rmnet_changelink(mut dev: *mut net_device, mut tb: *mut *mut nlattr, mut data: *mut *mut nlattr, mut extack: *mut netlink_ext_ack) -> i32 {
    let mut r#priv: *mut rmnet_priv = ((netdev_priv(((dev) as *const net_device))) as *mut rmnet_priv);
    let mut real_dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut ep: *mut rmnet_endpoint = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint);
    let mut port: *mut rmnet_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_port);
    let mut mux_id: u16 = 0 as u16;
    let mut data_format: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    real_dev = __dev_get_by_index(dev_net(((dev) as *const net_device)), ((nla_get_u32((((*(tb).wrapping_offset(((5 as i32)) as isize))) as *const nlattr))) as i32));
    if (((((!(!(real_dev).is_null()))) || ((!(!(dev).is_null()))))) || ((!((rmnet_is_real_dev_registered(((real_dev) as *const net_device))) != 0)))) {
        return ((19 as i32)).wrapping_neg();
    }
    port = rmnet_get_port_rtnl(((real_dev) as *const net_device));
    if !((*(data).wrapping_offset(((1 as i32)) as isize))).is_null() {
        mux_id = nla_get_u16((((*(data).wrapping_offset(((1 as i32)) as isize))) as *const nlattr));
        ep = rmnet_get_endpoint(port, (*(r#priv)).mux_id);
        if (!(!(ep).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        hlist_del_init_rcu((((&raw mut (*(ep)).hlnode)) as *mut hlist_node));
        hlist_add_head_rcu((((&raw mut (*(ep)).hlnode)) as *mut hlist_node), (((((((&raw mut (*(port)).muxed_ep)) as *mut hlist_head)).wrapping_offset((mux_id) as isize))) as *mut hlist_head));
        (*(ep)).mux_id = ((mux_id) as u8);
        (*(r#priv)).mux_id = ((mux_id) as u8);
    }
    if !((*(data).wrapping_offset(((2 as i32)) as isize))).is_null() {
        let mut flags: *mut ifla_rmnet_flags = ((nla_data((((*(data).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) as *mut ifla_rmnet_flags);
        data_format = (((*(flags)).flags) & ((*(flags)).mask));
        if ((((((*(port)).data_format) as u64)) & ((134217728 as u64)))) != 0 {
            { let __old = data_format; let __nv = (__old | ((((134217728 as u64)) as u32))); data_format = __nv; __nv };
        }
        (*(port)).data_format = data_format;
    }
    if !((*(data).wrapping_offset(((3 as i32)) as isize))).is_null() {
        let mut qos: *mut nlattr = (*(data).wrapping_offset(((3 as i32)) as isize));
        let mut tcm: *mut tcmsg = ((nla_data(((qos) as *const nlattr))) as *mut tcmsg);
        rc = qmi_rmnet_change_link(dev, ((port) as *mut core::ffi::c_void), ((tcm) as *mut core::ffi::c_void), ((nla_len(((qos) as *const nlattr))) as i32));
    }
    if !((*(data).wrapping_offset(((4 as i32)) as isize))).is_null() {
        let mut agg_params: *mut rmnet_egress_agg_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_egress_agg_params);
        let mut state: u8 = (0 as u8);
        agg_params = ((nla_data((((*(data).wrapping_offset(((4 as i32)) as isize))) as *const nlattr))) as *mut rmnet_egress_agg_params);
        if !((*(data).wrapping_offset(((5 as i32)) as isize))).is_null() {
            state = nla_get_u8((((*(data).wrapping_offset(((5 as i32)) as isize))) as *const nlattr));
        }
        rmnet_map_update_ul_agg_config((((((((&raw mut (*(port)).agg_state)) as *mut rmnet_aggregation_state)).wrapping_offset((state) as isize))) as *mut rmnet_aggregation_state), (*(agg_params)).agg_size, (*(agg_params)).agg_count, (*(agg_params)).agg_features, (*(agg_params)).agg_time);
    }
    return rc;
}

// source line 493
unsafe extern "C" fn rmnet_get_size(mut dev: *const net_device) -> u64 {
    return ((((((((nla_total_size((2 as i32))).wrapping_add(nla_total_size((((8u64)) as i32))))).wrapping_add(nla_total_size((((20u64)) as i32))))).wrapping_add(nla_total_size((((8u64)) as i32))))) as u64);
}

// source line 506
unsafe extern "C" fn rmnet_fill_info(mut skb: *mut sk_buff, mut dev: *const net_device) -> i32 {
    let mut r#priv: *mut rmnet_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_priv);
    let mut real_dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut f: ifla_rmnet_flags = core::mem::zeroed::<ifla_rmnet_flags>();
    let mut port: *mut rmnet_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_port);
    let mut state: *mut rmnet_aggregation_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_aggregation_state);
    '__lbl_nla_put_failure: {
        r#priv = ((netdev_priv(dev)) as *mut rmnet_priv);
        port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_port);
        real_dev = (*(r#priv)).real_dev;
        if (nla_put_u16(skb, (1 as i32), (((*(r#priv)).mux_id) as u16))) != 0 {
            break '__lbl_nla_put_failure;
        }
        if (rmnet_is_real_dev_registered(((real_dev) as *const net_device))) != 0 {
            port = rmnet_get_port_rtnl(((real_dev) as *const net_device));
            (f).flags = (*(port)).data_format;
        } else {
            (f).flags = (0 as u32);
        }
        (f).mask = (((!((0 as i32)))) as u32);
        if (nla_put(skb, (2 as i32), (((8u64)) as i32), (((((&raw mut (f))) as *mut ifla_rmnet_flags)) as *const core::ffi::c_void))) != 0 {
            break '__lbl_nla_put_failure;
        }
        if !(port).is_null() {
            state = (((((((&raw mut (*(port)).agg_state)) as *mut rmnet_aggregation_state)).wrapping_offset(((0 as i32)) as isize))) as *mut rmnet_aggregation_state);
            if (nla_put(skb, (4 as i32), (((8u64)) as i32), (((((&raw mut (*(state)).params)) as *mut rmnet_egress_agg_params)) as *const core::ffi::c_void))) != 0 {
                break '__lbl_nla_put_failure;
            }
        }
        return (0 as i32);
    } // label: nla_put_failure
    return ((90 as i32)).wrapping_neg();
    0 as i32
}

// source line 565
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_get_port(mut real_dev: *mut net_device) -> *mut rmnet_port {
    if (rmnet_is_real_dev_registered(((real_dev) as *const net_device))) != 0 {
        return (({ let mut __UNIQUE_ID_rcu_880: *mut core::ffi::c_void = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(real_dev)).rx_handler_data)) as *mut *mut core::ffi::c_void)) as *const *mut core::ffi::c_void)) as *const *mut core::ffi::c_void) };
{
}
__UNIQUE_ID_rcu_880 }) as *mut rmnet_port);
    } else {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_port);
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_port)
}

// source line 574
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_get_endpoint(mut port: *mut rmnet_port, mut mux_id: u8) -> *mut rmnet_endpoint {
    let mut ep: *mut rmnet_endpoint = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint);
    {
        { {  }; { let __v: *mut rmnet_endpoint = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_883: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((((((&raw mut (*(port)).muxed_ep)) as *mut hlist_head)).wrapping_offset((mux_id) as isize))) as *mut hlist_head))).first)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_883 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_endpoint) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint) }) }; ep = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut rmnet_endpoint = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_885: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((&raw mut (*(ep)).hlnode)) as *mut hlist_node))).next)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_885 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_endpoint) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint) }) }; ep = __v; __v }; }
            if !(!(ep).is_null()) { break '__kf_loop_1; }
            if (((((*(ep)).mux_id) as i32)) == (((mux_id) as i32))) {
                return ep;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint);
}

// source line 587
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_add_bridge(mut rmnet_dev: *mut net_device, mut slave_dev: *mut net_device, mut extack: *mut netlink_ext_ack) -> i32 {
    let mut r#priv: *mut rmnet_priv = ((netdev_priv(((rmnet_dev) as *const net_device))) as *mut rmnet_priv);
    let mut real_dev: *mut net_device = (*(r#priv)).real_dev;
    let mut port: *mut rmnet_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_port);
    let mut slave_port: *mut rmnet_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_port);
    let mut err: i32 = 0 as i32;
    port = rmnet_get_port(real_dev);
    if (((((*(port)).nr_rmnet_devs) as i32)) > ((1 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (rmnet_is_real_dev_registered(((slave_dev) as *const net_device))) != 0 {
        return ((16 as i32)).wrapping_neg();
    }
    err = rmnet_register_real_device(slave_dev);
    if (err) != 0 {
        return ((16 as i32)).wrapping_neg();
    }
    slave_port = rmnet_get_port(slave_dev);
    (*(slave_port)).rmnet_mode = (((2 as i32)) as u8);
    (*(slave_port)).bridge_ep = real_dev;
    (*(port)).rmnet_mode = (((2 as i32)) as u8);
    (*(port)).bridge_ep = slave_dev;
    {  };
    return (0 as i32);
}

// source line 622
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_del_bridge(mut rmnet_dev: *mut net_device, mut slave_dev: *mut net_device) -> i32 {
    let mut r#priv: *mut rmnet_priv = ((netdev_priv(((rmnet_dev) as *const net_device))) as *mut rmnet_priv);
    let mut real_dev: *mut net_device = (*(r#priv)).real_dev;
    let mut port: *mut rmnet_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_port);
    let mut slave_port: *mut rmnet_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_port);
    port = rmnet_get_port(real_dev);
    (*(port)).rmnet_mode = (((1 as i32)) as u8);
    (*(port)).bridge_ep = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    slave_port = rmnet_get_port(slave_dev);
    rmnet_unregister_real_device(slave_dev, slave_port);
    {  };
    return (0 as i32);
}

// source line 640
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_get_qmi_pt(mut port: *mut core::ffi::c_void) -> *mut core::ffi::c_void {
    if !(port).is_null() {
        return (*(((port) as *mut rmnet_port))).qmi_info;
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 649
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_get_qos_pt(mut dev: *mut net_device) -> *mut core::ffi::c_void {
    let mut r#priv: *mut rmnet_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_priv);
    if !(dev).is_null() {
        r#priv = ((netdev_priv(((dev) as *const net_device))) as *mut rmnet_priv);
        return { let mut __UNIQUE_ID_rcu_889: *mut core::ffi::c_void = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(r#priv)).qos_info)) as *mut *mut core::ffi::c_void)) as *const *mut core::ffi::c_void)) as *const *mut core::ffi::c_void) };
{
}
__UNIQUE_ID_rcu_889 };
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 662
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_get_rmnet_port(mut dev: *mut net_device) -> *mut core::ffi::c_void {
    let mut r#priv: *mut rmnet_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_priv);
    if !(dev).is_null() {
        r#priv = ((netdev_priv(((dev) as *const net_device))) as *mut rmnet_priv);
        return ((rmnet_get_port((*(r#priv)).real_dev)) as *mut core::ffi::c_void);
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 675
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_get_rmnet_dev(mut port: *mut core::ffi::c_void, mut mux_id: u8) -> *mut net_device {
    let mut ep: *mut rmnet_endpoint = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint);
    if !(port).is_null() {
        ep = rmnet_get_endpoint(((port) as *mut rmnet_port), mux_id);
        if !(ep).is_null() {
            return (*(ep)).egress_dev;
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
}

// source line 689
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_reset_qmi_pt(mut port: *mut core::ffi::c_void) {
    if !(port).is_null() {
        (*(((port) as *mut rmnet_port))).qmi_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
}

// source line 696
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_init_qmi_pt(mut port: *mut core::ffi::c_void, mut qmi: *mut core::ffi::c_void) {
    if !(port).is_null() {
        (*(((port) as *mut rmnet_port))).qmi_info = qmi;
    }
}

// source line 703
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_get_packets(mut port: *mut core::ffi::c_void, mut rx: *mut u64, mut tx: *mut u64) {
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut r#priv: *mut rmnet_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_priv);
    let mut ps: *mut rmnet_pcpu_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_pcpu_stats);
    let mut cpu: u32 = 0 as u32;
    let mut start: u32 = 0 as u32;
    let mut ep: *mut rmnet_endpoint = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint);
    let mut bkt: u64 = 0 as u64;
    if (((((!(!(port).is_null()))) || ((!(!(tx).is_null()))))) || ((!(!(rx).is_null())))) {
        return;
    }
    (*(tx)) = (0 as u64);
    (*(rx)) = (0 as u64);
    rcu_read_lock();
    {
        { { let __v: u64 = (0 as u64); bkt = __v; __v }; { let __v: *mut rmnet_endpoint = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint); ep = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = bkt; let __nv = (__old).wrapping_add(1); bkt = __nv; __old }; }
            if !(((((ep) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint)))) && (((bkt) < ((255 as u64)))))) { break '__kf_loop_1; }
            {
                { {  }; { let __v: *mut rmnet_endpoint = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_896: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((((((&raw mut (*(((port) as *mut rmnet_port))).muxed_ep)) as *mut hlist_head)).wrapping_offset((bkt) as isize))) as *mut hlist_head))).first)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_896 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_endpoint) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint) }) }; ep = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut rmnet_endpoint = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_898: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((&raw mut (*(ep)).hlnode)) as *mut hlist_node))).next)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_898 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_endpoint) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint) }) }; ep = __v; __v }; }
                    if !(!(ep).is_null()) { break '__kf_loop_2; }
                    dev = (*(ep)).egress_dev;
                    if (!(!(dev).is_null())) {
                        continue '__kf_loop_2;
                    }
                    r#priv = ((netdev_priv(((dev) as *const net_device))) as *mut rmnet_priv);
                    {
                        cpu = (0 as u32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = cpu; let __nv = (__old).wrapping_add(1); cpu = __nv; __old }; }
                            if !({ { let __v: u32 = ((find_next_bit((((&raw const (*((((((&raw mut (__cpu_possible_mask))) as *mut cpumask)) as *const cpumask))).bits)) as *const u64), (((((32 as i32)) as u32)) as u64), ((cpu) as u64))) as u32); cpu = __v; __v }; ((cpu) < ((((32 as i32)) as u32))) }) { break '__kf_loop_3; }
                            ps = { {
    let mut __vpp_verify: *const core::ffi::c_void = (((core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_pcpu_stats)) as *const core::ffi::c_void);
    __vpp_verify;
}
(((((((((((*(r#priv)).pcpu_stats) as u64)) as *mut rmnet_pcpu_stats)) as u64)).wrapping_add((*((((&raw mut (__per_cpu_offset))) as *mut u64)).wrapping_offset((cpu) as isize))))) as *mut rmnet_pcpu_stats) };
                            '__kf_loop_4: loop {
                                '__kf_dw_4: {
                                    start = u64_stats_fetch_begin((((((&raw mut (*(ps)).syncp)) as *mut u64_stats_sync)) as *const u64_stats_sync));
                                    { let __lp = (tx) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*(ps)).stats).tx_pkts); *__lp = __nv; __nv };
                                    { let __lp = (rx) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*(ps)).stats).rx_pkts); *__lp = __nv; __nv };
                                }
                                if !(u64_stats_fetch_retry((((((&raw mut (*(ps)).syncp)) as *mut u64_stats_sync)) as *const u64_stats_sync), start)) { break '__kf_loop_4; }
                            }
                        }
                    }
                }
            }
        }
    }
    rcu_read_unlock();
}

// source line 738
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_set_powersave_format(mut port: *mut core::ffi::c_void) {
    if (!(!(port).is_null())) {
        return;
    }
    { let __lp = ((&raw mut (*(((port) as *mut rmnet_port))).data_format)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((134217728 as u64)) as u32))); *__lp = __nv; __nv };
}

// source line 746
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_clear_powersave_format(mut port: *mut core::ffi::c_void) {
    if (!(!(port).is_null())) {
        return;
    }
    { let __lp = ((&raw mut (*(((port) as *mut rmnet_port))).data_format)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((134217728 as u64)))) as u32))); *__lp = __nv; __nv };
}

// source line 754
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_enable_all_flows(mut port: *mut core::ffi::c_void) {
    let mut ep: *mut rmnet_endpoint = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint);
    let mut bkt: u64 = 0 as u64;
    if core::hint::unlikely((!(!(port).is_null()))) {
        return;
    }
    rcu_read_lock();
    {
        { { let __v: u64 = (0 as u64); bkt = __v; __v }; { let __v: *mut rmnet_endpoint = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint); ep = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = bkt; let __nv = (__old).wrapping_add(1); bkt = __nv; __old }; }
            if !(((((ep) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint)))) && (((bkt) < ((255 as u64)))))) { break '__kf_loop_1; }
            {
                { {  }; { let __v: *mut rmnet_endpoint = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_903: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((((((&raw mut (*(((port) as *mut rmnet_port))).muxed_ep)) as *mut hlist_head)).wrapping_offset((bkt) as isize))) as *mut hlist_head))).first)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_903 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_endpoint) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint) }) }; ep = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut rmnet_endpoint = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_905: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((&raw mut (*(ep)).hlnode)) as *mut hlist_node))).next)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_905 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_endpoint) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint) }) }; ep = __v; __v }; }
                    if !(!(ep).is_null()) { break '__kf_loop_2; }
                    qmi_rmnet_enable_all_flows((*(ep)).egress_dev);
                }
            }
        }
    }
    rcu_read_unlock();
}

// source line 771
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_all_flows_enabled(mut port: *mut core::ffi::c_void) -> bool {
    let mut ep: *mut rmnet_endpoint = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint);
    let mut bkt: u64 = 0 as u64;
    let mut ret: bool = false;
    let mut ____ptr: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut __UNIQUE_ID_rcu_908: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut ____ptr__1: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut __UNIQUE_ID_rcu_910: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    '__lbl_out: {
        ret = ((1 as i32)) != 0;
        if core::hint::unlikely((!(!(port).is_null()))) {
            return ((1 as i32)) != 0;
        }
        rcu_read_lock();
        {
            { { let __v: u64 = (0 as u64); bkt = __v; __v }; { let __v: *mut rmnet_endpoint = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint); ep = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = bkt; let __nv = (__old).wrapping_add(1); bkt = __nv; __old }; }
                if !(((((ep) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint)))) && (((bkt) < ((255 as u64)))))) { break '__kf_loop_1; }
                {
                    { {  }; { let __v: *mut rmnet_endpoint = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_908: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((((((&raw mut (*(((port) as *mut rmnet_port))).muxed_ep)) as *mut hlist_head)).wrapping_offset((bkt) as isize))) as *mut hlist_head))).first)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_908 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_endpoint) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint) }) }; ep = __v; __v } };
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut rmnet_endpoint = { let mut ____ptr__1: *mut hlist_node = { let mut __UNIQUE_ID_rcu_910: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((&raw mut (*(ep)).hlnode)) as *mut hlist_node))).next)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_910 };
(if !(____ptr__1).is_null() { { {
}
(((((((____ptr__1) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_endpoint) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint) }) }; ep = __v; __v }; }
                        if !(!(ep).is_null()) { break '__kf_loop_2; }
                        if (!(qmi_rmnet_all_flows_enabled((*(ep)).egress_dev))) {
                            ret = ((0 as i32)) != 0;
                            break '__lbl_out;
                        }
                    }
                }
            }
        }
    } // label: out
    rcu_read_unlock();
    return ret;
    false
}

// source line 795
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_prepare_ps_bearers(mut port: *mut core::ffi::c_void, mut num_bearers: *mut u8, mut bearer_id: *mut u8) {
    let mut ep: *mut rmnet_endpoint = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint);
    let mut bkt: u64 = 0 as u64;
    let mut current_num_bearers: u8 = (0 as u8);
    let mut number_bearers_left: u8 = (0 as u8);
    let mut num_bearers_in_out: u8 = 0 as u8;
    if core::hint::unlikely((((!(!(port).is_null()))) || ((!(!(num_bearers).is_null()))))) {
        return;
    }
    number_bearers_left = (*(num_bearers));
    rcu_read_lock();
    {
        { { let __v: u64 = (0 as u64); bkt = __v; __v }; { let __v: *mut rmnet_endpoint = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint); ep = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = bkt; let __nv = (__old).wrapping_add(1); bkt = __nv; __old }; }
            if !(((((ep) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint)))) && (((bkt) < ((255 as u64)))))) { break '__kf_loop_1; }
            {
                { {  }; { let __v: *mut rmnet_endpoint = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_913: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((((((&raw mut (*(((port) as *mut rmnet_port))).muxed_ep)) as *mut hlist_head)).wrapping_offset((bkt) as isize))) as *mut hlist_head))).first)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_913 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_endpoint) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint) }) }; ep = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut rmnet_endpoint = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_915: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((&raw mut (*(ep)).hlnode)) as *mut hlist_node))).next)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_915 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_endpoint) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint) }) }; ep = __v; __v }; }
                    if !(!(ep).is_null()) { break '__kf_loop_2; }
                    num_bearers_in_out = number_bearers_left;
                    qmi_rmnet_prepare_ps_bearers((*(ep)).egress_dev, (((&raw mut (num_bearers_in_out))) as *mut u8), (if !(bearer_id).is_null() { (bearer_id).wrapping_offset((((current_num_bearers) as i32)) as isize) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8) }));
                    { let __old = current_num_bearers; let __nv = __old.wrapping_add(((((num_bearers_in_out) as i32)) as u8)); current_num_bearers = __nv; __nv };
                    { let __old = number_bearers_left; let __nv = __old.wrapping_sub(((((num_bearers_in_out) as i32)) as u8)); number_bearers_left = __nv; __nv };
                }
            }
        }
    }
    rcu_read_unlock();
    (*(num_bearers)) = current_num_bearers;
}

// source line 825
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_get_powersave_notif(mut port: *mut core::ffi::c_void) -> i32 {
    if (!(!(port).is_null())) {
        return (0 as i32);
    }
    return (((((((*(((port) as *mut rmnet_port))).data_format) as u64)) & ((67108864 as u64)))) as i32);
}

// source line 833
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_get_real_dev(mut port: *mut core::ffi::c_void) -> *mut net_device {
    if !(port).is_null() {
        return (*(((port) as *mut rmnet_port))).dev;
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
}

// source line 842
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_get_dlmarker_info(mut port: *mut core::ffi::c_void) -> i32 {
    if (!(!(port).is_null())) {
        return (0 as i32);
    }
    return (((((((*(((port) as *mut rmnet_port))).data_format) as u64)) & ((1610612736 as u64)))) as i32);
}

// source line 855
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn rmnet_init() -> i32 {
    let mut rc: i32 = register_netdevice_notifier((((&raw mut (rmnet_dev_notifier))) as *mut notifier_block));
    if ((rc) != ((0 as i32))) {
        return rc;
    }
    rc = rtnl_link_register((((&raw mut (rmnet_link_ops))) as *mut rtnl_link_ops));
    if ((rc) != ((0 as i32))) {
        unregister_netdevice_notifier((((&raw mut (rmnet_dev_notifier))) as *mut notifier_block));
        return rc;
    }
    rc = rmnet_ll_init();
    if ((rc) != ((0 as i32))) {
        unregister_netdevice_notifier((((&raw mut (rmnet_dev_notifier))) as *mut notifier_block));
        rtnl_link_unregister((((&raw mut (rmnet_link_ops))) as *mut rtnl_link_ops));
        return rc;
    }
    rmnet_core_genl_init();
    try_module_get((((&raw mut (__this_module))) as *mut module));
    return rc;
}

// source line 882
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn rmnet_exit() {
    unregister_netdevice_notifier((((&raw mut (rmnet_dev_notifier))) as *mut notifier_block));
    rtnl_link_unregister((((&raw mut (rmnet_link_ops))) as *mut rtnl_link_ops));
    rmnet_ll_exit();
    rmnet_core_genl_deinit();
    module_put((((&raw mut (__this_module))) as *mut module));
}

