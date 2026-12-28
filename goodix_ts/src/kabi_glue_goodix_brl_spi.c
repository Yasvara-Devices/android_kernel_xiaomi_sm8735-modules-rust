/* Auto-generated per-TU Layer-2 Kernel ABI C glue: goodix_ts::goodix_brl_spi */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/kernel.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/spi/spi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/touch-drivers/goodix_berlin_driver/goodix_ts_core.h"

void __kabi_wrap_goodix_ts_spi_message_add_tail(struct spi_transfer * __kf_p0, struct spi_message * __kf_p1) {
    (spi_message_add_tail)(__kf_p0, __kf_p1);
}

void __kabi_wrap_goodix_ts_spi_message_init(struct spi_message * __kf_p0) {
    (spi_message_init)(__kf_p0);
}

void __kabi_wrap_goodix_ts_spi_unregister_driver(struct spi_driver * __kf_p0) {
    (spi_unregister_driver)(__kf_p0);
}

/* TU goodix_brl_spi | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
