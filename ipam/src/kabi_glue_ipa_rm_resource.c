/* Auto-generated per-TU Layer-2 Kernel ABI C glue: ipam::ipa_rm_resource */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/slab.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_rm_resource.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_rm_i.h"

void __kabi_wrap_ipam_list_add(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add)(__kf_p0, __kf_p1);
}

void __kabi_wrap_ipam_list_del(struct list_head * __kf_p0) {
    (list_del)(__kf_p0);
}

int __kabi_wrap_ipam_list_is_head(const struct list_head * __kf_p0, const struct list_head * __kf_p1) {
    return (list_is_head)(__kf_p0, __kf_p1);
}

void __kabi_wrap_ipam_reinit_completion(struct completion * __kf_p0) {
    (reinit_completion)(__kf_p0);
}

void __kabi_wrap_ipam_t3_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

/* TU ipa_rm_resource | 5 static-inline wrappers | 0 asm helpers | tracepoints=false */
