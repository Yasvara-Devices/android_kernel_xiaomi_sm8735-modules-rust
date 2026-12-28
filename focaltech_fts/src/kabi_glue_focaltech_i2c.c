/* Auto-generated per-TU Layer-2 Kernel ABI C glue: focaltech_fts::focaltech_i2c */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/touch-drivers/focaltech_touch/focaltech_core.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pm_runtime.h"

void __kabi_wrap_focaltech_fts_spi_message_add_tail(struct spi_transfer * __kf_p0, struct spi_message * __kf_p1) {
    (spi_message_add_tail)(__kf_p0, __kf_p1);
}

void __kabi_wrap_focaltech_fts_spi_message_init(struct spi_message * __kf_p0) {
    (spi_message_init)(__kf_p0);
}

void __kabi_wrap_focaltech_fts_udelay(unsigned long __kf_p0) {
    (udelay)(__kf_p0);
}

/* TU focaltech_i2c | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
