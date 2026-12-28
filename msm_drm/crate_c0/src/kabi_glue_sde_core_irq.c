/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c0::sde_core_irq */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/irqdomain.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/irq.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/kthread.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_core_irq.h"

void * __kabi_wrap_msm_drm_c0_irq_data_get_irq_chip_data(struct irq_data * __kf_p0) {
    return (irq_data_get_irq_chip_data)(__kf_p0);
}

struct irq_domain * __kabi_wrap_msm_drm_c0_irq_domain_create_linear(struct fwnode_handle * __kf_p0, unsigned int __kf_p1, const struct irq_domain_ops * __kf_p2, void * __kf_p3) {
    return (irq_domain_create_linear)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_msm_drm_c0_irq_set_chip_and_handler(unsigned int __kf_p0, const struct irq_chip * __kf_p1, void (*__kf_p2)(struct irq_desc *)) {
    (irq_set_chip_and_handler)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU sde_core_irq | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
