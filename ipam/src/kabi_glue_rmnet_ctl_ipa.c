/* Auto-generated per-TU Layer-2 Kernel ABI C glue: ipam::rmnet_ctl_ipa */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/string.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/skbuff.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/include/linux/ipa.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/uapi/linux/msm_rmnet.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_i.h"

void __kabi_wrap_ipam_skb_queue_head_init(struct sk_buff_head * __kf_p0) {
    (skb_queue_head_init)(__kf_p0);
}

__u32 __kabi_wrap_ipam_skb_queue_len(const struct sk_buff_head * __kf_p0) {
    return (skb_queue_len)(__kf_p0);
}

/* TU rmnet_ctl_ipa | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
