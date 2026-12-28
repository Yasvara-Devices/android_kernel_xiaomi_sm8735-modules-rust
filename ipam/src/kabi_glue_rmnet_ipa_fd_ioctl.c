/* Auto-generated per-TU Layer-2 Kernel ABI C glue: ipam::rmnet_ipa_fd_ioctl */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/init.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/cdev.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/compat.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/include/uapi/linux/rmnet_ipa_fd_ioctl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_qmi_service.h"

int __kabi_wrap_ipam_ipa_mpm_notify_wan_state(struct wan_ioctl_notify_wan_state * __kf_p0) {
    return (ipa_mpm_notify_wan_state)(__kf_p0);
}

/* TU rmnet_ipa_fd_ioctl | 1 static-inline wrappers | 0 asm helpers | tracepoints=false */
