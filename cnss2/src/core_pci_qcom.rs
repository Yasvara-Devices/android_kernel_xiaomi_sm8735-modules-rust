// ===========================================================================
// LAYER 1: Module Core Logic — pci_qcom
// Source: qcom/opensource/wlan/platform/cnss2/pci_qcom.c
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
    pub static mut __kforge_cl_0: [cnss_msi_user; 4] = unsafe { { let mut __init: [cnss_msi_user; 4] = core::mem::zeroed();
__init[0].name = ((b"MHI\0".as_ptr()) as *mut u8);
__init[0].num_vectors = (3 as i32);
__init[0].base_vector = (0 as u32);
__init[1].name = ((b"CE\0".as_ptr()) as *mut u8);
__init[1].num_vectors = (10 as i32);
__init[1].base_vector = (((3 as i32)) as u32);
__init[2].name = ((b"WAKE\0".as_ptr()) as *mut u8);
__init[2].num_vectors = (1 as i32);
__init[2].base_vector = (((13 as i32)) as u32);
__init[3].name = ((b"DP\0".as_ptr()) as *mut u8);
__init[3].num_vectors = (18 as i32);
__init[3].base_vector = (((14 as i32)) as u32);
__init } };
    pub static mut msi_config: cnss_msi_config = unsafe { { let mut __init: cnss_msi_config = core::mem::zeroed();
__init.total_vectors = (32 as i32);
__init.total_users = (4 as i32);
__init.users = (((&raw mut (__kforge_cl_0))) as *mut cnss_msi_user);
__init } };
}
use __globals::__kforge_cl_0;
use __globals::msi_config;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_pci_prevent_l1: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_pci_prevent_l1 ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_pci_allow_l1: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_pci_allow_l1 ; .previous");

// source line 19
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _cnss_pci_enumerate(mut plat_priv: *mut cnss_plat_data, mut rc_num: u32) -> i32 {
    return msm_pcie_enumerate(rc_num);
}

