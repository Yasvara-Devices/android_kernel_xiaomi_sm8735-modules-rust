// ===========================================================================
// LAYER 1: Module Core Logic — bus
// Source: qcom/opensource/wlan/platform/cnss2/bus.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 11
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_dev_bus_type(mut dev: *mut device) -> i32 {
    if (!(!(dev).is_null())) {
        return ((-1i128) as i32);
    }
    if (!(!((*(dev)).bus).is_null())) {
        return ((-1i128) as i32);
    }
    if ((memcmp((((*((*(dev)).bus)).name) as *const core::ffi::c_void), ((b"pci\0".as_ptr()) as *const core::ffi::c_void), (((3 as i32)) as u64))) == ((0 as i32))) {
        return (0 as i32);
    } else {
        return ((-1i128) as i32);
    }
    0 as i32
}

// source line 25
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_bus_type(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut bus_type_dt: u32 = ((((-1i128) as i32)) as u32);
    if (((*(plat_priv)).dt_type) == ((((2 as i32)) as u32))) {
        dev = (((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device);
        ret = of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"qcom,bus-type\0".as_ptr()) as *const u8), (((&raw mut (bus_type_dt))) as *mut u32));
        if (!((ret) != 0)) {
            if ((bus_type_dt) < ((((1 as i32)) as u32))) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_bus_type\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Got bus type[%u] from dt\n\0".as_ptr()) as *mut u8), bus_type_dt);
            } else {
                bus_type_dt = ((((-1i128) as i32)) as u32);
            }
        } else {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_bus_type\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"No bus type for multi-exchg dt\n\0".as_ptr()) as *mut u8));
        }
        return ((bus_type_dt) as i32);
    }
    match (((*(plat_priv)).device_id) as i128) {
        62 | 4352 | 4353 | 4354 | 4355 | 4359 | 4362 | 4366 | 4370 | 4369 => '__kf_sw_1: {
            return (0 as i32);
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_bus_type\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unknown device_id: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).device_id);
            return ((-1i128) as i32);
        },
    }
    0 as i32
}

// source line 65
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_dev_to_bus_priv(mut dev: *mut device) -> *mut core::ffi::c_void {
    if (!(!(dev).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    match ((cnss_get_dev_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            return ((cnss_get_pci_priv(to_pci_dev(((dev) as *const device)))) as *mut core::ffi::c_void);
        },
        _ => '__kf_sw_1: {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 78
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_dev_to_plat_priv(mut dev: *mut device) -> *mut cnss_plat_data {
    let mut bus_priv: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(dev).is_null())) {
        return cnss_get_plat_priv((core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device));
    }
    bus_priv = cnss_bus_dev_to_bus_priv(dev);
    if (!(!(bus_priv).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    }
    match ((cnss_get_dev_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_priv_to_plat_priv(bus_priv);
        },
        _ => '__kf_sw_1: {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data)
}

// source line 97
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_init(mut plat_priv: *mut cnss_plat_data) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_init(plat_priv);
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_init\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 112
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_deinit(mut plat_priv: *mut cnss_plat_data) {
    if (!(!(plat_priv).is_null())) {
        return;
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            cnss_pci_deinit(plat_priv);
            return;
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_deinit\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return;
        },
    }
}

// source line 127
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_add_fw_prefix_name(mut plat_priv: *mut cnss_plat_data, mut prefix_name: *mut u8, mut name: *mut u8) {
    if (!(!(plat_priv).is_null())) {
        return;
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            cnss_pci_add_fw_prefix_name((((*(plat_priv)).bus_priv) as *mut cnss_pci_data), prefix_name, name);
            return;
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_add_fw_prefix_name\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return;
        },
    }
}

// source line 144
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_load_tme_patch(mut plat_priv: *mut cnss_plat_data) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_load_tme_patch((((*(plat_priv)).bus_priv) as *mut cnss_pci_data));
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_load_tme_patch\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 159
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_load_sku_license(mut plat_priv: *mut cnss_plat_data) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_load_sku_license((((*(plat_priv)).bus_priv) as *mut cnss_pci_data));
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_load_sku_license\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 174
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_load_tme_opt_file(mut plat_priv: *mut cnss_plat_data, mut file: i32) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_load_tme_opt_file((((*(plat_priv)).bus_priv) as *mut cnss_pci_data), file);
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_load_tme_opt_file\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 190
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_load_m3(mut plat_priv: *mut cnss_plat_data) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_load_m3((((*(plat_priv)).bus_priv) as *mut cnss_pci_data));
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_load_m3\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 205
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_load_aux(mut plat_priv: *mut cnss_plat_data) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_load_aux((((*(plat_priv)).bus_priv) as *mut cnss_pci_data));
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_load_aux\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 220
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_handle_dev_sol_irq(mut plat_priv: *mut cnss_plat_data) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_handle_dev_sol_irq((((*(plat_priv)).bus_priv) as *mut cnss_pci_data));
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_handle_dev_sol_irq\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 235
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_alloc_fw_mem(mut plat_priv: *mut cnss_plat_data) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_alloc_fw_mem((((*(plat_priv)).bus_priv) as *mut cnss_pci_data));
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_alloc_fw_mem\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 250
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_alloc_qdss_mem(mut plat_priv: *mut cnss_plat_data) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_alloc_qdss_mem((((*(plat_priv)).bus_priv) as *mut cnss_pci_data));
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_alloc_qdss_mem\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 265
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_free_qdss_mem(mut plat_priv: *mut cnss_plat_data) {
    if (!(!(plat_priv).is_null())) {
        return;
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            cnss_pci_free_qdss_mem((((*(plat_priv)).bus_priv) as *mut cnss_pci_data));
            return;
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_free_qdss_mem\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return;
        },
    }
}

// source line 281
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_get_wake_irq(mut plat_priv: *mut cnss_plat_data) -> u32 {
    if (!(!(plat_priv).is_null())) {
        return ((((19 as i32)).wrapping_neg()) as u32);
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_get_wake_msi((((*(plat_priv)).bus_priv) as *mut cnss_pci_data));
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_get_wake_irq\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return ((((22 as i32)).wrapping_neg()) as u32);
        },
    }
    0 as u32
}

