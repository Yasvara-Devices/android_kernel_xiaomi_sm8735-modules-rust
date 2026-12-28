/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::hif_napi */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/string.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/cpumask.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/cpufreq.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/interrupt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/pld/inc/pld_common.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/hif_napi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/hif_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/hif_io32.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ce/ce_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ce/ce_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_net_if.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_irq.h"

unsigned int __kabi_wrap_qca_cld3_wcn7750_c5___arch_hweight32(unsigned int __kf_p0) {
    return (__arch_hweight32)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_cpumask_copy(struct cpumask * __kf_p0, const struct cpumask * __kf_p1) {
    (cpumask_copy)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_cpumask_test_cpu(int __kf_p0, const struct cpumask * __kf_p1) {
    return (cpumask_test_cpu)(__kf_p0, __kf_p1);
}

unsigned int __kabi_wrap_qca_cld3_wcn7750_c5_cpumask_weight(const struct cpumask * __kf_p0) {
    return (cpumask_weight)(__kf_p0);
}

struct task_struct * __kabi_wrap_qca_cld3_wcn7750_c5_get_current(void) {
    return (get_current)();
}

struct hif_napi_exec_context * __kabi_wrap_qca_cld3_wcn7750_c5_hif_exec_get_napi(struct hif_exec_context * __kf_p0) {
    return (hif_exec_get_napi)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_hif_napi_core_ctl_set_boost(bool __kf_p0) {
    return (hif_napi_core_ctl_set_boost)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_napi_complete(struct napi_struct * __kf_p0) {
    return (napi_complete)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_napi_schedule(struct napi_struct * __kf_p0) {
    return (napi_schedule)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_qdf_dev_modify_irq_status(uint32_t __kf_p0, unsigned long __kf_p1, unsigned long __kf_p2) {
    return (qdf_dev_modify_irq_status)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_qdf_dev_set_irq_affinity(uint32_t __kf_p0, struct qdf_cpu_mask * __kf_p1) {
    return (qdf_dev_set_irq_affinity)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_lro_deinit(qdf_lro_ctx_t __kf_p0) {
    (qdf_lro_deinit)(__kf_p0);
}

qdf_lro_ctx_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_lro_init(void) {
    return (qdf_lro_init)();
}

unsigned long long __kabi_wrap_qca_cld3_wcn7750_c5_qdf_time_sched_clock(void) {
    return (qdf_time_sched_clock)();
}

/* TU hif_napi | 14 static-inline wrappers | 0 asm helpers | tracepoints=false */
