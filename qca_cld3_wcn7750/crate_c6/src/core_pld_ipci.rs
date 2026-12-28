// ===========================================================================
// LAYER 1: Module Core Logic — pld_ipci
// Source: qcom/opensource/wlan/qcacld-3.0/core/pld/src/pld_ipci.c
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
    pub static mut pld_ipci_dev_info: [device_info; 2] = unsafe { { let mut __init: [device_info; 2] = core::mem::zeroed();
__init[0].name[0] = 119u8;
__init[0].name[1] = 99u8;
__init[0].name[2] = 110u8;
__init[0].name[3] = 55u8;
__init[0].name[4] = 55u8;
__init[0].name[5] = 53u8;
__init[0].name[6] = 48u8;
__init[0].device_id = (((30544 as i32)) as u16);
__init[1].name[0] = (0 as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut pld_ipci_ops: icnss_driver_ops = unsafe { { let mut __init: icnss_driver_ops = core::mem::zeroed();
__init.name = ((b"pld_ipci_wcn7750\0".as_ptr()) as *mut u8);
__init.dev_info = (((&raw mut (pld_ipci_dev_info))) as *mut device_info);
__init.probe = Some(pld_ipci_probe);
__init.remove = Some(pld_ipci_remove);
__init.shutdown = Some(pld_ipci_shutdown);
__init.reinit = Some(pld_ipci_reinit);
__init.crash_shutdown = Some(pld_ipci_crash_shutdown);
__init.pm_suspend = Some(pld_ipci_pm_suspend);
__init.pm_resume = Some(pld_ipci_pm_resume);
__init.suspend_noirq = Some(pld_ipci_suspend_noirq);
__init.resume_noirq = Some(pld_ipci_resume_noirq);
__init.runtime_suspend = Some(pld_ipci_runtime_suspend);
__init.runtime_resume = Some(pld_ipci_runtime_resume);
__init.uevent = Some(pld_ipci_uevent);
__init.idle_restart = Some(pld_ipci_idle_restart_cb);
__init.idle_shutdown = Some(pld_ipci_idle_shutdown_cb);
__init.collect_driver_dump = Some(pld_ipci_collect_driver_dump);
__init.set_therm_cdev_state = Some(pld_ipci_set_thermal_state);
__init } };
}
use __globals::pld_ipci_dev_info;
pub use __globals::pld_ipci_ops;

// source line 52
unsafe extern "C" fn pld_ipci_probe(mut dev: *mut device) -> i32 {
    let mut pld_context: *mut pld_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pld_context);
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        ret = (0 as i32);
        pld_context = pld_get_global_context();
        if (!(!(pld_context).is_null())) {
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = pld_add_dev(pld_context, dev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut device), (6 as i32));
        if (ret) != 0 {
            break '__lbl_out;
        }
        return (((*((*(pld_context)).ops)).probe).unwrap_unchecked())(dev, (6 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } // label: out
    return ret;
    0 as i32
}

// source line 83
unsafe extern "C" fn pld_ipci_remove(mut dev: *mut device) {
    let mut pld_context: *mut pld_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pld_context);
    let mut errno: i32 = 0 as i32;
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    '__lbl_out: {
        cds_set_driver_loaded((0 as u8));
        cds_set_unload_in_progress((((1 as i32)) as u8));
        errno = __osif_psoc_sync_trans_start_wait(dev, (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"pld_ipci_remove\0".as_ptr()) as *const u8));
        if (errno) != 0 {
            return;
        }
        osif_psoc_sync_unregister(dev);
        osif_psoc_sync_wait_for_ops(psoc_sync);
        pld_context = pld_get_global_context();
        if (!(!(pld_context).is_null())) {
            break '__lbl_out;
        }
        (((*((*(pld_context)).ops)).remove).unwrap_unchecked())(dev, (1 as i32));
        pld_del_dev(pld_context, dev);
    } // label: out
    osif_psoc_sync_trans_stop(psoc_sync);
    osif_psoc_sync_destroy(psoc_sync);
}