// source line 296
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_force_fw_assert_hdlr(mut plat_priv: *mut cnss_plat_data) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_force_fw_assert_hdlr((((*(plat_priv)).bus_priv) as *mut cnss_pci_data));
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_force_fw_assert_hdlr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 311
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_qmi_send_get(mut plat_priv: *mut cnss_plat_data) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_qmi_send_get((((*(plat_priv)).bus_priv) as *mut cnss_pci_data));
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_qmi_send_get\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 326
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_qmi_send_put(mut plat_priv: *mut cnss_plat_data) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_qmi_send_put((((*(plat_priv)).bus_priv) as *mut cnss_pci_data));
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_qmi_send_put\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 341
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_fw_boot_timeout_hdlr(mut t: *mut timer_list) {
    let mut plat_priv: *mut cnss_plat_data = { {
}
(((((((t) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((6176 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_plat_data) };
    if (!(!(plat_priv).is_null())) {
        return;
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            cnss_pci_fw_boot_timeout_hdlr((((*(plat_priv)).bus_priv) as *mut cnss_pci_data));
            return;
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_fw_boot_timeout_hdlr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return;
        },
    }
}

// source line 359
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_collect_dump_info(mut plat_priv: *mut cnss_plat_data, mut in_panic: bool) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return (0 as i32);
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_collect_dump_info((((*(plat_priv)).bus_priv) as *mut cnss_pci_data), in_panic);
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_collect_dump_info\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return (0 as i32);
        },
    }
    0 as i32
}

// source line 375
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_device_crashed(mut plat_priv: *mut cnss_plat_data) {
    if (!(!(plat_priv).is_null())) {
        return;
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            cnss_pci_device_crashed((((*(plat_priv)).bus_priv) as *mut cnss_pci_data));
            return;
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_device_crashed\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return;
        },
    }
}

// source line 390
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_call_driver_probe(mut plat_priv: *mut cnss_plat_data) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_call_driver_probe((((*(plat_priv)).bus_priv) as *mut cnss_pci_data));
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_call_driver_probe\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 405
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_call_driver_remove(mut plat_priv: *mut cnss_plat_data) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_call_driver_remove((((*(plat_priv)).bus_priv) as *mut cnss_pci_data));
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_call_driver_remove\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 420
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_dev_powerup(mut plat_priv: *mut cnss_plat_data) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_dev_powerup((((*(plat_priv)).bus_priv) as *mut cnss_pci_data));
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_dev_powerup\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 435
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_dev_shutdown(mut plat_priv: *mut cnss_plat_data) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_dev_shutdown((((*(plat_priv)).bus_priv) as *mut cnss_pci_data));
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_dev_shutdown\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 450
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_dev_crash_shutdown(mut plat_priv: *mut cnss_plat_data) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_dev_crash_shutdown((((*(plat_priv)).bus_priv) as *mut cnss_pci_data));
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_dev_crash_shutdown\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 465
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_dev_ramdump(mut plat_priv: *mut cnss_plat_data) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_dev_ramdump((((*(plat_priv)).bus_priv) as *mut cnss_pci_data));
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_dev_ramdump\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 480
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_register_driver_hdlr(mut plat_priv: *mut cnss_plat_data, mut data: *mut core::ffi::c_void) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_register_driver_hdlr((((*(plat_priv)).bus_priv) as *mut cnss_pci_data), data);
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_register_driver_hdlr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 495
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_runtime_pm_get_sync(mut plat_priv: *mut cnss_plat_data) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_pm_runtime_get_sync((((*(plat_priv)).bus_priv) as *mut cnss_pci_data), (0 as u32));
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_runtime_pm_get_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 510
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_runtime_pm_put(mut plat_priv: *mut cnss_plat_data) {
    if (!(!(plat_priv).is_null())) {
        return;
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            cnss_pci_pm_runtime_mark_last_busy((((*(plat_priv)).bus_priv) as *mut cnss_pci_data));
            cnss_pci_pm_runtime_put_autosuspend((((*(plat_priv)).bus_priv) as *mut cnss_pci_data), (0 as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_runtime_pm_put\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
        },
    }
}

// source line 526
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_unregister_driver_hdlr(mut plat_priv: *mut cnss_plat_data) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_unregister_driver_hdlr((((*(plat_priv)).bus_priv) as *mut cnss_pci_data));
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_unregister_driver_hdlr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 541
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_call_driver_modem_status(mut plat_priv: *mut cnss_plat_data, mut modem_current_status: i32) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_call_driver_modem_status((((*(plat_priv)).bus_priv) as *mut cnss_pci_data), modem_current_status);
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_call_driver_modem_status\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 558
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_fmd_status(mut plat_priv: *mut cnss_plat_data, mut fmd_status: i32) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_fmd_status((((*(plat_priv)).bus_priv) as *mut cnss_pci_data), fmd_status);
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_fmd_status\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 575
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_update_status(mut plat_priv: *mut cnss_plat_data, mut status: u32) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_update_status((((*(plat_priv)).bus_priv) as *mut cnss_pci_data), status);
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_update_status\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 591
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_update_uevent(mut plat_priv: *mut cnss_plat_data, mut status: u32, mut data: *mut core::ffi::c_void) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_call_driver_uevent((((*(plat_priv)).bus_priv) as *mut cnss_pci_data), status, data);
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_update_uevent\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 608
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_is_device_down(mut plat_priv: *mut cnss_plat_data) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pcie_is_device_down((((*(plat_priv)).bus_priv) as *mut cnss_pci_data));
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_is_device_down\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return (0 as i32);
        },
    }
    0 as i32
}

