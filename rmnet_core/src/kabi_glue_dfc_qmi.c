/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_core::dfc_qmi */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/pkt_sched.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_qmi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/qmi_rmnet.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/dfc_defs.h"
#define CREATE_TRACE_POINTS
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/dfc.h"

void __kabi_wrap_rmnet_core_local_bh_disable(void) {
    (local_bh_disable)();
}

void __kabi_wrap_rmnet_core_local_bh_enable(void) {
    (local_bh_enable)();
}

void __kabi_wrap_rmnet_core_t12_trace_dfc_adjust_grant(u8 __kf_p0, u8 __kf_p1, u32 __kf_p2, u32 __kf_p3, u32 __kf_p4, u32 __kf_p5) {
    (trace_dfc_adjust_grant)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

void __kabi_wrap_rmnet_core_t12_trace_dfc_client_state_down(int __kf_p0, int __kf_p1) {
    (trace_dfc_client_state_down)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_core_t12_trace_dfc_client_state_up(int __kf_p0, u32 __kf_p1, u32 __kf_p2, u32 __kf_p3) {
    (trace_dfc_client_state_up)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_rmnet_core_t12_trace_dfc_flow_check(const char * __kf_p0, u8 __kf_p1, unsigned int __kf_p2, u32 __kf_p3, u32 __kf_p4) {
    (trace_dfc_flow_check)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_rmnet_core_t12_trace_dfc_flow_ind(int __kf_p0, int __kf_p1, u8 __kf_p2, u8 __kf_p3, u32 __kf_p4, u16 __kf_p5, u8 __kf_p6, u32 __kf_p7) {
    (trace_dfc_flow_ind)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6, __kf_p7);
}

void __kabi_wrap_rmnet_core_t12_trace_dfc_qmap_cmd(u8 __kf_p0, u8 __kf_p1, u16 __kf_p2, u8 __kf_p3, u32 __kf_p4) {
    (trace_dfc_qmap_cmd)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_rmnet_core_t12_trace_dfc_tx_link_status_ind(int __kf_p0, int __kf_p1, u8 __kf_p2, u8 __kf_p3, u8 __kf_p4) {
    (trace_dfc_tx_link_status_ind)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

/* TU dfc_qmi | 9 static-inline wrappers | 0 asm helpers | tracepoints=true */
