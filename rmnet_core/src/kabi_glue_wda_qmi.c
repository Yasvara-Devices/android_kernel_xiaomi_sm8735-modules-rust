/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_core::wda_qmi */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/rtnetlink.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/soc/qcom/qmi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_qmi.h"
#define CREATE_TRACE_POINTS
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/wda.h"
#undef CREATE_TRACE_POINTS
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/qmi_rmnet_i.h"

void __kabi_wrap_rmnet_core___might_resched(const char * __kf_p0, int __kf_p1, unsigned int __kf_p2) {
    (__might_resched)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_rmnet_core__cond_resched(void) {
    return (_cond_resched)();
}

bool __kabi_wrap_rmnet_core_queue_work(struct workqueue_struct * __kf_p0, struct work_struct * __kf_p1) {
    return (queue_work)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_core_t11_trace_wda_client_state_down(int __kf_p0) {
    (trace_wda_client_state_down)(__kf_p0);
}

void __kabi_wrap_rmnet_core_t11_trace_wda_client_state_up(u32 __kf_p0, u32 __kf_p1, u32 __kf_p2) {
    (trace_wda_client_state_up)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_rmnet_core_t11_trace_wda_set_powersave_mode(int __kf_p0) {
    (trace_wda_set_powersave_mode)(__kf_p0);
}

/* TU wda_qmi | 6 static-inline wrappers | 0 asm helpers | tracepoints=true */
