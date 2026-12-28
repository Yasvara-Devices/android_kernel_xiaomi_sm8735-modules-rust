/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_video::msm_vidc_probe */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/workqueue.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/io.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_platform.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/component.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/interrupt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/iommu.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/soc/qcom/msm_mmrm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_driver.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/platform/common/inc/msm_vidc_platform.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_fence.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/venus_hfi.h"

int __kabi_wrap_msm_video___devm_add_action_or_reset(struct device * __kf_p0, void (*__kf_p1)(void *), void * __kf_p2, const char * __kf_p3) {
    return (__devm_add_action_or_reset)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void * __kabi_wrap_msm_video_dev_get_drvdata(const struct device * __kf_p0) {
    return (dev_get_drvdata)(__kf_p0);
}

void __kabi_wrap_msm_video_dev_set_drvdata(struct device * __kf_p0, void * __kf_p1) {
    (dev_set_drvdata)(__kf_p0, __kf_p1);
}

int __kabi_wrap_msm_video_dma_set_mask_and_coherent(struct device * __kf_p0, u64 __kf_p1) {
    return (dma_set_mask_and_coherent)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_video_dma_set_max_seg_size(struct device * __kf_p0, unsigned int __kf_p1) {
    (dma_set_max_seg_size)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_video_dma_set_seg_boundary(struct device * __kf_p0, unsigned long __kf_p1) {
    (dma_set_seg_boundary)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_video_is_mmrm_supported(struct msm_vidc_core * __kf_p0) {
    return (is_mmrm_supported)(__kf_p0);
}

const char * __kabi_wrap_msm_video_of_node_full_name(const struct device_node * __kf_p0) {
    return (of_node_full_name)(__kf_p0);
}

struct device_node * __kabi_wrap_msm_video_of_node_get(struct device_node * __kf_p0) {
    return (of_node_get)(__kf_p0);
}

void __kabi_wrap_msm_video_of_node_put(struct device_node * __kf_p0) {
    (of_node_put)(__kf_p0);
}

int __kabi_wrap_msm_video_video_register_device(struct video_device * __kf_p0, enum vfl_devnode_type __kf_p1, int __kf_p2) {
    return (video_register_device)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_msm_video_video_set_drvdata(struct video_device * __kf_p0, void * __kf_p1) {
    (video_set_drvdata)(__kf_p0, __kf_p1);
}

void __kabi_asm_msm_video_msm_vidc_probe_5(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm_video/../msm_video/driver/vidc/src/msm_vidc_probe.c\"; .popsection; .long 14472b - .; .short 742; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_video_msm_vidc_probe_6(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm_video/../msm_video/driver/vidc/src/msm_vidc_probe.c\"; .popsection; .long 14472b - .; .short 909; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU msm_vidc_probe | 12 static-inline wrappers | 2 asm helpers | tracepoints=false */
