// ===========================================================================
// LAYER 1: Module Core Logic — multibus_ipci
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/dispatcher/multibus_ipci.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 32
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_initialize_ipci_ops(mut hif_sc: *mut hif_softc) -> u32 {
    let mut bus_ops: *mut hif_bus_ops = (((&raw mut (*(hif_sc)).bus_ops)) as *mut hif_bus_ops);
    (*(bus_ops)).hif_bus_open = Some(hif_ipci_open);
    (*(bus_ops)).hif_bus_close = Some(hif_ipci_close);
    (*(bus_ops)).hif_bus_prevent_linkdown = Some(hif_ipci_prevent_linkdown);
    (*(bus_ops)).hif_reset_soc = Some(hif_dummy_reset_soc);
    (*(bus_ops)).hif_bus_suspend = Some(hif_ipci_bus_suspend);
    (*(bus_ops)).hif_bus_resume = Some(hif_ipci_bus_resume);
    (*(bus_ops)).hif_bus_suspend_noirq = Some(hif_ipci_bus_suspend_noirq);
    (*(bus_ops)).hif_bus_resume_noirq = Some(hif_ipci_bus_resume_noirq);
    (*(bus_ops)).hif_target_sleep_state_adjust = Some(hif_dummy_target_sleep_state_adjust);
    (*(bus_ops)).hif_disable_isr = Some(hif_ipci_disable_isr);
    (*(bus_ops)).hif_nointrs = Some(hif_ipci_nointrs);
    (*(bus_ops)).hif_enable_bus = Some(hif_ipci_enable_bus);
    (*(bus_ops)).hif_disable_bus = Some(hif_ipci_disable_bus);
    (*(bus_ops)).hif_bus_configure = Some(hif_ipci_bus_configure);
    (*(bus_ops)).hif_get_config_item = Some(hif_dummy_get_config_item);
    (*(bus_ops)).hif_set_mailbox_swap = Some(hif_dummy_set_mailbox_swap);
    (*(bus_ops)).hif_claim_device = Some(hif_dummy_claim_device);
    (*(bus_ops)).hif_shutdown_device = Some(hif_ce_stop);
    (*(bus_ops)).hif_stop = Some(hif_ce_stop);
    (*(bus_ops)).hif_cancel_deferred_target_sleep = Some(hif_dummy_cancel_deferred_target_sleep);
    (*(bus_ops)).hif_irq_disable = Some(hif_dummy_irq_disable);
    (*(bus_ops)).hif_irq_enable = Some(hif_dummy_irq_enable);
    (*(bus_ops)).hif_dump_registers = Some(hif_ipci_dump_registers);
    (*(bus_ops)).hif_dump_target_memory = Some(hif_ce_dump_target_memory);
    (*(bus_ops)).hif_reg_read32 = Some(hif_dummy_bus_reg_read32);
    (*(bus_ops)).hif_reg_write32 = Some(hif_dummy_bus_reg_write32);
    (*(bus_ops)).hif_ipa_get_ce_resource = Some(hif_ce_ipa_get_ce_resource);
    (*(bus_ops)).hif_mask_interrupt_call = Some(hif_dummy_mask_interrupt_call);
    (*(bus_ops)).hif_enable_power_management = Some(hif_ipci_enable_power_management);
    (*(bus_ops)).hif_disable_power_management = Some(hif_ipci_disable_power_management);
    (*(bus_ops)).hif_grp_irq_configure = Some(hif_ipci_configure_grp_irq);
    (*(bus_ops)).hif_grp_irq_deconfigure = Some(hif_ipci_deconfigure_grp_irq);
    (*(bus_ops)).hif_display_stats = Some(hif_ipci_display_stats);
    (*(bus_ops)).hif_clear_stats = Some(hif_ipci_clear_stats);
    (*(bus_ops)).hif_addr_in_boundary = Some(hif_dummy_addr_in_boundary);
    (*(bus_ops)).hif_needs_bmi = Some(hif_ipci_needs_bmi);
    (*(bus_ops)).hif_config_irq_affinity = Some(hif_dummy_config_irq_affinity);
    (*(bus_ops)).hif_config_irq_by_ceid = Some(hif_dummy_config_irq_by_ceid);
    (*(bus_ops)).hif_config_irq_clear_cpu_affinity = Some(hif_ipci_config_irq_clear_cpu_affinity);
    (*(bus_ops)).hif_log_bus_info = Some(hif_dummy_log_bus_info);
    (*(bus_ops)).hif_enable_grp_irqs = Some(hif_ipci_enable_grp_irqs);
    (*(bus_ops)).hif_disable_grp_irqs = Some(hif_ipci_disable_grp_irqs);
    (*(bus_ops)).hif_set_grp_intr_affinity = Some(hif_ipci_set_grp_intr_affinity);
    (*(bus_ops)).hif_affinity_mgr_set_affinity = Some(hif_affinity_mgr_affine_irq);
    return (0 as u32);
}

// source line 107
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ipci_get_context_size() -> i32 {
    return (((29624u64)) as i32);
}

