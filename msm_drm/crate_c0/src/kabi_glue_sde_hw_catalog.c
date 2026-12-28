/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c0::sde_hw_catalog */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/nvmem-consumer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/slab.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_address.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/platform_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/soc/qcom/llcc-qcom.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pm_qos.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/soc/qcom/of_common.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_hw_mdss.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_hw_catalog.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_hw_catalog_format.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_kms.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_connector.h"

void * __kabi_wrap_msm_drm_c0__kvmalloc_array_node_noprof(size_t __kf_p0, size_t __kf_p1, gfp_t __kf_p2, int __kf_p3, kmalloc_token_t __kf_p4) {
    return (_kvmalloc_array_node_noprof)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

bool __kabi_wrap_msm_drm_c0_cpu_possible(unsigned int __kf_p0) {
    return (cpu_possible)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_cpumask_clear_cpu(int __kf_p0, struct cpumask * __kf_p1) {
    (cpumask_clear_cpu)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_drm_c0_cpumask_test_cpu(int __kf_p0, const struct cpumask * __kf_p1) {
    return (cpumask_test_cpu)(__kf_p0, __kf_p1);
}

unsigned int __kabi_wrap_msm_drm_c0_cpumask_weight(const struct cpumask * __kf_p0) {
    return (cpumask_weight)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_is_cac_supported(struct sde_mdss_cfg * __kf_p0) {
    return (is_cac_supported)(__kf_p0);
}

int __kabi_wrap_msm_drm_c0_of_property_read_u32_array(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2, size_t __kf_p3) {
    return (of_property_read_u32_array)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_msm_drm_c0_sde_hw_catalog_irq_offset_list_delete(struct list_head * __kf_p0) {
    (sde_hw_catalog_irq_offset_list_delete)(__kf_p0);
}

struct sde_intr_irq_offsets * __kabi_wrap_msm_drm_c0_sde_hw_intr_list_lookup(struct sde_mdss_cfg * __kf_p0, enum sde_intr_hwblk_type __kf_p1, u32 __kf_p2) {
    return (sde_hw_intr_list_lookup)(__kf_p0, __kf_p1, __kf_p2);
}

u32 __kabi_wrap_msm_drm_c0_sde_kms_get_hw_version(struct drm_device * __kf_p0) {
    return (sde_kms_get_hw_version)(__kf_p0);
}

/* TU sde_hw_catalog | 10 static-inline wrappers | 0 asm helpers | tracepoints=false */
