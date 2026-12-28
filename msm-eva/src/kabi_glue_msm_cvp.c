/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_eva::msm_cvp */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/vmalloc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/msm_cvp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/cvp_power.h"
#define CREATE_TRACE_POINTS
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/msm_cvp_events.h"

s64 __kabi_wrap_msm_eva_atomic64_inc_return(atomic64_t * __kf_p0) {
    return (atomic64_inc_return)(__kf_p0);
}

enum buf_map_type __kabi_wrap_msm_eva_cvp_find_map_type(int __kf_p0) {
    return (cvp_find_map_type)(__kf_p0);
}

void __kabi_wrap_msm_eva_get_dma_buf(struct dma_buf * __kf_p0) {
    (get_dma_buf)(__kf_p0);
}

bool __kabi_wrap_msm_eva_is_buf_param_valid(u32 __kf_p0, u32 __kf_p1) {
    return (is_buf_param_valid)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_eva_t5_trace_tracing_eva_frame_from_sw(u64 __kf_p0, const char * __kf_p1, u32 __kf_p2, u32 __kf_p3, u32 __kf_p4, u32 __kf_p5, u64 __kf_p6) {
    (trace_tracing_eva_frame_from_sw)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

void __kabi_wrap_msm_eva_t5_trace_tracing_mark_write(int __kf_p0, const char * __kf_p1, bool __kf_p2) {
    (trace_tracing_mark_write)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU msm_cvp | 6 static-inline wrappers | 0 asm helpers | tracepoints=true */
