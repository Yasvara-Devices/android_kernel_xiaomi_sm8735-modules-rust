/* Auto-generated per-TU Layer-2 Kernel ABI C glue: goodix_ts::goodix_ts_gesture */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/spinlock.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/input.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/platform_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/input/mt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/touch-drivers/goodix_berlin_driver/goodix_ts_core.h"

int __kabi_wrap_goodix_ts_disable_irq_wake(unsigned int __kf_p0) {
    return (disable_irq_wake)(__kf_p0);
}

int __kabi_wrap_goodix_ts_enable_irq_wake(unsigned int __kf_p0) {
    return (enable_irq_wake)(__kf_p0);
}

/* TU goodix_ts_gesture | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
