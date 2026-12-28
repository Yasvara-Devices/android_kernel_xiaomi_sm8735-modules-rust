/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c6::pld_common */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/printk.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/err.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/string.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/list.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/slab.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/inc/cnss_utils.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/inc/icnss2.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/pld/src/pld_pcie.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/pld/src/pld_ipci.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/pld/src/pld_pcie_fw_sim.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/pld/src/pld_snoc_fw_sim.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/pld/src/pld_snoc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/pld/src/pld_sdio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/pld/src/pld_usb.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/inc/qwlan_version.h"

void * __kabi_wrap_qca_cld3_wcn7750_c6__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_const_test_bit(unsigned long __kf_p0, const volatile unsigned long * __kf_p1) {
    return (const_test_bit)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_devm_request_irq(struct device * __kf_p0, unsigned int __kf_p1, enum irqreturn (*__kf_p2)(int, void *), unsigned long __kf_p3, const char * __kf_p4, void * __kf_p5) {
    return (devm_request_irq)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_generic_test_bit(unsigned long __kf_p0, const volatile unsigned long * __kf_p1) {
    return (generic_test_bit)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_list_add_tail(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add_tail)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_list_del(struct list_head * __kf_p0) {
    (list_del)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_list_empty(const struct list_head * __kf_p0) {
    return (list_empty)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_list_is_head(const struct list_head * __kf_p0, const struct list_head * __kf_p1) {
    return (list_is_head)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_allow_l1(struct device * __kf_p0) {
    (pld_ipci_allow_l1)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_athdiag_read(struct device * __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2, uint32_t __kf_p3, uint8_t * __kf_p4) {
    return (pld_ipci_athdiag_read)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_athdiag_write(struct device * __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2, uint32_t __kf_p3, uint8_t * __kf_p4) {
    return (pld_ipci_athdiag_write)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_audio_is_direct_link_supported(struct device * __kf_p0) {
    return (pld_ipci_audio_is_direct_link_supported)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_audio_smmu_map(struct device * __kf_p0, phys_addr_t __kf_p1, dma_addr_t __kf_p2, size_t __kf_p3) {
    return (pld_ipci_audio_smmu_map)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_audio_smmu_unmap(struct device * __kf_p0, dma_addr_t __kf_p1, size_t __kf_p2) {
    (pld_ipci_audio_smmu_unmap)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_exit_power_save(struct device * __kf_p0) {
    return (pld_ipci_exit_power_save)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_force_assert_target(struct device * __kf_p0) {
    return (pld_ipci_force_assert_target)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_force_wake_release(struct device * __kf_p0) {
    return (pld_ipci_force_wake_release)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_force_wake_request(struct device * __kf_p0) {
    return (pld_ipci_force_wake_request)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_get_direct_link_sid(struct device * __kf_p0, uint16_t * __kf_p1) {
    return (pld_ipci_get_direct_link_sid)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_get_dump_inprogress(struct device * __kf_p0, uint8_t * __kf_p1) {
    return (pld_ipci_get_dump_inprogress)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_get_fw_lpass_shared_mem(struct device * __kf_p0, dma_addr_t * __kf_p1, size_t * __kf_p2) {
    return (pld_ipci_get_fw_lpass_shared_mem)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_get_msi_address(struct device * __kf_p0, uint32_t * __kf_p1, uint32_t * __kf_p2) {
    (pld_ipci_get_msi_address)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_get_msi_irq(struct device * __kf_p0, unsigned int __kf_p1) {
    return (pld_ipci_get_msi_irq)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_get_thermal_state(struct device * __kf_p0, unsigned long * __kf_p1, int __kf_p2) {
    return (pld_ipci_get_thermal_state)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_get_user_msi_assignment(struct device * __kf_p0, char * __kf_p1, int * __kf_p2, uint32_t * __kf_p3, uint32_t * __kf_p4) {
    return (pld_ipci_get_user_msi_assignment)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_idle_restart(struct device * __kf_p0) {
    return (pld_ipci_idle_restart)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_idle_shutdown(struct device * __kf_p0) {
    return (pld_ipci_idle_shutdown)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_is_audio_shared_iommu_group(struct device * __kf_p0) {
    return (pld_ipci_is_audio_shared_iommu_group)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_is_device_awake(struct device * __kf_p0) {
    return (pld_ipci_is_device_awake)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_is_direct_link_supported(struct device * __kf_p0) {
    return (pld_ipci_is_direct_link_supported)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_is_fw_down(struct device * __kf_p0) {
    return (pld_ipci_is_fw_down)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_is_pci_ep_awake(struct device * __kf_p0) {
    return (pld_ipci_is_pci_ep_awake)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_mhi_state(struct device * __kf_p0) {
    return (pld_ipci_mhi_state)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_power_off(struct device * __kf_p0) {
    return (pld_ipci_power_off)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_power_on(struct device * __kf_p0) {
    return (pld_ipci_power_on)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_prevent_l1(struct device * __kf_p0) {
    return (pld_ipci_prevent_l1)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_qmi_send(struct device * __kf_p0, int __kf_p1, void * __kf_p2, int __kf_p3, void * __kf_p4, int (*__kf_p5)(void *, void *, int)) {
    return (pld_ipci_qmi_send)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_register_qmi_ind(struct device * __kf_p0, void * __kf_p1, int (*__kf_p2)(void *, unsigned short, void *, int)) {
    return (pld_ipci_register_qmi_ind)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_request_bus_bandwidth(struct device * __kf_p0, int __kf_p1) {
    return (pld_ipci_request_bus_bandwidth)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_set_fw_log_mode(struct device * __kf_p0, u8 __kf_p1) {
    return (pld_ipci_set_fw_log_mode)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_smmu_get_domain(struct device * __kf_p0) {
    return (pld_ipci_smmu_get_domain)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_smmu_map(struct device * __kf_p0, phys_addr_t __kf_p1, uint32_t * __kf_p2, size_t __kf_p3) {
    return (pld_ipci_smmu_map)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_smmu_unmap(struct device * __kf_p0, uint32_t __kf_p1, size_t __kf_p2) {
    return (pld_ipci_smmu_unmap)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_thermal_register(struct device * __kf_p0, unsigned long __kf_p1, int __kf_p2) {
    return (pld_ipci_thermal_register)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_thermal_unregister(struct device * __kf_p0, int __kf_p1) {
    (pld_ipci_thermal_unregister)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pci_get_thermal_state(struct device * __kf_p0, unsigned long * __kf_p1, int __kf_p2) {
    return (pld_pci_get_thermal_state)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pci_thermal_register(struct device * __kf_p0, unsigned long __kf_p1, int __kf_p2) {
    return (pld_pci_thermal_register)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_pci_thermal_unregister(struct device * __kf_p0, int __kf_p1) {
    (pld_pci_thermal_unregister)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_allow_l1(struct device * __kf_p0) {
    (pld_pcie_allow_l1)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_athdiag_read(struct device * __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2, uint32_t __kf_p3, uint8_t * __kf_p4) {
    return (pld_pcie_athdiag_read)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_athdiag_write(struct device * __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2, uint32_t __kf_p3, uint8_t * __kf_p4) {
    return (pld_pcie_athdiag_write)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_audio_is_direct_link_supported(struct device * __kf_p0) {
    return (pld_pcie_audio_is_direct_link_supported)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_audio_smmu_map(struct device * __kf_p0, phys_addr_t __kf_p1, dma_addr_t __kf_p2, size_t __kf_p3) {
    return (pld_pcie_audio_smmu_map)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_audio_smmu_unmap(struct device * __kf_p0, dma_addr_t __kf_p1, size_t __kf_p2) {
    (pld_pcie_audio_smmu_unmap)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_auto_resume(struct device * __kf_p0) {
    return (pld_pcie_auto_resume)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_auto_suspend(struct device * __kf_p0) {
    return (pld_pcie_auto_suspend)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_collect_rddm(struct device * __kf_p0) {
    return (pld_pcie_collect_rddm)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_device_crashed(struct device * __kf_p0) {
    (pld_pcie_device_crashed)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_device_self_recovery(struct device * __kf_p0, enum pld_recovery_reason __kf_p1) {
    (pld_pcie_device_self_recovery)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_force_assert_target(struct device * __kf_p0) {
    return (pld_pcie_force_assert_target)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_force_wake_release(struct device * __kf_p0) {
    return (pld_pcie_force_wake_release)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_force_wake_request(struct device * __kf_p0) {
    return (pld_pcie_force_wake_request)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_force_wake_request_sync(struct device * __kf_p0, int __kf_p1) {
    return (pld_pcie_force_wake_request_sync)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_disable_irq(struct device * __kf_p0, unsigned int __kf_p1) {
    (pld_pcie_fw_sim_disable_irq)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_enable_irq(struct device * __kf_p0, unsigned int __kf_p1) {
    (pld_pcie_fw_sim_enable_irq)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_exit_power_save(struct device * __kf_p0) {
    return (pld_pcie_fw_sim_exit_power_save)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_free_irq(struct device * __kf_p0, unsigned int __kf_p1, void * __kf_p2) {
    return (pld_pcie_fw_sim_free_irq)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_get_irq(struct device * __kf_p0, int __kf_p1) {
    return (pld_pcie_fw_sim_get_irq)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_get_msi_address(struct device * __kf_p0, uint32_t * __kf_p1, uint32_t * __kf_p2) {
    (pld_pcie_fw_sim_get_msi_address)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_get_msi_irq(struct device * __kf_p0, unsigned int __kf_p1) {
    return (pld_pcie_fw_sim_get_msi_irq)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_get_platform_cap(struct device * __kf_p0, struct pld_platform_cap * __kf_p1) {
    return (pld_pcie_fw_sim_get_platform_cap)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_get_soc_info(struct device * __kf_p0, struct pld_soc_info * __kf_p1) {
    return (pld_pcie_fw_sim_get_soc_info)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_get_thermal_state(struct device * __kf_p0, unsigned long * __kf_p1, int __kf_p2) {
    return (pld_pcie_fw_sim_get_thermal_state)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_get_user_msi_assignment(struct device * __kf_p0, char * __kf_p1, int * __kf_p2, uint32_t * __kf_p3, uint32_t * __kf_p4) {
    return (pld_pcie_fw_sim_get_user_msi_assignment)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_idle_restart(struct device * __kf_p0) {
    return (pld_pcie_fw_sim_idle_restart)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_idle_shutdown(struct device * __kf_p0) {
    return (pld_pcie_fw_sim_idle_shutdown)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_read_config_word(struct device * __kf_p0, int __kf_p1, uint16_t * __kf_p2) {
    return (pld_pcie_fw_sim_read_config_word)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_register_driver(void) {
    return (pld_pcie_fw_sim_register_driver)();
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_request_irq(struct device * __kf_p0, int __kf_p1, enum irqreturn (*__kf_p2)(int, void *), unsigned long __kf_p3, const char * __kf_p4, void * __kf_p5) {
    return (pld_pcie_fw_sim_request_irq)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_thermal_register(struct device * __kf_p0, unsigned long __kf_p1, int __kf_p2) {
    return (pld_pcie_fw_sim_thermal_register)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_thermal_unregister(struct device * __kf_p0, int __kf_p1) {
    (pld_pcie_fw_sim_thermal_unregister)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_unregister_driver(void) {
    (pld_pcie_fw_sim_unregister_driver)();
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_wlan_disable(struct device * __kf_p0, enum pld_driver_mode __kf_p1) {
    return (pld_pcie_fw_sim_wlan_disable)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_wlan_enable(struct device * __kf_p0, struct pld_wlan_enable_cfg * __kf_p1, enum pld_driver_mode __kf_p2, const char * __kf_p3) {
    return (pld_pcie_fw_sim_wlan_enable)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_get_ce_id(struct device * __kf_p0, int __kf_p1) {
    return (pld_pcie_get_ce_id)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_get_direct_link_sid(struct device * __kf_p0, uint16_t * __kf_p1) {
    return (pld_pcie_get_direct_link_sid)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_get_dump_inprogress(struct device * __kf_p0, uint8_t * __kf_p1) {
    return (pld_pcie_get_dump_inprogress)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_get_fw_files_for_target(struct device * __kf_p0, struct pld_fw_files * __kf_p1, u32 __kf_p2, u32 __kf_p3) {
    return (pld_pcie_get_fw_files_for_target)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_get_fw_lpass_shared_mem(struct device * __kf_p0, dma_addr_t * __kf_p1, size_t * __kf_p2) {
    return (pld_pcie_get_fw_lpass_shared_mem)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_get_fw_ptr(struct device * __kf_p0) {
    return (pld_pcie_get_fw_ptr)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_get_msi_address(struct device * __kf_p0, uint32_t * __kf_p1, uint32_t * __kf_p2) {
    (pld_pcie_get_msi_address)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_get_msi_irq(struct device * __kf_p0, unsigned int __kf_p1) {
    return (pld_pcie_get_msi_irq)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_get_pci_slot(struct device * __kf_p0) {
    return (pld_pcie_get_pci_slot)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_get_platform_cap(struct device * __kf_p0, struct pld_platform_cap * __kf_p1) {
    return (pld_pcie_get_platform_cap)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_get_reg_dump(struct device * __kf_p0, uint8_t * __kf_p1, uint32_t __kf_p2) {
    return (pld_pcie_get_reg_dump)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_get_sha_hash(struct device * __kf_p0, const u8 * __kf_p1, u32 __kf_p2, u8 * __kf_p3, u8 * __kf_p4) {
    return (pld_pcie_get_sha_hash)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_get_soc_info(struct device * __kf_p0, struct pld_soc_info * __kf_p1) {
    return (pld_pcie_get_soc_info)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_get_user_msi_assignment(struct device * __kf_p0, char * __kf_p1, int * __kf_p2, uint32_t * __kf_p3, uint32_t * __kf_p4) {
    return (pld_pcie_get_user_msi_assignment)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void * __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_get_virt_ramdump_mem(struct device * __kf_p0, unsigned long * __kf_p1) {
    return (pld_pcie_get_virt_ramdump_mem)(__kf_p0, __kf_p1);
}

struct kobject * __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_get_wifi_kobj(struct device * __kf_p0) {
    return (pld_pcie_get_wifi_kobj)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_idle_restart(struct device * __kf_p0) {
    return (pld_pcie_idle_restart)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_idle_shutdown(struct device * __kf_p0) {
    return (pld_pcie_idle_shutdown)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_intr_notify_q6(struct device * __kf_p0) {
    (pld_pcie_intr_notify_q6)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_is_audio_shared_iommu_group(struct device * __kf_p0) {
    return (pld_pcie_is_audio_shared_iommu_group)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_is_device_awake(struct device * __kf_p0) {
    return (pld_pcie_is_device_awake)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_is_direct_link_supported(struct device * __kf_p0) {
    return (pld_pcie_is_direct_link_supported)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_is_drv_connected(struct device * __kf_p0) {
    return (pld_pcie_is_drv_connected)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_is_fw_down(struct device * __kf_p0) {
    return (pld_pcie_is_fw_down)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_is_ipa_shared_smmu_enable(struct device * __kf_p0) {
    return (pld_pcie_is_ipa_shared_smmu_enable)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_is_one_msi(struct device * __kf_p0) {
    return (pld_pcie_is_one_msi)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_link_down(struct device * __kf_p0) {
    (pld_pcie_link_down)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_lock_reg_window(struct device * __kf_p0, unsigned long * __kf_p1) {
    (pld_pcie_lock_reg_window)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_platform_driver_support(void) {
    return (pld_pcie_platform_driver_support)();
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_prevent_l1(struct device * __kf_p0) {
    return (pld_pcie_prevent_l1)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_qmi_send(struct device * __kf_p0, int __kf_p1, void * __kf_p2, int __kf_p3, void * __kf_p4, int (*__kf_p5)(void *, void *, int)) {
    return (pld_pcie_qmi_send)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_qmi_send_get(struct device * __kf_p0) {
    return (pld_pcie_qmi_send_get)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_qmi_send_put(struct device * __kf_p0) {
    return (pld_pcie_qmi_send_put)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_register_driver(void) {
    return (pld_pcie_register_driver)();
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_register_qmi_ind(struct device * __kf_p0, void * __kf_p1, int (*__kf_p2)(void *, unsigned short, void *, int)) {
    return (pld_pcie_register_qmi_ind)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_release_virt_ramdump_mem(void * __kf_p0) {
    (pld_pcie_release_virt_ramdump_mem)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_remove_pm_qos(struct device * __kf_p0) {
    (pld_pcie_remove_pm_qos)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_request_bus_bandwidth(struct device * __kf_p0, int __kf_p1) {
    return (pld_pcie_request_bus_bandwidth)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_request_pm_qos(struct device * __kf_p0, u32 __kf_p1) {
    (pld_pcie_request_pm_qos)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_reset_tsf_sync_period(struct device * __kf_p0) {
    (pld_pcie_reset_tsf_sync_period)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_schedule_recovery_work(struct device * __kf_p0, enum pld_recovery_reason __kf_p1) {
    (pld_pcie_schedule_recovery_work)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_set_fw_log_mode(struct device * __kf_p0, u8 __kf_p1) {
    return (pld_pcie_set_fw_log_mode)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_set_gen_speed(struct device * __kf_p0, u8 __kf_p1) {
    return (pld_pcie_set_gen_speed)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_set_tsf_sync_period(struct device * __kf_p0, u32 __kf_p1) {
    (pld_pcie_set_tsf_sync_period)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_set_wfc_mode(struct device * __kf_p0, enum pld_wfc_mode __kf_p1) {
    return (pld_pcie_set_wfc_mode)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_smmu_get_domain(struct device * __kf_p0) {
    return (pld_pcie_smmu_get_domain)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_smmu_map(struct device * __kf_p0, phys_addr_t __kf_p1, uint32_t * __kf_p2, size_t __kf_p3) {
    return (pld_pcie_smmu_map)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_smmu_unmap(struct device * __kf_p0, uint32_t __kf_p1, size_t __kf_p2) {
    return (pld_pcie_smmu_unmap)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_unlock_reg_window(struct device * __kf_p0, unsigned long * __kf_p1) {
    (pld_pcie_unlock_reg_window)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_unregister_driver(void) {
    (pld_pcie_unregister_driver)();
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_wlan_disable(struct device * __kf_p0, enum pld_driver_mode __kf_p1) {
    return (pld_pcie_wlan_disable)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_wlan_enable(struct device * __kf_p0, struct pld_wlan_enable_cfg * __kf_p1, enum pld_driver_mode __kf_p2, const char * __kf_p3) {
    return (pld_pcie_wlan_enable)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_wlan_hw_enable(void) {
    return (pld_pcie_wlan_hw_enable)();
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_wlan_pm_control(struct device * __kf_p0, bool __kf_p1) {
    return (pld_pcie_wlan_pm_control)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_sdio_device_crashed(struct device * __kf_p0) {
    (pld_sdio_device_crashed)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_sdio_device_self_recovery(struct device * __kf_p0) {
    (pld_sdio_device_self_recovery)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_sdio_get_fw_files_for_target(struct pld_fw_files * __kf_p0, u32 __kf_p1, u32 __kf_p2) {
    return (pld_sdio_get_fw_files_for_target)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_qca_cld3_wcn7750_c6_pld_sdio_get_virt_ramdump_mem(struct device * __kf_p0, unsigned long * __kf_p1) {
    return (pld_sdio_get_virt_ramdump_mem)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_pld_sdio_is_fw_dump_skipped(void) {
    return (pld_sdio_is_fw_dump_skipped)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_pld_sdio_platform_driver_support(void) {
    return (pld_sdio_platform_driver_support)();
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_sdio_register_driver(void) {
    return (pld_sdio_register_driver)();
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_sdio_release_virt_ramdump_mem(void * __kf_p0) {
    (pld_sdio_release_virt_ramdump_mem)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_sdio_unregister_driver(void) {
    (pld_sdio_unregister_driver)();
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_sdio_wlan_enable(struct device * __kf_p0, struct pld_wlan_enable_cfg * __kf_p1, enum pld_driver_mode __kf_p2, const char * __kf_p3) {
    return (pld_sdio_wlan_enable)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_athdiag_read(struct device * __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2, uint32_t __kf_p3, uint8_t * __kf_p4) {
    return (pld_snoc_athdiag_read)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_athdiag_write(struct device * __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2, uint32_t __kf_p3, uint8_t * __kf_p4) {
    return (pld_snoc_athdiag_write)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_ce_free_irq(struct device * __kf_p0, unsigned int __kf_p1, void * __kf_p2) {
    return (pld_snoc_ce_free_irq)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_ce_request_irq(struct device * __kf_p0, unsigned int __kf_p1, enum irqreturn (*__kf_p2)(int, void *), unsigned long __kf_p3, const char * __kf_p4, void * __kf_p5) {
    return (pld_snoc_ce_request_irq)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_disable_irq(struct device * __kf_p0, unsigned int __kf_p1) {
    (pld_snoc_disable_irq)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_enable_irq(struct device * __kf_p0, unsigned int __kf_p1) {
    (pld_snoc_enable_irq)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_force_assert_target(struct device * __kf_p0) {
    return (pld_snoc_force_assert_target)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_fw_sim_ce_free_irq(struct device * __kf_p0, unsigned int __kf_p1, void * __kf_p2) {
    return (pld_snoc_fw_sim_ce_free_irq)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_fw_sim_ce_request_irq(struct device * __kf_p0, unsigned int __kf_p1, enum irqreturn (*__kf_p2)(int, void *), unsigned long __kf_p3, const char * __kf_p4, void * __kf_p5) {
    return (pld_snoc_fw_sim_ce_request_irq)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_fw_sim_disable_irq(struct device * __kf_p0, unsigned int __kf_p1) {
    (pld_snoc_fw_sim_disable_irq)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_fw_sim_enable_irq(struct device * __kf_p0, unsigned int __kf_p1) {
    (pld_snoc_fw_sim_enable_irq)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_fw_sim_get_ce_id(struct device * __kf_p0, int __kf_p1) {
    return (pld_snoc_fw_sim_get_ce_id)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_fw_sim_get_irq(struct device * __kf_p0, int __kf_p1) {
    return (pld_snoc_fw_sim_get_irq)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_fw_sim_get_soc_info(struct device * __kf_p0, struct pld_soc_info * __kf_p1) {
    return (pld_snoc_fw_sim_get_soc_info)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_fw_sim_idle_restart(struct device * __kf_p0) {
    return (pld_snoc_fw_sim_idle_restart)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_fw_sim_idle_shutdown(struct device * __kf_p0) {
    return (pld_snoc_fw_sim_idle_shutdown)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_fw_sim_is_fw_down(struct device * __kf_p0) {
    return (pld_snoc_fw_sim_is_fw_down)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_fw_sim_register_driver(void) {
    return (pld_snoc_fw_sim_register_driver)();
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_fw_sim_unregister_driver(void) {
    (pld_snoc_fw_sim_unregister_driver)();
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_fw_sim_wlan_disable(struct device * __kf_p0, enum pld_driver_mode __kf_p1) {
    return (pld_snoc_fw_sim_wlan_disable)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_fw_sim_wlan_enable(struct device * __kf_p0, struct pld_wlan_enable_cfg * __kf_p1, enum pld_driver_mode __kf_p2, const char * __kf_p3) {
    return (pld_snoc_fw_sim_wlan_enable)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_get_ce_id(struct device * __kf_p0, int __kf_p1) {
    return (pld_snoc_get_ce_id)(__kf_p0, __kf_p1);
}

unsigned long __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_get_device_config(void) {
    return (pld_snoc_get_device_config)();
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_get_irq(struct device * __kf_p0, int __kf_p1) {
    return (pld_snoc_get_irq)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_get_soc_info(struct device * __kf_p0, struct pld_soc_info * __kf_p1) {
    return (pld_snoc_get_soc_info)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_idle_restart(struct device * __kf_p0) {
    return (pld_snoc_idle_restart)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_idle_shutdown(struct device * __kf_p0) {
    return (pld_snoc_idle_shutdown)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_is_fw_down(struct device * __kf_p0) {
    return (pld_snoc_is_fw_down)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_is_fw_rejuvenate(void) {
    return (pld_snoc_is_fw_rejuvenate)();
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_is_pdr(void) {
    return (pld_snoc_is_pdr)();
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_is_qmi_disable(struct device * __kf_p0) {
    return (pld_snoc_is_qmi_disable)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_power_off(struct device * __kf_p0) {
    return (pld_snoc_power_off)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_power_on(struct device * __kf_p0) {
    return (pld_snoc_power_on)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_register_driver(void) {
    return (pld_snoc_register_driver)();
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_set_fw_log_mode(struct device * __kf_p0, u8 __kf_p1) {
    return (pld_snoc_set_fw_log_mode)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_smmu_get_domain(struct device * __kf_p0) {
    return (pld_snoc_smmu_get_domain)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_smmu_map(struct device * __kf_p0, phys_addr_t __kf_p1, uint32_t * __kf_p2, size_t __kf_p3) {
    return (pld_snoc_smmu_map)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_smmu_unmap(struct device * __kf_p0, uint32_t __kf_p1, size_t __kf_p2) {
    return (pld_snoc_smmu_unmap)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned int __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_socinfo_get_serial_number(struct device * __kf_p0) {
    return (pld_snoc_socinfo_get_serial_number)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_unregister_driver(void) {
    (pld_snoc_unregister_driver)();
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_wlan_disable(struct device * __kf_p0, enum pld_driver_mode __kf_p1) {
    return (pld_snoc_wlan_disable)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_wlan_enable(struct device * __kf_p0, struct pld_wlan_enable_cfg * __kf_p1, enum pld_driver_mode __kf_p2, const char * __kf_p3) {
    return (pld_snoc_wlan_enable)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_usb_athdiag_read(struct device * __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2, uint32_t __kf_p3, uint8_t * __kf_p4) {
    return (pld_usb_athdiag_read)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_usb_athdiag_write(struct device * __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2, uint32_t __kf_p3, uint8_t * __kf_p4) {
    return (pld_usb_athdiag_write)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_usb_get_fw_files_for_target(struct pld_fw_files * __kf_p0, u32 __kf_p1, u32 __kf_p2) {
    return (pld_usb_get_fw_files_for_target)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_usb_is_fw_down(struct device * __kf_p0) {
    return (pld_usb_is_fw_down)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_usb_register_driver(void) {
    return (pld_usb_register_driver)();
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pld_usb_unregister_driver(void) {
    (pld_usb_unregister_driver)();
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pld_usb_wlan_enable(struct device * __kf_p0, struct pld_wlan_enable_cfg * __kf_p1, enum pld_driver_mode __kf_p2, const char * __kf_p3) {
    return (pld_usb_wlan_enable)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_request_irq(unsigned int __kf_p0, enum irqreturn (*__kf_p1)(int, void *), unsigned long __kf_p2, const char * __kf_p3, void * __kf_p4) {
    return (request_irq)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_spin_unlock_irqrestore(spinlock_t * __kf_p0, unsigned long __kf_p1) {
    (spin_unlock_irqrestore)(__kf_p0, __kf_p1);
}

raw_spinlock_t * __kabi_wrap_qca_cld3_wcn7750_c6_spinlock_check(spinlock_t * __kf_p0) {
    return (spinlock_check)(__kf_p0);
}

/* TU pld_common | 201 static-inline wrappers | 0 asm helpers | tracepoints=false */