// source line 24
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_assert_perst(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut pci_dev: *mut pci_dev = (*(pci_priv)).pci_dev;
    return msm_pcie_pm_control((((32 as i32)) as u32), (((*((*(pci_dev)).bus)).number) as u32), ((pci_dev) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
}

// source line 39
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_fmd_enable(mut pci_priv: *mut cnss_pci_data) -> i32 {
    return ((95 as i32)).wrapping_neg();
}

// source line 45
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_disable_pc(mut pci_priv: *mut cnss_pci_data, mut vote: bool) -> i32 {
    let mut pci_dev: *mut pci_dev = (*(pci_priv)).pci_dev;
    return msm_pcie_pm_control((((if (((vote) as i32)) != 0 { (8 as i32) } else { (16 as i32) })) as u32), (((*((*(pci_dev)).bus)).number) as u32), ((pci_dev) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
}

// source line 55
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_set_link_bandwidth(mut pci_priv: *mut cnss_pci_data, mut link_speed: u16, mut link_width: u16) -> i32 {
    return msm_pcie_set_link_bandwidth((*(pci_priv)).pci_dev, link_speed, link_width);
}

// source line 62
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_set_max_link_speed(mut pci_priv: *mut cnss_pci_data, mut rc_num: u32, mut link_speed: u16) -> i32 {
    return msm_pcie_set_target_link_speed(rc_num, ((link_speed) as u32), ((0 as i32)) != 0);
}

// source line 79
unsafe extern "C" fn _cnss_pci_prevent_l1(mut pci_priv: *mut cnss_pci_data) -> i32 {
    return msm_pcie_prevent_l1((*(pci_priv)).pci_dev);
}

// source line 94
unsafe extern "C" fn _cnss_pci_allow_l1(mut pci_priv: *mut cnss_pci_data) {
    msm_pcie_allow_l1((*(pci_priv)).pci_dev);
}

// source line 108
unsafe extern "C" fn cnss_pci_set_link_up(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut pci_dev: *mut pci_dev = (*(pci_priv)).pci_dev;
    let mut pm_ops: u32 = (((4 as i32)) as u32);
    let mut pm_options: u32 = (0 as u32);
    let mut ret: i32 = msm_pcie_pm_control(pm_ops, (((*((*(pci_dev)).bus)).number) as u32), ((pci_dev) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), pm_options);
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_set_link_up\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to resume PCI link with default option, err = %d\n\0".as_ptr()) as *mut u8), ret);
    }
    return ret;
}

// source line 133
unsafe extern "C" fn cnss_pci_set_link_down(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut pci_dev: *mut pci_dev = (*(pci_priv)).pci_dev;
    let mut pm_ops: u32 = 0 as u32;
    let mut pm_options: u32 = (0 as u32);
    let mut ret: i32 = 0 as i32;
    if ((*(pci_priv)).drv_connected_last) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_set_link_down\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Use PCIe DRV suspend\n\0".as_ptr()) as *mut u8));
        pm_ops = (((1 as i32)) as u32);
    } else {
        pm_ops = (((2 as i32)) as u32);
    }
    ret = msm_pcie_pm_control(pm_ops, (((*((*(pci_dev)).bus)).number) as u32), ((pci_dev) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), pm_options);
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_set_link_down\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to suspend PCI link with default option, err = %d\n\0".as_ptr()) as *mut u8), ret);
    }
    return ret;
}

// source line 156
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_update_drv_supported(mut pci_priv: *mut cnss_pci_data) {
    let mut root_port: *mut pci_dev = pcie_find_root_port((*(pci_priv)).pci_dev);
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    let mut root_of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut drv_supported: bool = ((0 as i32)) != 0;
    if (!(!(root_port).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_update_drv_supported\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"PCIe DRV is not supported as root port is null\n\0".as_ptr()) as *mut u8));
        (*(pci_priv)).drv_supported = ((0 as i32)) != 0;
        return;
    }
    root_of_node = ((*(root_port)).dev).of_node;
    if !((*(root_of_node)).parent).is_null() {
        drv_supported = (((((of_property_read_bool((((*(root_of_node)).parent) as *const device_node), ((b"qcom,drv-supported\0".as_ptr()) as *const u8))) as i32)) != 0) || ((((of_property_read_bool((((*(root_of_node)).parent) as *const device_node), ((b"qcom,drv-name\0".as_ptr()) as *const u8))) as i32)) != 0));
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_update_drv_supported\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"PCIe DRV is %s\n\0".as_ptr()) as *mut u8), (if (((drv_supported) as i32)) != 0 { ((b"supported\0".as_ptr()) as *mut u8) } else { ((b"not supported\0".as_ptr()) as *mut u8) }));
    (*(pci_priv)).drv_supported = drv_supported;
    if drv_supported {
        { let __lp = ((&raw mut ((*(plat_priv)).cap).cap_flag)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
        cnss_set_feature_list(plat_priv, (1 as i32));
    }
}

// source line 188
unsafe extern "C" fn cnss_pci_event_cb(mut notify: *mut msm_pcie_notify) {
    let mut pci_dev: *mut pci_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pci_dev);
    let mut pci_priv: *mut cnss_pci_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_pci_data);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut ret: i32 = (0 as i32);
    if (!(!(notify).is_null())) {
        return;
    }
    pci_dev = (((*(notify)).user) as *mut pci_dev);
    if (!(!(pci_dev).is_null())) {
        return;
    }
    pci_priv = cnss_get_pci_priv(pci_dev);
    if (!(!(pci_priv).is_null())) {
        return;
    }
    dev = (((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device);
    match (((*(notify)).event) as i128) {
        64 => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_event_cb\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"PCI link recover callback\n\0".as_ptr()) as *mut u8));
            plat_priv = (*(pci_priv)).plat_priv;
            if (!(!(plat_priv).is_null())) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_event_cb\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"plat_priv is NULL\n\0".as_ptr()) as *mut u8));
                return;
            }
            if (!((((*(plat_priv)).xdump_helper).wl_over_bt_enabled) != 0)) {
                { let __lp = ((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64; let __old = *__lp; let __nv = (__old | ((1 as u64))); *__lp = __nv; __nv };
            }
            ret = msm_pcie_pm_control((((32 as i32)) as u32), (((*((*(pci_dev)).bus)).number) as u32), ((pci_dev) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
            if (ret) != 0 {
                cnss_pci_handle_linkdown(pci_priv);
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_event_cb\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"PCI link down event callback\n\0".as_ptr()) as *mut u8));
            cnss_pci_handle_linkdown(pci_priv);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_event_cb\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"PCI Wake up event callback\n\0".as_ptr()) as *mut u8));
            if (((((((cnss_pci_get_monitor_wake_intr(((pci_priv) as *mut core::ffi::c_void))) as i32)) != 0) && ((cnss_pci_get_auto_suspended(((pci_priv) as *mut core::ffi::c_void))) != 0))) || (((((*(dev)).power).runtime_status) == ((3 as i32))))) {
                cnss_pci_set_monitor_wake_intr(((pci_priv) as *mut core::ffi::c_void), ((0 as i32)) != 0);
                cnss_pci_pm_request_resume(pci_priv);
            }
            complete((((&raw mut (*(pci_priv)).wake_event_complete)) as *mut completion));
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_event_cb\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"DRV subsystem is connected\n\0".as_ptr()) as *mut u8));
            cnss_pci_set_drv_connected(((pci_priv) as *mut core::ffi::c_void), (1 as i32));
            break '__kf_sw_1;
        },
        32 => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_event_cb\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"DRV subsystem is disconnected\n\0".as_ptr()) as *mut u8));
            if (cnss_pci_get_auto_suspended(((pci_priv) as *mut core::ffi::c_void))) != 0 {
                cnss_pci_pm_request_resume(pci_priv);
            }
            cnss_pci_set_drv_connected(((pci_priv) as *mut core::ffi::c_void), (0 as i32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_event_cb\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Received invalid PCI event: %d\n\0".as_ptr()) as *mut u8), (*(notify)).event);
        },
    }
}

