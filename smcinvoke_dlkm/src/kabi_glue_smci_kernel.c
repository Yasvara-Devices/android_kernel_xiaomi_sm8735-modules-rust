/* Auto-generated per-TU Layer-2 Kernel ABI C glue: smcinvoke_dlkm::smci_kernel */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/include/linux/IClientEnv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/smcinvoke/IQSEEComCompat.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/smcinvoke/IQSEEComCompatAppLoader.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/include/uapi/linux/qseecom_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/qseecom_kernel.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/smcinvoke/si_core_xts/smci_impl.h"

int32_t __kabi_wrap_smcinvoke_dlkm_IClientEnv_registerWithCredentials(struct Object __kf_p0, struct Object __kf_p1, struct Object * __kf_p2) {
    return (IClientEnv_registerWithCredentials)(__kf_p0, __kf_p1, __kf_p2);
}

const char * __kabi_wrap_smcinvoke_dlkm_si_object_name(struct si_object * __kf_p0) {
    return (si_object_name)(__kf_p0);
}

/* TU smci_kernel | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