// source line 623
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_shutdown_cleanup(mut plat_priv: *mut cnss_plat_data) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_shutdown_cleanup((((*(plat_priv)).bus_priv) as *mut cnss_pci_data));
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_shutdown_cleanup\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return (0 as i32);
        },
    }
    0 as i32
}

// source line 638
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_check_link_status(mut plat_priv: *mut cnss_plat_data) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_check_link_status((((*(plat_priv)).bus_priv) as *mut cnss_pci_data));
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_check_link_status\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return (0 as i32);
        },
    }
    0 as i32
}

// source line 653
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_recover_link_post_sol(mut plat_priv: *mut cnss_plat_data) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_recover_link_post_sol((((*(plat_priv)).bus_priv) as *mut cnss_pci_data));
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_recover_link_post_sol\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 667
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_recover_link_down(mut plat_priv: *mut cnss_plat_data) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_recover_link_down((((*(plat_priv)).bus_priv) as *mut cnss_pci_data));
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_recover_link_down\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 682
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_debug_reg_read(mut plat_priv: *mut cnss_plat_data, mut offset: u32, mut val: *mut u32, mut raw_access: bool) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_debug_reg_read((((*(plat_priv)).bus_priv) as *mut cnss_pci_data), offset, val, raw_access);
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_debug_reg_read\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return (0 as i32);
        },
    }
    0 as i32
}

// source line 699
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_debug_reg_write(mut plat_priv: *mut cnss_plat_data, mut offset: u32, mut val: u32, mut raw_access: bool) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_debug_reg_write((((*(plat_priv)).bus_priv) as *mut cnss_pci_data), offset, val, raw_access);
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_debug_reg_write\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return (0 as i32);
        },
    }
    0 as i32
}