// source line 257
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_reg_pci_event(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut pci_event: *mut msm_pcie_register_event = (((&raw mut (*(pci_priv)).msm_pci_event)) as *mut msm_pcie_register_event);
    (*(pci_event)).events = (((69 as i32)) as u32);
    if cnss_pci_get_drv_supported(pci_priv) {
        (*(pci_event)).events = (((((*(pci_event)).events) | ((((16 as i32)) as u32)))) | ((((32 as i32)) as u32)));
    }
    (*(pci_event)).user = (((*(pci_priv)).pci_dev) as *mut core::ffi::c_void);
    (*(pci_event)).mode = (0 as u32);
    (*(pci_event)).callback = Some(cnss_pci_event_cb);
    (*(pci_event)).options = (((2 as i32)) as u32);
    ret = msm_pcie_register_event(pci_event);
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_reg_pci_event\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to register MSM PCI event, err = %d\n\0".as_ptr()) as *mut u8), ret);
    }
    return ret;
}

// source line 285
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_dereg_pci_event(mut pci_priv: *mut cnss_pci_data) {
    msm_pcie_deregister_event((((&raw mut (*(pci_priv)).msm_pci_event)) as *mut msm_pcie_register_event));
}

// source line 290
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlan_adsp_pc_enable(mut pci_priv: *mut cnss_pci_data, mut control: bool) -> i32 {
    let mut pci_dev: *mut pci_dev = (*(pci_priv)).pci_dev;
    let mut ret: i32 = (0 as i32);
    let mut pm_options: u32 = (0 as u32);
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    if (!(cnss_pci_get_drv_supported(pci_priv))) {
        return (0 as i32);
    }
    if (((((*(plat_priv)).adsp_pc_enabled) as i32)) == (((control) as i32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_adsp_pc_enable\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"ADSP power collapse already %s\n\0".as_ptr()) as *mut u8), (if (((control) as i32)) != 0 { ((b"Enabled\0".as_ptr()) as *mut u8) } else { ((b"Disabled\0".as_ptr()) as *mut u8) }));
        return (0 as i32);
    }
    if control {
        { let __old = pm_options; let __nv = (__old & ((((!((8 as i32)))) as u32))); pm_options = __nv; __nv };
    } else {
        { let __old = pm_options; let __nv = (__old | ((((8 as i32)) as u32))); pm_options = __nv; __nv };
    }
    ret = msm_pcie_pm_control((((64 as i32)) as u32), (((*((*(pci_dev)).bus)).number) as u32), ((pci_dev) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), pm_options);
    if (ret) != 0 {
        return ret;
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_adsp_pc_enable\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"%s ADSP power collapse\n\0".as_ptr()) as *mut u8), (if (((control) as i32)) != 0 { ((b"Enable\0".as_ptr()) as *mut u8) } else { ((b"Disable\0".as_ptr()) as *mut u8) }));
    (*(plat_priv)).adsp_pc_enabled = control;
    return (0 as i32);
}

