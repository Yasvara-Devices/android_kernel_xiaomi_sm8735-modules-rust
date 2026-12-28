/* Auto-generated per-TU Layer-2 Kernel ABI C glue: wcd_core_dlkm::wcd9xxx_core_init */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/include/asoc/msm-cdc-pinctrl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/include/asoc/wcd9xxx-irq.h"

void __kabi_wrap_wcd_core_dlkm_wcd9xxx_exit(void) {
    (wcd9xxx_exit)();
}

int __kabi_wrap_wcd_core_dlkm_wcd9xxx_init(void) {
    return (wcd9xxx_init)();
}

/* TU wcd9xxx_core_init | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
