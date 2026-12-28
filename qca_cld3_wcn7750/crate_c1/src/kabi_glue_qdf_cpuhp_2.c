/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::qdf_cpuhp_2 */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/linux/src/i_qdf_cpuhp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"

void __kabi_wrap_qca_cld3_wcn7750_c1_cpuhp_remove_state(enum cpuhp_state __kf_p0) {
    (cpuhp_remove_state)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_cpuhp_setup_state(enum cpuhp_state __kf_p0, const char * __kf_p1, int (*__kf_p2)(unsigned int), int (*__kf_p3)(unsigned int)) {
    return (cpuhp_setup_state)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

/* TU qdf_cpuhp_2 | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