// source line 322
unsafe extern "C" fn cnss_set_pci_link_status(mut pci_priv: *mut cnss_pci_data, mut status: u32) -> i32 {
    let mut link_speed: u16 = 0 as u16;
    let mut link_width: u16 = (*(pci_priv)).def_link_width;
    let mut one_lane: u16 = (((1 as i32)) as u16);
    let mut ret: i32 = 0 as i32;
    cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_pci_link_status\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Set PCI link status to: %u\n\0".as_ptr()) as *mut u8), status);
    match ((status) as i128) {
        0 => '__kf_sw_1: {
            link_speed = (((1 as i32)) as u16);
            if (!((link_width) != 0)) {
                link_width = one_lane;
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            link_speed = (((2 as i32)) as u16);
            if (!((link_width) != 0)) {
                link_width = one_lane;
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            link_speed = (*(pci_priv)).def_link_speed;
            if (((!((link_speed) != 0))) || ((!((link_width) != 0)))) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_pci_link_status\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"PCI link speed or width is not valid\n\0".as_ptr()) as *mut u8));
                return ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_pci_link_status\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unknown PCI link status config: %u\n\0".as_ptr()) as *mut u8), status);
            return ((22 as i32)).wrapping_neg();
        },
    }
    ret = cnss_pci_set_link_bandwidth(pci_priv, link_speed, link_width);
    if (!((ret) != 0)) {
        (*(pci_priv)).cur_link_speed = link_speed;
    }
    return ret;
}

