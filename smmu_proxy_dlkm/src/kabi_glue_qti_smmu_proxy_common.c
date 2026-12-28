/* Auto-generated per-TU Layer-2 Kernel ABI C glue: smmu_proxy_dlkm::qti_smmu_proxy_common */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/cdev.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/smmu-proxy/qti-smmu-proxy-common.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/include/linux/smcinvoke_object.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/include/linux/ITrustedCameraDriver.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/include/linux/CTrustedCameraDriver.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/include/linux/IClientEnv.h"

int32_t __kabi_wrap_smmu_proxy_dlkm_IClientEnv_open(struct Object __kf_p0, uint32_t __kf_p1, struct Object * __kf_p2) {
    return (IClientEnv_open)(__kf_p0, __kf_p1, __kf_p2);
}

int32_t __kabi_wrap_smmu_proxy_dlkm_ITrustedCameraDriver_getVersion(struct Object __kf_p0, uint32_t * __kf_p1, uint32_t * __kf_p2, uint32_t * __kf_p3) {
    return (ITrustedCameraDriver_getVersion)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int32_t __kabi_wrap_smmu_proxy_dlkm_Object_release(struct Object __kf_p0) {
    return (Object_release)(__kf_p0);
}

/* TU qti_smmu_proxy_common | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
