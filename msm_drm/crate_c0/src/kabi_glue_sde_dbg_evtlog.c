/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c0::sde_dbg_evtlog */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/ktime.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/dma-buf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/vmalloc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/sched/clock.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde_dbg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_trace.h"

s64 __kabi_wrap_msm_drm_c0_atomic64_inc_return(atomic64_t * __kf_p0) {
    return (atomic64_inc_return)(__kf_p0);
}

u64 __kabi_wrap_msm_drm_c0_local_clock(void) {
    return (local_clock)();
}

void __kabi_wrap_msm_drm_c0_t52_trace_sde_evtlog(const char * __kf_p0, u32 __kf_p1, u32 __kf_p2, u32 * __kf_p3) {
    (trace_sde_evtlog)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

/* TU sde_dbg_evtlog | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
