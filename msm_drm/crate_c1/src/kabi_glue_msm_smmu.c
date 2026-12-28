/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c1::msm_smmu */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_platform.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pm_runtime.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/qcom-dma-mapping.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/msm_dma_iommu_mapping.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/qcom-iommu-util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_drv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_gem.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_mmu.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde_dbg.h"

void __kabi_wrap_msm_drm_c1_dma_set_max_seg_size(struct device * __kf_p0, unsigned int __kf_p1) {
    (dma_set_max_seg_size)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_drm_c1_dma_set_seg_boundary(struct device * __kf_p0, unsigned long __kf_p1) {
    (dma_set_seg_boundary)(__kf_p0, __kf_p1);
}

const struct dma_map_ops * __kabi_wrap_msm_drm_c1_get_dma_ops(struct device * __kf_p0) {
    return (get_dma_ops)(__kf_p0);
}

void __kabi_wrap_msm_drm_c1_msm_mmu_init(struct msm_mmu * __kf_p0, struct device * __kf_p1, const struct msm_mmu_funcs * __kf_p2) {
    (msm_mmu_init)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_msm_drm_c1_set_dma_ops(struct device * __kf_p0, const struct dma_map_ops * __kf_p1) {
    (set_dma_ops)(__kf_p0, __kf_p1);
}

void __kabi_asm_msm_drm_c1_msm_smmu_26(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm_smmu.c\"; .popsection; .long 14472b - .; .short 227; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU msm_smmu | 5 static-inline wrappers | 1 asm helpers | tracepoints=false */
