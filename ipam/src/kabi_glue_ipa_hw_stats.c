/* Auto-generated per-TU Layer-2 Kernel ABI C glue: ipam::ipa_hw_stats */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/vmalloc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_i.h"

void __kabi_wrap_ipam_ipahal_destroy_stats_init_pyld(struct ipahal_stats_init_pyld * __kf_p0) {
    (ipahal_destroy_stats_init_pyld)(__kf_p0);
}

dma_addr_t __kabi_wrap_ipam_t23_dma_map_single_attrs(struct device * __kf_p0, void * __kf_p1, size_t __kf_p2, enum dma_data_direction __kf_p3, unsigned long __kf_p4) {
    return (dma_map_single_attrs)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

/* TU ipa_hw_stats | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