// source line 121
unsafe extern "C" fn pld_ipci_reinit(mut dev: *mut device) -> i32 {
    let mut pld_context: *mut pld_context = pld_get_global_context();
    if ((*((*(pld_context)).ops)).reinit).is_some() {
        return (((*((*(pld_context)).ops)).reinit).unwrap_unchecked())(dev, (6 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
    return ((19 as i32)).wrapping_neg();
}

// source line 141
unsafe extern "C" fn pld_ipci_shutdown(mut dev: *mut device) {
    let mut pld_context: *mut pld_context = pld_get_global_context();
    if ((*((*(pld_context)).ops)).shutdown).is_some() {
        (((*((*(pld_context)).ops)).shutdown).unwrap_unchecked())(dev, (6 as i32));
    }
}

// source line 159
unsafe extern "C" fn pld_ipci_crash_shutdown(mut dev: *mut core::ffi::c_void) {
    let mut pld_context: *mut pld_context = pld_get_global_context();
    if ((*((*(pld_context)).ops)).crash_shutdown).is_some() {
        (((*((*(pld_context)).ops)).crash_shutdown).unwrap_unchecked())(((dev) as *mut device), (6 as i32));
    }
}

// source line 177
unsafe extern "C" fn pld_ipci_pm_suspend(mut dev: *mut device) -> i32 {
    let mut pld_context: *mut pld_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pld_context);
    let mut state: pm_message = core::mem::zeroed::<pm_message>();
    (state).event = (2 as i32);
    pld_context = pld_get_global_context();
    return (((*((*(pld_context)).ops)).suspend).unwrap_unchecked())(dev, (6 as i32), state);
}

// source line 196
unsafe extern "C" fn pld_ipci_pm_resume(mut dev: *mut device) -> i32 {
    let mut pld_context: *mut pld_context = pld_get_global_context();
    return (((*((*(pld_context)).ops)).resume).unwrap_unchecked())(dev, (6 as i32));
}

// source line 216
unsafe extern "C" fn pld_ipci_suspend_noirq(mut dev: *mut device) -> i32 {
    let mut pld_context: *mut pld_context = pld_get_global_context();
    if (!(!(pld_context).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((*((*(pld_context)).ops)).suspend_noirq).is_some() {
        return (((*((*(pld_context)).ops)).suspend_noirq).unwrap_unchecked())(dev, (6 as i32));
    }
    return (0 as i32);
}

// source line 241
unsafe extern "C" fn pld_ipci_resume_noirq(mut dev: *mut device) -> i32 {
    let mut pld_context: *mut pld_context = pld_get_global_context();
    if (!(!(pld_context).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((*((*(pld_context)).ops)).resume_noirq).is_some() {
        return (((*((*(pld_context)).ops)).resume_noirq).unwrap_unchecked())(dev, (6 as i32));
    }
    return (0 as i32);
}

// source line 264
unsafe extern "C" fn pld_ipci_runtime_suspend(mut dev: *mut device) -> i32 {
    let mut pld_context: *mut pld_context = pld_get_global_context();
    if (!(!(pld_context).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((!((*(pld_context)).ops).is_null()) && (((*((*(pld_context)).ops)).runtime_suspend).is_some())) {
        return (((*((*(pld_context)).ops)).runtime_suspend).unwrap_unchecked())(dev, (6 as i32));
    }
    return (0 as i32);
}

// source line 288
unsafe extern "C" fn pld_ipci_runtime_resume(mut dev: *mut device) -> i32 {
    let mut pld_context: *mut pld_context = pld_get_global_context();
    if (!(!(pld_context).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((!((*(pld_context)).ops).is_null()) && (((*((*(pld_context)).ops)).runtime_resume).is_some())) {
        return (((*((*(pld_context)).ops)).runtime_resume).unwrap_unchecked())(dev, (6 as i32));
    }
    return (0 as i32);
}

// source line 303
unsafe extern "C" fn pld_update_hang_evt_data(mut evt_data: *mut icnss_uevent_hang_data, mut data: *mut pld_uevent_data) -> i32 {
    if (((!(!(evt_data).is_null()))) || ((!(!(data).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    ((*(data)).hang_data).hang_event_data = (*(evt_data)).hang_event_data;
    ((*(data)).hang_data).hang_event_data_len = (*(evt_data)).hang_event_data_len;
    return (0 as i32);
}

// source line 314
unsafe extern "C" fn pld_ipci_uevent(mut dev: *mut device, mut uevent: *mut icnss_uevent_data) -> i32 {
    let mut pld_context: *mut pld_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pld_context);
    let mut uevent_data: *mut icnss_uevent_fw_down_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_uevent_fw_down_data);
    let mut data: pld_uevent_data = core::mem::zeroed::<pld_uevent_data>();
    let mut hang_data: *mut icnss_uevent_hang_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_uevent_hang_data);
    '__lbl_out: {
        uevent_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_uevent_fw_down_data);
        data = { let mut __init: pld_uevent_data = core::mem::zeroed();
__init.uevent = (0 as u32);
__init };
        hang_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_uevent_hang_data);
        pld_context = pld_get_global_context();
        if (!(!(pld_context).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        if (!(((*((*(pld_context)).ops)).uevent).is_some())) {
            break '__lbl_out;
        }
        if (!(!(uevent).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        match (((*(uevent)).uevent) as i128) {
            0 => '__kf_sw_1: {
                (data).uevent = (((1 as i32)) as u32);
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                if (!(!((*(uevent)).data).is_null())) {
                    return ((22 as i32)).wrapping_neg();
                }
                uevent_data = (((*(uevent)).data) as *mut icnss_uevent_fw_down_data);
                (data).uevent = (0 as u32);
                core::ptr::write_unaligned(((&raw mut (*((pld_uevent_data::__fld_ptr_fw_down((((&raw mut (data))) as *mut pld_uevent_data))) as *mut __anon_rec_deeeac895303)).crashed)) as *mut bool, (*(uevent_data)).crashed);
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                if (!(!((*(uevent)).data).is_null())) {
                    return ((22 as i32)).wrapping_neg();
                }
                hang_data = (((*(uevent)).data) as *mut icnss_uevent_hang_data);
                (data).uevent = (((3 as i32)) as u32);
                pld_update_hang_evt_data(hang_data, (((&raw mut (data))) as *mut pld_uevent_data));
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                if (!(!((*(uevent)).data).is_null())) {
                    return ((22 as i32)).wrapping_neg();
                }
                uevent_data = (((*(uevent)).data) as *mut icnss_uevent_fw_down_data);
                (data).uevent = (((5 as i32)) as u32);
                core::ptr::write_unaligned(((&raw mut (*((pld_uevent_data::__fld_ptr_fw_down((((&raw mut (data))) as *mut pld_uevent_data))) as *mut __anon_rec_deeeac895303)).crashed)) as *mut bool, (*(uevent_data)).crashed);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__lbl_out;
            },
        }
        (((*((*(pld_context)).ops)).uevent).unwrap_unchecked())(dev, (((&raw mut (data))) as *mut pld_uevent_data));
    } // label: out
    return (0 as i32);
    0 as i32
}

// source line 406
unsafe extern "C" fn pld_ipci_collect_driver_dump(mut dev: *mut device, mut input_array: *mut cnss_ssr_driver_dump_entry, mut num_entries: *mut u64) -> i32 {
    let mut pld_context: *mut pld_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pld_context);
    let mut ops: *mut pld_driver_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pld_driver_ops);
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    pld_context = pld_get_global_context();
    if (!(!(pld_context).is_null())) {
        return ret;
    }
    ops = (*(pld_context)).ops;
    if ((*(ops)).collect_driver_dump).is_some() {
        ret = (((*(ops)).collect_driver_dump).unwrap_unchecked())(dev, (6 as i32), input_array, num_entries);
    }
    return ret;
}

// source line 437
unsafe extern "C" fn pld_ipci_idle_restart_cb(mut dev: *mut device) -> i32 {
    let mut pld_context: *mut pld_context = pld_get_global_context();
    if (!(!(pld_context).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((*((*(pld_context)).ops)).idle_restart).is_some() {
        return (((*((*(pld_context)).ops)).idle_restart).unwrap_unchecked())(dev, (6 as i32));
    }
    return ((19 as i32)).wrapping_neg();
}

// source line 461
unsafe extern "C" fn pld_ipci_idle_shutdown_cb(mut dev: *mut device) -> i32 {
    let mut pld_context: *mut pld_context = pld_get_global_context();
    if (!(!(pld_context).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((*((*(pld_context)).ops)).shutdown).is_some() {
        return (((*((*(pld_context)).ops)).idle_shutdown).unwrap_unchecked())(dev, (6 as i32));
    }
    return ((19 as i32)).wrapping_neg();
}

// source line 489
unsafe extern "C" fn pld_ipci_set_thermal_state(mut dev: *mut device, mut thermal_state: u64, mut mon_id: i32) -> i32 {
    let mut pld_context: *mut pld_context = pld_get_global_context();
    if (!(!(pld_context).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((*((*(pld_context)).ops)).set_curr_therm_cdev_state).is_some() {
        return (((*((*(pld_context)).ops)).set_curr_therm_cdev_state).unwrap_unchecked())(dev, thermal_state, mon_id);
    }
    return ((524 as i32)).wrapping_neg();
}

// source line 551
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_ipci_register_driver() -> i32 {
    return __icnss_register_driver((((&raw mut (pld_ipci_ops))) as *mut icnss_driver_ops), (((&raw mut (__this_module))) as *mut module), ((b"qca_cld3_wcn7750\0".as_ptr()) as *const u8));
}

// source line 556
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_ipci_unregister_driver() {
    icnss_unregister_driver((((&raw mut (pld_ipci_ops))) as *mut icnss_driver_ops));
}

// source line 563
#[inline(always)]
unsafe extern "C" fn pld_ipci_populate_shadow_v3_cfg(mut cfg: *mut icnss_wlan_enable_cfg, mut config: *mut pld_wlan_enable_cfg) {
    (*(cfg)).num_shadow_reg_v3_cfg = (*(config)).num_shadow_reg_v3_cfg;
    (*(cfg)).shadow_reg_v3_cfg = (((*(config)).shadow_reg_v3_cfg) as *mut icnss_shadow_reg_v3_cfg);
}

// source line 578
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_ipci_wlan_enable(mut dev: *mut device, mut config: *mut pld_wlan_enable_cfg, mut mode: u32, mut host_version: *const u8) -> i32 {
    let mut cfg: icnss_wlan_enable_cfg = core::mem::zeroed::<icnss_wlan_enable_cfg>();
    let mut icnss_mode: u32 = 0 as u32;
    if (!(!(dev).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    (cfg).num_ce_tgt_cfg = (*(config)).num_ce_tgt_cfg;
    (cfg).ce_tgt_cfg = (((*(config)).ce_tgt_cfg) as *mut ce_tgt_pipe_cfg);
    (cfg).num_ce_svc_pipe_cfg = (*(config)).num_ce_svc_pipe_cfg;
    (cfg).ce_svc_cfg = (((*(config)).ce_svc_cfg) as *mut ce_svc_pipe_cfg);
    (cfg).num_shadow_reg_cfg = (*(config)).num_shadow_reg_cfg;
    (cfg).shadow_reg_cfg = (((*(config)).shadow_reg_cfg) as *mut icnss_shadow_reg_cfg);
    (cfg).num_shadow_reg_v2_cfg = (*(config)).num_shadow_reg_v2_cfg;
    (cfg).shadow_reg_v2_cfg = (((*(config)).shadow_reg_v2_cfg) as *mut icnss_shadow_reg_v2_cfg);
    (cfg).rri_over_ddr_cfg_valid = (*(config)).rri_over_ddr_cfg_valid;
    if (*(config)).rri_over_ddr_cfg_valid {
        ((cfg).rri_over_ddr_cfg).base_addr_low = ((*(config)).rri_over_ddr_cfg).base_addr_low;
        ((cfg).rri_over_ddr_cfg).base_addr_high = ((*(config)).rri_over_ddr_cfg).base_addr_high;
    }
    pld_ipci_populate_shadow_v3_cfg((((&raw mut (cfg))) as *mut icnss_wlan_enable_cfg), config);
    match ((mode) as i128) {
        1 => '__kf_sw_1: {
            icnss_mode = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            icnss_mode = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            icnss_mode = (0 as u32);
            break '__kf_sw_1;
        },
    }
    return icnss_wlan_enable(dev, (((&raw mut (cfg))) as *mut icnss_wlan_enable_cfg), icnss_mode, host_version);
}

// source line 624
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_ipci_wlan_disable(mut dev: *mut device, mut mode: u32) -> i32 {
    if (!(!(dev).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    return icnss_wlan_disable(dev, (((4 as i32)) as u32));
}

// source line 633
unsafe extern "C" fn pld_ipci_populate_hw_cap_info(mut icnss_info: *mut icnss_soc_info, mut info: *mut pld_soc_info) {
    ((*(info)).hw_cap_info).nss = (*(icnss_info)).rd_card_chain_cap;
    ((*(info)).hw_cap_info).bw = (*(icnss_info)).phy_he_channel_width_cap;
    ((*(info)).hw_cap_info).qam = (*(icnss_info)).phy_qam_cap;
}

// source line 651
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_ipci_get_soc_info(mut dev: *mut device, mut info: *mut pld_soc_info) -> i32 {
    let mut errno: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut icnss_info: icnss_soc_info = { let mut __init: icnss_soc_info = core::mem::zeroed();
__init.v_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
    if (((!(!(info).is_null()))) || ((!(!(dev).is_null())))) {
        return ((19 as i32)).wrapping_neg();
    }
    errno = icnss_get_soc_info(dev, (((&raw mut (icnss_info))) as *mut icnss_soc_info));
    if (errno) != 0 {
        return errno;
    }
    (*(info)).v_addr = (icnss_info).v_addr;
    (*(info)).p_addr = (icnss_info).p_addr;
    (*(info)).chip_id = (icnss_info).chip_id;
    (*(info)).chip_family = (icnss_info).chip_family;
    (*(info)).board_id = (icnss_info).board_id;
    (*(info)).soc_id = (icnss_info).soc_id;
    (*(info)).fw_version = (icnss_info).fw_version;
    sized_strscpy((((&raw mut (*(info)).fw_build_timestamp)) as *mut u8), (((((&raw mut (icnss_info).fw_build_timestamp)) as *mut u8)) as *const u8), (33 as u64));
    sized_strscpy((((&raw mut (*(info)).fw_build_id)) as *mut u8), (((((&raw mut (icnss_info).fw_build_id)) as *mut u8)) as *const u8), (129 as u64));
    pld_ipci_populate_hw_cap_info((((&raw mut (icnss_info))) as *mut icnss_soc_info), info);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(info)).dev_mem_info)) as *mut pld_dev_mem_info)).wrapping_offset((i) as isize))).start = ((*((((&raw mut (icnss_info).dev_mem_info)) as *mut icnss_dev_mem_info)).wrapping_offset((i) as isize))).start;
            ((*((((&raw mut (*(info)).dev_mem_info)) as *mut pld_dev_mem_info)).wrapping_offset((i) as isize))).size = ((*((((&raw mut (icnss_info).dev_mem_info)) as *mut icnss_dev_mem_info)).wrapping_offset((i) as isize))).size;
        }
    }
    return (0 as i32);
}

// source line 694
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_ipci_get_irq(mut dev: *mut device, mut ce_id: i32) -> i32 {
    let mut msi_data_start: u32 = 0 as u32;
    let mut msi_data_count: u32 = 0 as u32;
    let mut msi_irq_start: u32 = 0 as u32;
    let mut msi_data: u32 = 0 as u32;
    let mut ret: i32 = icnss_get_user_msi_assignment(dev, ((b"CE\0".as_ptr()) as *mut u8), (((((&raw mut (msi_data_count))) as *mut u32)) as *mut i32), (((&raw mut (msi_data_start))) as *mut u32), (((&raw mut (msi_irq_start))) as *mut u32));
    if (ret) != 0 {
        return ret;
    }
    msi_data = (({ let __a: u32 = ((ce_id) as u32); let __b: u32 = msi_data_count; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }).wrapping_add(msi_irq_start));
    ret = icnss_get_msi_irq(dev, msi_data);
    return ret;
}

