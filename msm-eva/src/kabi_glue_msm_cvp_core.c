/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_eva::msm_cvp_core */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/dma-direction.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/sched.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/slab.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/msm_cvp_core.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/msm_cvp_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/msm_cvp_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/msm_cvp.h"

void __kabi_wrap_msm_eva_DEINIT_DMAMAP_CACHE(struct cvp_dmamap_cache * __kf_p0) {
    (DEINIT_DMAMAP_CACHE)(__kf_p0);
}

void __kabi_wrap_msm_eva_DEINIT_MSM_CVP_LIST(struct msm_cvp_list * __kf_p0) {
    (DEINIT_MSM_CVP_LIST)(__kf_p0);
}

void __kabi_wrap_msm_eva_atomic_dec(atomic_t * __kf_p0) {
    (atomic_dec)(__kf_p0);
}

void __kabi_wrap_msm_eva_kref_init(struct kref * __kf_p0) {
    (kref_init)(__kf_p0);
}

void __kabi_wrap_msm_eva_list_add_tail(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add_tail)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_eva_list_del(struct list_head * __kf_p0) {
    (list_del)(__kf_p0);
}

void __kabi_wrap_msm_eva_list_del_init(struct list_head * __kf_p0) {
    (list_del_init)(__kf_p0);
}

int __kabi_wrap_msm_eva_list_empty(const struct list_head * __kf_p0) {
    return (list_empty)(__kf_p0);
}

void __kabi_wrap_msm_eva_t4_INIT_DMAMAP_CACHE(struct cvp_dmamap_cache * __kf_p0) {
    (INIT_DMAMAP_CACHE)(__kf_p0);
}

void __kabi_wrap_msm_eva_t4_INIT_MSM_CVP_LIST(struct msm_cvp_list * __kf_p0) {
    (INIT_MSM_CVP_LIST)(__kf_p0);
}

void __kabi_wrap_msm_eva_t4_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

/* TU msm_cvp_core | 11 static-inline wrappers | 0 asm helpers | tracepoints=false */