// source line 716
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_soc_reset_cause_reg_dump(mut plat_priv: *mut cnss_plat_data) {
    if (!(!(plat_priv).is_null())) {
        return;
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            cnss_pci_soc_reset_cause_reg_dump((((*(plat_priv)).bus_priv) as *mut cnss_pci_data));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_soc_reset_cause_reg_dump\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
        },
    }
}

// source line 730
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_get_iova(mut plat_priv: *mut cnss_plat_data, mut addr: *mut u64, mut size: *mut u64) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_get_iova((((*(plat_priv)).bus_priv) as *mut cnss_pci_data), addr, size);
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_get_iova\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 745
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_get_iova_ipa(mut plat_priv: *mut cnss_plat_data, mut addr: *mut u64, mut size: *mut u64) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_get_iova_ipa((((*(plat_priv)).bus_priv) as *mut cnss_pci_data), addr, size);
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_get_iova_ipa\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 761
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_is_smmu_s1_enabled(mut plat_priv: *mut cnss_plat_data) -> bool {
    if (!(!(plat_priv).is_null())) {
        return ((0 as i32)) != 0;
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_is_smmu_s1_enabled((((*(plat_priv)).bus_priv) as *mut cnss_pci_data));
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_is_smmu_s1_enabled\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return ((0 as i32)) != 0;
        },
    }
    false
}

// source line 776
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_update_time_sync_period(mut plat_priv: *mut cnss_plat_data, mut time_sync_period: u32) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_update_time_sync_period((((*(plat_priv)).bus_priv) as *mut cnss_pci_data), time_sync_period);
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_update_time_sync_period\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 793
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_set_therm_cdev_state(mut plat_priv: *mut cnss_plat_data, mut thermal_state: u64, mut tcdev_id: i32) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_set_therm_cdev_state((((*(plat_priv)).bus_priv) as *mut cnss_pci_data), thermal_state, tcdev_id);
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_set_therm_cdev_state\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 811
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_get_msi_assignment(mut plat_priv: *mut cnss_plat_data, mut msi_name: *mut u8, mut num_vectors: *mut i32, mut user_base_data: *mut u32, mut base_vector: *mut u32) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_get_user_msi_assignment((((*(plat_priv)).bus_priv) as *mut cnss_pci_data), msi_name, num_vectors, user_base_data, base_vector);
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_get_msi_assignment\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 833
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_disable_mhi_satellite_cfg(mut plat_priv: *mut cnss_plat_data) {
    if (!(!(plat_priv).is_null())) {
        return;
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            cnss_pci_controller_set_base((((*(plat_priv)).bus_priv) as *mut cnss_pci_data));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_disable_mhi_satellite_cfg\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
        },
    }
}

// source line 853
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_start_xdump_timer(mut plat_priv: *mut cnss_plat_data) {
    if (!(!(plat_priv).is_null())) {
        return;
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            cnss_pci_start_xdump_timer((((*(plat_priv)).bus_priv) as *mut cnss_pci_data));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_start_xdump_timer\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
        },
    }
}

// source line 867
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_get_msi_address(mut plat_priv: *mut cnss_plat_data, mut msi_addr_low: *mut u32, mut msi_addr_high: *mut u32) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_get_msi_address((((*(plat_priv)).bus_priv) as *mut cnss_pci_data), msi_addr_low, msi_addr_high);
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_get_msi_address\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 885
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_notify_mhi_error(mut plat_priv: *mut cnss_plat_data) {
    if (!(!(plat_priv).is_null())) {
        return;
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            cnss_pci_notify_mhi_error((((*(plat_priv)).bus_priv) as *mut cnss_pci_data));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_notify_mhi_error\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
        },
    }
}

// source line 899
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_collect_rddm_seg_info(mut plat_priv: *mut cnss_plat_data, mut rddm_entries: *mut u32, mut rddm_seg_len: *mut u32) -> *mut *mut u8 {
    if (((((!(!(plat_priv).is_null()))) || ((!(!(rddm_entries).is_null()))))) || ((!(!(rddm_seg_len).is_null())))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut u8);
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_collect_rddm_seg_info((((*(plat_priv)).bus_priv) as *mut cnss_pci_data), rddm_entries, rddm_seg_len);
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_collect_rddm_seg_info\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
        },
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut u8);
}

// source line 918
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_bus_lookup_board_id(mut plat_priv: *mut cnss_plat_data, mut board_id: *mut u32) -> i32 {
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(plat_priv)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            return cnss_pci_lookup_board_id((((*(plat_priv)).bus_priv) as *mut cnss_pci_data), board_id);
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_bus_lookup_board_id\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported bus type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).bus_type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

