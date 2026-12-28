/* Auto-generated per-TU Layer-2 Kernel ABI C glue: frpc_adsprpc::fastrpc_rpmsg */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/dma-mapping.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_platform.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/rpmsg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pm_qos.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dsp-kernel/include/uapi/misc/fastrpc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_reserved_mem.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dsp-kernel/dsp/fastrpc_shared.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/soc/qcom/pdr.h"

int __kabi_wrap_frpc_adsprpc_dma_set_mask_and_coherent(struct device * __kf_p0, u64 __kf_p1) {
    return (dma_set_mask_and_coherent)(__kf_p0, __kf_p1);
}

void __kabi_wrap_frpc_adsprpc_ida_init(struct ida * __kf_p0) {
    (ida_init)(__kf_p0);
}

void __kabi_wrap_frpc_adsprpc_idr_init(struct idr * __kf_p0) {
    (idr_init)(__kf_p0);
}

void __kabi_wrap_frpc_adsprpc_t1_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

/* TU fastrpc_rpmsg | 4 static-inline wrappers | 0 asm helpers | tracepoints=false */
