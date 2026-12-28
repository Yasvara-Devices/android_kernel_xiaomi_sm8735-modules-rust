/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::wlan_dp_svc */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_svc.h"

struct dp_svc_ctx * __kabi_wrap_qca_cld3_wcn7750_c5_dp_get_svc_ctx(void) {
    return (dp_get_svc_ctx)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_kasan_check_write(const volatile void * __kf_p0, unsigned int __kf_p1) {
    return (kasan_check_write)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_lockdep_is_held(qdf_spinlock_t * __kf_p0) {
    return (qdf_lockdep_is_held)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_rcu_read_lock_held(void) {
    return (rcu_read_lock_held)();
}

void __kabi_asm_qca_cld3_wcn7750_c5_wlan_dp_svc_1(void * *__kf_out0, unsigned long long __kf_in0) {
    __asm__ volatile("stlr %x1, %0" : "=Q"(*__kf_out0) : "rZ"(__kf_in0) : "memory");
}

void __kabi_asm_qca_cld3_wcn7750_c5_wlan_dp_svc_2(void * *__kf_out0, unsigned long long __kf_in0) {
    __asm__ volatile("stlr %x1, %0" : "=Q"(*__kf_out0) : "rZ"(__kf_in0) : "memory");
}

void __kabi_asm_qca_cld3_wcn7750_c5_wlan_dp_svc_3(void * *__kf_out0, unsigned long long __kf_in0) {
    __asm__ volatile("stlr %x1, %0" : "=Q"(*__kf_out0) : "rZ"(__kf_in0) : "memory");
}

void __kabi_asm_qca_cld3_wcn7750_c5_wlan_dp_svc_4(void * *__kf_out0, unsigned long long __kf_in0) {
    __asm__ volatile("stlr %x1, %0" : "=Q"(*__kf_out0) : "rZ"(__kf_in0) : "memory");
}

/* TU wlan_dp_svc | 4 static-inline wrappers | 4 asm helpers | tracepoints=false */
