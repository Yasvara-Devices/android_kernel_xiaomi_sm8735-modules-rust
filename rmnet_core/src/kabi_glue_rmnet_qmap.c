/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_core::rmnet_qmap */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/dfc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_qmi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_ctl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_qmap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_hook.h"

int __kabi_wrap_rmnet_core_atomic_inc_return(atomic_t * __kf_p0) {
    return (atomic_inc_return)(__kf_p0);
}

void __kabi_wrap_rmnet_core_atomic_set(atomic_t * __kf_p0, int __kf_p1) {
    (atomic_set)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_core_t14_trace_dfc_qmap(const void * __kf_p0, size_t __kf_p1, bool __kf_p2, u8 __kf_p3) {
    (trace_dfc_qmap)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

/* TU rmnet_qmap | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
