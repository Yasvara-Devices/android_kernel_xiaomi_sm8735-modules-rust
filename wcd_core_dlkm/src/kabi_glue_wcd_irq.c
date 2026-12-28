/* Auto-generated per-TU Layer-2 Kernel ABI C glue: wcd_core_dlkm::wcd_irq */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/kernel.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/irq.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_irq.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/regmap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/include/asoc/wcd-irq.h"

unsigned int __kabi_wrap_wcd_core_dlkm_irq_create_mapping(struct irq_domain * __kf_p0, irq_hw_number_t __kf_p1) {
    return (irq_create_mapping)(__kf_p0, __kf_p1);
}

struct irq_domain * __kabi_wrap_wcd_core_dlkm_irq_domain_create_linear(struct fwnode_handle * __kf_p0, unsigned int __kf_p1, const struct irq_domain_ops * __kf_p2, void * __kf_p3) {
    return (irq_domain_create_linear)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

unsigned int __kabi_wrap_wcd_core_dlkm_irq_find_mapping(struct irq_domain * __kf_p0, irq_hw_number_t __kf_p1) {
    return (irq_find_mapping)(__kf_p0, __kf_p1);
}

void __kabi_wrap_wcd_core_dlkm_irq_set_chip_and_handler(unsigned int __kf_p0, const struct irq_chip * __kf_p1, void (*__kf_p2)(struct irq_desc *)) {
    (irq_set_chip_and_handler)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_wcd_core_dlkm_irq_set_lockdep_class(unsigned int __kf_p0, struct lock_class_key * __kf_p1, struct lock_class_key * __kf_p2) {
    (irq_set_lockdep_class)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_wcd_core_dlkm_irq_set_nested_thread(unsigned int __kf_p0, bool __kf_p1) {
    (irq_set_nested_thread)(__kf_p0, __kf_p1);
}

void __kabi_wrap_wcd_core_dlkm_irq_set_noprobe(unsigned int __kf_p0) {
    (irq_set_noprobe)(__kf_p0);
}

/* TU wcd_irq | 7 static-inline wrappers | 0 asm helpers | tracepoints=false */
