/* Auto-generated per-TU Layer-2 Kernel ABI C glue: smcinvoke_dlkm::qseecom */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/file.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/fs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/fdtable.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/anon_inodes.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/firmware.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/elf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/include/linux/smcinvoke.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/include/linux/smcinvoke_object.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/include/linux/IClientEnv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/smcinvoke/IQSEEComCompat.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/smcinvoke/IQSEEComCompatAppLoader.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/include/uapi/linux/qseecom_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/qseecom_kernel.h"

int32_t __kabi_wrap_smcinvoke_dlkm_IClientEnv_open(struct Object __kf_p0, uint32_t __kf_p1, struct Object * __kf_p2) {
    return (IClientEnv_open)(__kf_p0, __kf_p1, __kf_p2);
}

int32_t __kabi_wrap_smcinvoke_dlkm_IQSEEComCompatAppLoader_loadFromBuffer(struct Object __kf_p0, const void * __kf_p1, size_t __kf_p2, const void * __kf_p3, size_t __kf_p4, void * __kf_p5, size_t __kf_p6, size_t * __kf_p7, struct Object * __kf_p8) {
    return (IQSEEComCompatAppLoader_loadFromBuffer)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6, __kf_p7, __kf_p8);
}

int32_t __kabi_wrap_smcinvoke_dlkm_IQSEEComCompatAppLoader_lookupTA(struct Object __kf_p0, const void * __kf_p1, size_t __kf_p2, struct Object * __kf_p3, uint32_t * __kf_p4) {
    return (IQSEEComCompatAppLoader_lookupTA)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

int32_t __kabi_wrap_smcinvoke_dlkm_IQSEEComCompat_sendRequest(struct Object __kf_p0, const void * __kf_p1, size_t __kf_p2, const void * __kf_p3, size_t __kf_p4, void * __kf_p5, size_t __kf_p6, size_t * __kf_p7, void * __kf_p8, size_t __kf_p9, size_t * __kf_p10, const uint32_t * __kf_p11, size_t __kf_p12, uint32_t __kf_p13, struct Object __kf_p14, struct Object __kf_p15, struct Object __kf_p16, struct Object __kf_p17) {
    return (IQSEEComCompat_sendRequest)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6, __kf_p7, __kf_p8, __kf_p9, __kf_p10, __kf_p11, __kf_p12, __kf_p13, __kf_p14, __kf_p15, __kf_p16, __kf_p17);
}

int32_t __kabi_wrap_smcinvoke_dlkm_Object_release(struct Object __kf_p0) {
    return (Object_release)(__kf_p0);
}

void * __kabi_wrap_smcinvoke_dlkm__kmalloc_array_noprof(size_t __kf_p0, size_t __kf_p1, gfp_t __kf_p2, kmalloc_token_t __kf_p3) {
    return (_kmalloc_array_noprof)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void * __kabi_wrap_smcinvoke_dlkm__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_smcinvoke_dlkm_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

/* TU qseecom | 8 static-inline wrappers | 0 asm helpers | tracepoints=false */
