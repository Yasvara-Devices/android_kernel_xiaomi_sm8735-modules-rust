/* Auto-generated per-TU Layer-2 Kernel ABI C glue: ipam::ipa_intf */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/fs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_i.h"

struct task_struct * __kabi_wrap_ipam_get_current(void) {
    return (get_current)();
}

int __kabi_wrap_ipam_signal_pending(struct task_struct * __kf_p0) {
    return (signal_pending)(__kf_p0);
}

/* TU ipa_intf | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
