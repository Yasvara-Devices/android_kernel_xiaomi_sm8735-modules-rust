/* Auto-generated per-TU Layer-2 Kernel ABI C glue: ipam::ipa_hdr */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_i.h"

int __kabi_wrap_ipam_list_empty(const struct list_head * __kf_p0) {
    return (list_empty)(__kf_p0);
}

void __kabi_wrap_ipam_list_move(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_move)(__kf_p0, __kf_p1);
}

/* TU ipa_hdr | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
