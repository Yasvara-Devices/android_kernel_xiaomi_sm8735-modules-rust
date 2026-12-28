/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_core::dfc_qmap */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/pkt_sched.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_qmap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/dfc_defs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_qmi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/qmi_rmnet.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/dfc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_map.h"

void __kabi_wrap_rmnet_core_t13_trace_dfc_client_state_down(int __kf_p0, int __kf_p1) {
    (trace_dfc_client_state_down)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_core_t13_trace_dfc_client_state_up(int __kf_p0, u32 __kf_p1, u32 __kf_p2, u32 __kf_p3) {
    (trace_dfc_client_state_up)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_rmnet_core_t13_trace_dfc_set_powersave_mode(int __kf_p0) {
    (trace_dfc_set_powersave_mode)(__kf_p0);
}

void __kabi_asm_rmnet_core_dfc_qmap_14(void * *__kf_out0, unsigned long long __kf_in0) {
    __asm__ volatile("stlr %x1, %0" : "=Q"(*__kf_out0) : "rZ"(__kf_in0) : "memory");
}

/* TU dfc_qmap | 3 static-inline wrappers | 1 asm helpers | tracepoints=false */