// source line 361
unsafe extern "C" fn __cnss_set_pci_link(mut pci_priv: *mut cnss_pci_data, mut link_up: bool) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut retry: i32 = 0 as i32;
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut sw_ctrl_gpio: i32 = 0 as i32;
    let mut wlan_sw_ctrl_gpio: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ret = (0 as i32);
                retry = (0 as i32);
                plat_priv = (*(pci_priv)).plat_priv;
                sw_ctrl_gpio = ((*(plat_priv)).pinctrl_info).sw_ctrl_gpio;
                wlan_sw_ctrl_gpio = ((*(plat_priv)).pinctrl_info).wlan_sw_ctrl_gpio;
                cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"__cnss_set_pci_link\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"%s PCI link\n\0".as_ptr()) as *mut u8), (if (((link_up) as i32)) != 0 { ((b"Resuming\0".as_ptr()) as *mut u8) } else { ((b"Suspending\0".as_ptr()) as *mut u8) }));
                if (!(link_up)) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: retry
            1 => {
                ret = cnss_pci_set_link_up(pci_priv);
                if (((ret) != 0) && ((({ let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old }) < ((3 as i32))))) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"__cnss_set_pci_link\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Retry PCI link training #%d\n\0".as_ptr()) as *mut u8), retry);
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"__cnss_set_pci_link\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Values of SW_CTRL GPIO: %d WLAN_SW_CTRL_GPIO: %d\n\0".as_ptr()) as *mut u8), cnss_get_input_gpio_value(plat_priv, sw_ctrl_gpio), cnss_get_input_gpio_value(plat_priv, wlan_sw_ctrl_gpio));
                    if ((*(pci_priv)).pci_link_down_ind) != 0 {
                        msleep((((((500 as i32)).wrapping_mul(retry))) as u32));
                    }
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                __kforge_lbl = 3; continue '__kforge_sm;
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_if_else_0
            2 => {
                {
                    if ((((((*(pci_priv)).drv_connected_last) as i32)) != 0) && ((((((*(pci_priv)).cur_link_speed) as i32)) > ((2 as i32))))) {
                        cnss_set_pci_link_status(pci_priv, (((1 as i32)) as u32));
                    }
                    ret = cnss_pci_set_link_down(pci_priv);
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_0
            3 => {
                if ((*(pci_priv)).drv_connected_last) != 0 {
                    if (((((((link_up) as i32)) != 0) && ((!((ret) != 0))))) || ((((!(link_up))) && ((ret) != 0)))) {
                        cnss_set_pci_link_status(pci_priv, (((2 as i32)) as u32));
                    }
                }
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 406
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_set_pci_link(mut pci_priv: *mut cnss_pci_data, mut link_up: bool) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    if (*(plat_priv)).rc_pm_control {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_pci_link\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"RC PM is enabled, skipping link pm\n\0".as_ptr()) as *mut u8));
        return (0 as i32);
    }
    return __cnss_set_pci_link(pci_priv, link_up);
}

// source line 418
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_set_pci_pwrctrl(mut pci_priv: *mut cnss_pci_data, mut power_on: bool) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    if (!((*(plat_priv)).rc_pm_control)) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_pci_pwrctrl\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"RC PM is disabled, skipping power control\n\0".as_ptr()) as *mut u8));
        return (0 as i32);
    }
    return __cnss_set_pci_link(pci_priv, power_on);
}

// source line 430
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_prevent_l1(mut dev: *mut device) -> i32 {
    let mut pci_dev: *mut pci_dev = to_pci_dev(((dev) as *const device));
    let mut pci_priv: *mut cnss_pci_data = cnss_get_pci_priv(pci_dev);
    let mut ret: i32 = 0 as i32;
    if (!(!(pci_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_prevent_l1\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"pci_priv is NULL\n\0".as_ptr()) as *mut u8));
        return ((19 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(pci_priv)).bus_lock)) as *mut mutex));
    ret = __cnss_pci_prevent_l1(dev);
    mutex_unlock((((&raw mut (*(pci_priv)).bus_lock)) as *mut mutex));
    return ret;
}

// source line 449
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __cnss_pci_prevent_l1(mut dev: *mut device) -> i32 {
    let mut pci_dev: *mut pci_dev = to_pci_dev(((dev) as *const device));
    let mut pci_priv: *mut cnss_pci_data = cnss_get_pci_priv(pci_dev);
    let mut ret: i32 = 0 as i32;
    if (!(!(pci_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"__cnss_pci_prevent_l1\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"pci_priv is NULL\n\0".as_ptr()) as *mut u8));
        return ((19 as i32)).wrapping_neg();
    }
    if (((((*(pci_priv)).pci_link_state) as i32)) == ((0 as i32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"__cnss_pci_prevent_l1\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"PCIe link is in suspend state\n\0".as_ptr()) as *mut u8));
        return ((5 as i32)).wrapping_neg();
    }
    if ((*(pci_priv)).pci_link_down_ind) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"__cnss_pci_prevent_l1\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"PCIe link is down\n\0".as_ptr()) as *mut u8));
        return ((5 as i32)).wrapping_neg();
    }
    ret = _cnss_pci_prevent_l1(pci_priv);
    if ((ret) == (((5 as i32)).wrapping_neg())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"__cnss_pci_prevent_l1\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to prevent PCIe L1, considered as link down\n\0".as_ptr()) as *mut u8));
        cnss_pci_link_down(dev);
    }
    return ret;
}

