/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_mmrm::mmrm_clk_rsrc_mgr_sw */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/slab.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/dt-bindings/regulator/qcom,rpmh-regulator-levels.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/clk.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/clk/qcom.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/mmrm-driver/driver/src/mmrm_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/mmrm-driver/driver/src/mmrm_clk_rsrc_mgr.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/mmrm-driver/driver/src/mmrm_fixedpoint.h"

void __kabi_wrap_msm_mmrm_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

void __kabi_wrap_msm_mmrm___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_msm_mmrm__kmalloc_array_noprof(size_t __kf_p0, size_t __kf_p1, gfp_t __kf_p2, kmalloc_token_t __kf_p3) {
    return (_kmalloc_array_noprof)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

size_t __kabi_wrap_msm_mmrm_fp_div(size_t __kf_p0, size_t __kf_p1) {
    return (fp_div)(__kf_p0, __kf_p1);
}

size_t __kabi_wrap_msm_mmrm_fp_mult(size_t __kf_p0, size_t __kf_p1) {
    return (fp_mult)(__kf_p0, __kf_p1);
}

size_t __kabi_wrap_msm_mmrm_fp_round(size_t __kf_p0) {
    return (fp_round)(__kf_p0);
}

u64 __kabi_wrap_msm_mmrm_ktime_get_ns(void) {
    return (ktime_get_ns)();
}

void __kabi_wrap_msm_mmrm_list_add_tail(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add_tail)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_mmrm_list_del(struct list_head * __kf_p0) {
    (list_del)(__kf_p0);
}

int __kabi_wrap_msm_mmrm_list_is_head(const struct list_head * __kf_p0, const struct list_head * __kf_p1) {
    return (list_is_head)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_mmrm_mutex_destroy(struct mutex * __kf_p0) {
    (mutex_destroy)(__kf_p0);
}

void __kabi_wrap_msm_mmrm_t4_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

/* TU mmrm_clk_rsrc_mgr_sw | 12 static-inline wrappers | 0 asm helpers | tracepoints=false */
