/* Auto-generated per-TU Layer-2 Kernel ABI C glue: sdca_registers_dlkm::sdca_registers_api */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/include/asoc/sdca-registers-api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/component.h"

unsigned long __kabi_wrap_sdca_registers_dlkm_copy_from_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_from_user)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_sdca_registers_dlkm_copy_to_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_to_user)(__kf_p0, __kf_p1, __kf_p2);
}

const char * __kabi_wrap_sdca_registers_dlkm_dev_name(const struct device * __kf_p0) {
    return (dev_name)(__kf_p0);
}

/* TU sdca_registers_api | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