// source line 479
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_allow_l1(mut dev: *mut device) {
    let mut pci_dev: *mut pci_dev = to_pci_dev(((dev) as *const device));
    let mut pci_priv: *mut cnss_pci_data = cnss_get_pci_priv(pci_dev);
    if (!(!(pci_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_allow_l1\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"pci_priv is NULL\n\0".as_ptr()) as *mut u8));
        return;
    }
    mutex_lock((((&raw mut (*(pci_priv)).bus_lock)) as *mut mutex));
    __cnss_pci_allow_l1(dev);
    mutex_unlock((((&raw mut (*(pci_priv)).bus_lock)) as *mut mutex));
}

// source line 495
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __cnss_pci_allow_l1(mut dev: *mut device) {
    let mut pci_dev: *mut pci_dev = to_pci_dev(((dev) as *const device));
    let mut pci_priv: *mut cnss_pci_data = cnss_get_pci_priv(pci_dev);
    if (!(!(pci_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"__cnss_pci_allow_l1\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"pci_priv is NULL\n\0".as_ptr()) as *mut u8));
        return;
    }
    if (((((*(pci_priv)).pci_link_state) as i32)) == ((0 as i32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"__cnss_pci_allow_l1\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"PCIe link is in suspend state\n\0".as_ptr()) as *mut u8));
        return;
    }
    if ((*(pci_priv)).pci_link_down_ind) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"__cnss_pci_allow_l1\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"PCIe link is down\n\0".as_ptr()) as *mut u8));
        return;
    }
    _cnss_pci_allow_l1(pci_priv);
}

// source line 518
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_is_sync_probe() -> bool {
    return ((1 as i32)) != 0;
}

// source line 523
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_get_msi_assignment(mut pci_priv: *mut cnss_pci_data) -> i32 {
    (*(pci_priv)).msi_config = (((&raw mut (msi_config))) as *mut cnss_msi_config);
    return (0 as i32);
}

// source line 564
unsafe extern "C" fn cnss_pci_smmu_fault_handler(mut domain: *mut iommu_domain, mut dev: *mut device, mut iova: u64, mut flags: i32, mut handler_token: *mut core::ffi::c_void) -> i32 {
    let mut pci_priv: *mut cnss_pci_data = ((handler_token) as *mut cnss_pci_data);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_smmu_fault_handler\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"fatal: SMMU fault happened with IOVA 0x%lx\n\0".as_ptr()) as *mut u8), iova);
    if (!(!(pci_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_smmu_fault_handler\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"pci_priv is NULL\n\0".as_ptr()) as *mut u8));
        return ((19 as i32)).wrapping_neg();
    }
    (*(pci_priv)).is_smmu_fault = ((1 as i32)) != 0;
    cnss_pci_update_status(pci_priv, (((4 as i32)) as u32));
    if ((cnss_force_fw_assert((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device))) == (((95 as i32)).wrapping_neg())) {
        {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_smmu_fault_handler\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"ASSERT at line %d\n\0".as_ptr()) as *mut u8), (580 as i32));
            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_cnss2_pci_qcom_24();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        }
    }
    return ((38 as i32)).wrapping_neg();
}

// source line 588
unsafe extern "C" fn cnss_register_iommu_fault_handler(mut pci_priv: *mut cnss_pci_data) {
    iommu_set_fault_handler((*(pci_priv)).iommu_domain, Some(cnss_pci_smmu_fault_handler), ((pci_priv) as *mut core::ffi::c_void));
}

