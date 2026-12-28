/* Auto-generated per-TU Layer-2 Kernel ABI C glue: ipam::ipa_odl */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_odl.h"

int __kabi_wrap_ipam_ipa3_mpm_enable_adpl_over_odl(bool __kf_p0) {
    return (ipa3_mpm_enable_adpl_over_odl)(__kf_p0);
}

void __kabi_wrap_ipam_poll_wait(struct file * __kf_p0, wait_queue_head_t * __kf_p1, poll_table * __kf_p2) {
    (poll_wait)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU ipa_odl | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
