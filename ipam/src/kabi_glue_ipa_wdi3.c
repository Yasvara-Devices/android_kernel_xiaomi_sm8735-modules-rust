/* Auto-generated per-TU Layer-2 Kernel ABI C glue: ipam::ipa_wdi3 */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/include/linux/ipa_wdi3.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_common_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_pm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_i.h"

void __kabi_wrap_ipam_atomic_sub(int __kf_p0, atomic_t * __kf_p1) {
    (atomic_sub)(__kf_p0, __kf_p1);
}

void __kabi_wrap_ipam_t47_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

/* TU ipa_wdi3 | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
