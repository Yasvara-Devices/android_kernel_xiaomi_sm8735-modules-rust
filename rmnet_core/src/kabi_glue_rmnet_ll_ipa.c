/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_core::rmnet_ll_ipa */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/netdevice.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/include/linux/ipa.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_ll.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_ll_core.h"

void __kabi_wrap_rmnet_core___skb_queue_head(struct sk_buff_head * __kf_p0, struct sk_buff * __kf_p1) {
    (__skb_queue_head)(__kf_p0, __kf_p1);
}

int __kabi_wrap_rmnet_core_skb_queue_empty(const struct sk_buff_head * __kf_p0) {
    return (skb_queue_empty)(__kf_p0);
}

__u32 __kabi_wrap_rmnet_core_skb_queue_len(const struct sk_buff_head * __kf_p0) {
    return (skb_queue_len)(__kf_p0);
}

void __kabi_wrap_rmnet_core_skb_record_rx_queue(struct sk_buff * __kf_p0, u16 __kf_p1) {
    (skb_record_rx_queue)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_core_tasklet_schedule(struct tasklet_struct * __kf_p0) {
    (tasklet_schedule)(__kf_p0);
}

/* TU rmnet_ll_ipa | 5 static-inline wrappers | 0 asm helpers | tracepoints=false */