// source line 596
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_get_iommu_addr(mut pci_priv: *mut cnss_pci_data, mut iommu_group_node: *mut device_node) -> i32 {
    let mut pci_dev: *mut pci_dev = (*(pci_priv)).pci_dev;
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut maps: *const u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
    let mut end: *const u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
    let mut size: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut iommu_name: [u8; 50] = core::mem::zeroed::<[u8; 50]>();
    if (!(!((*(pci_priv)).plat_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_get_iommu_addr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"plat_priv is NULL\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    ret = snprintf((((&raw mut (iommu_name))) as *mut u8), (((50 as i32)) as u64), ((b"cnss_pci%d_iommu_region_partition\0".as_ptr()) as *const u8), (*((*(pci_priv)).plat_priv)).rc_num);
    if ((((ret) < ((0 as i32)))) || (((ret) >= ((50 as i32))))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_get_iommu_addr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to get iommu node rc:%d ret:%d\n\0".as_ptr()) as *mut u8), (*((*(pci_priv)).plat_priv)).rc_num, ret);
        return ((22 as i32)).wrapping_neg();
    }
    of_node = of_find_node_by_name(((*(pci_dev)).dev).of_node, (((((&raw mut (iommu_name))) as *mut u8)) as *const u8));
    if (!(!(of_node).is_null())) {
        of_node = of_find_node_by_name(((*(pci_dev)).dev).of_node, ((b"cnss_pci0_iommu_region_partition\0".as_ptr()) as *const u8));
    }
    if (!(!(of_node).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    maps = ((of_get_property(((of_node) as *const device_node), ((b"iommu-addresses\0".as_ptr()) as *const u8), (((&raw mut (size))) as *mut i32))) as *const u32);
    if (!(!(maps).is_null())) {
        of_node_put(of_node);
        return ((22 as i32)).wrapping_neg();
    }
    end = (maps).wrapping_offset(({ let __a: u64 = ((size) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize);
    (*(pci_priv)).smmu_iova_start = (0 as u64);
    '__kf_loop_1: while ((maps) < (end)) {
        let mut iova: u64 = 0 as u64;
        let mut length: u64 = 0 as u64;
        { let __old = maps; let __nv = (__old).wrapping_offset(1); maps = __nv; __old };
        maps = of_translate_dma_region(((*(pci_dev)).dev).of_node, maps, (((&raw mut (iova))) as *mut u64), (((&raw mut (length))) as *mut u64));
        if (!(((*(pci_priv)).smmu_iova_start) != 0)) {
            (*(pci_priv)).smmu_iova_start = length;
        } else {
            (*(pci_priv)).smmu_iova_len = ((iova).wrapping_sub((*(pci_priv)).smmu_iova_start));
        }
    }
    of_node_put(of_node);
    return (if ((((*(pci_priv)).smmu_iova_start) != 0) && (((*(pci_priv)).smmu_iova_len) != 0)) { (0 as i32) } else { ((22 as i32)).wrapping_neg() });
}

// source line 690
unsafe extern "C" fn cnss_pci_init_smmuv3(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut pci_dev: *mut pci_dev = (*(pci_priv)).pci_dev;
    let mut ret: i32 = (0 as i32);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_init_smmuv3\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Enabling SMMUV3 S1 stage\n\0".as_ptr()) as *mut u8));
    (*(pci_priv)).iommu_domain = iommu_get_domain_for_dev((((&raw mut (*(pci_dev)).dev)) as *mut device));
    if (!(!((*(pci_priv)).iommu_domain).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_init_smmuv3\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to get IOMMU domain\n\0".as_ptr()) as *mut u8));
        return ((19 as i32)).wrapping_neg();
    }
    cnss_register_iommu_fault_handler(pci_priv);
    cnss_register_iommu_fault_handler_irq(pci_priv);
    ret = cnss_pci_get_iommu_addr(pci_priv, (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_init_smmuv3\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid SMMUv3 size window, err = %d\n\0".as_ptr()) as *mut u8), ret);
        return ret;
    }
    (*(pci_priv)).smmu_s1_enable = (((1 as i32)) as u8);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_init_smmuv3\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"smmuv3_iova_start: %pa, smmu_iova_len: 0x%zx\n\0".as_ptr()) as *mut u8), (((&raw mut (*(pci_priv)).smmu_iova_start)) as *mut u64), (*(pci_priv)).smmu_iova_len);
    return (0 as i32);
}

// source line 720
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_init_smmu(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut pci_dev: *mut pci_dev = (*(pci_priv)).pci_dev;
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut res: *mut resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut resource);
    let mut iommu_dma_type: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ret: i32 = (0 as i32);
    if of_property_read_bool(((((*(pci_dev)).dev).of_node) as *const device_node), ((b"wlan-smmuv3\0".as_ptr()) as *const u8)) {
        return cnss_pci_init_smmuv3(pci_priv);
    }
    of_node = of_parse_phandle(((((*(pci_dev)).dev).of_node) as *const device_node), ((b"qcom,iommu-group\0".as_ptr()) as *const u8), (0 as i32));
    if (!(!(of_node).is_null())) {
        return ret;
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_init_smmu\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Initializing SMMU\n\0".as_ptr()) as *mut u8));
    (*(pci_priv)).iommu_domain = iommu_get_domain_for_dev((((&raw mut (*(pci_dev)).dev)) as *mut device));
    ret = of_property_read_string(((of_node) as *const device_node), ((b"qcom,iommu-dma\0".as_ptr()) as *const u8), (((&raw mut (iommu_dma_type))) as *mut *const u8));
    if (((!((ret) != 0))) && ((!((strcmp(((b"fastmap\0".as_ptr()) as *const u8), iommu_dma_type)) != 0)))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_init_smmu\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Enabling SMMU S1 stage\n\0".as_ptr()) as *mut u8));
        (*(pci_priv)).smmu_s1_enable = (((1 as i32)) as u8);
        cnss_register_iommu_fault_handler(pci_priv);
        cnss_register_iommu_fault_handler_irq(pci_priv);
    }
    ret = cnss_pci_get_iommu_addr(pci_priv, of_node);
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_init_smmu\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid SMMU size window, err = %d\n\0".as_ptr()) as *mut u8), ret);
        of_node_put(of_node);
        return ret;
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_init_smmu\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"smmu_iova_start: %pa, smmu_iova_len: 0x%zx\n\0".as_ptr()) as *mut u8), (((&raw mut (*(pci_priv)).smmu_iova_start)) as *mut u64), (*(pci_priv)).smmu_iova_len);
    res = platform_get_resource_byname((*(plat_priv)).plat_dev, (((512 as i32)) as u32), ((b"smmu_iova_ipa\0".as_ptr()) as *const u8));
    if !(res).is_null() {
        (*(pci_priv)).smmu_iova_ipa_start = (*(res)).start;
        (*(pci_priv)).smmu_iova_ipa_current = (*(res)).start;
        (*(pci_priv)).smmu_iova_ipa_len = resource_size(((res) as *const resource));
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_init_smmu\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"smmu_iova_ipa_start: %pa, smmu_iova_ipa_len: 0x%zx\n\0".as_ptr()) as *mut u8), (((&raw mut (*(pci_priv)).smmu_iova_ipa_start)) as *mut u64), (*(pci_priv)).smmu_iova_ipa_len);
    }
    (*(pci_priv)).iommu_geometry = ((of_property_read_bool(((of_node) as *const device_node), ((b"qcom,iommu-geometry\0".as_ptr()) as *const u8))) as u8);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_init_smmu\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"iommu_geometry: %d\n\0".as_ptr()) as *mut u8), (((*(pci_priv)).iommu_geometry) as i32));
    of_node_put(of_node);
    return (0 as i32);
}

// source line 779
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _cnss_pci_get_reg_dump(mut pci_priv: *mut cnss_pci_data, mut buf: *mut u8, mut len: u32) -> i32 {
    return msm_pcie_reg_dump((*(pci_priv)).pci_dev, buf, len);
}

// source line 785
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_init_warm_reset_params(mut pci_priv: *mut cnss_pci_data) {
}

// source line 789
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_dev_warm_reset(mut pci_priv: *mut cnss_pci_data, mut power_on: bool) -> i32 {
    return ((95 as i32)).wrapping_neg();
}

