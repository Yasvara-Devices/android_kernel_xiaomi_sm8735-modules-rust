/* Auto-generated per-TU Layer-2 Kernel ABI C glue: focaltech_fts::focaltech_ex_fun */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/uaccess.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/touch-drivers/focaltech_touch/focaltech_core.h"

unsigned long __kabi_wrap_focaltech_fts_copy_from_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_from_user)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_focaltech_fts_copy_to_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_to_user)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU focaltech_ex_fun | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
