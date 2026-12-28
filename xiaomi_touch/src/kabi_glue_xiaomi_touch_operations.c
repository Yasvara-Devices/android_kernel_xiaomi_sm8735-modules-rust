/* Auto-generated per-TU Layer-2 Kernel ABI C glue: xiaomi_touch::xiaomi_touch_operations */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/miscdevice.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/poll.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/dma-mapping.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/touch-drivers/xiaomi/xiaomi_touch.h"

void __kabi_wrap_xiaomi_touch_list_add_tail_rcu(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add_tail_rcu)(__kf_p0, __kf_p1);
}

void __kabi_wrap_xiaomi_touch_list_del_rcu(struct list_head * __kf_p0) {
    (list_del_rcu)(__kf_p0);
}

void __kabi_wrap_xiaomi_touch_poll_wait(struct file * __kf_p0, wait_queue_head_t * __kf_p1, poll_table * __kf_p2) {
    (poll_wait)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU xiaomi_touch_operations | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
