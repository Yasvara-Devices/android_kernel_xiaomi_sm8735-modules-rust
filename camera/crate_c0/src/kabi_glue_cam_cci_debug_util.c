/* Auto-generated per-TU Layer-2 Kernel ABI C glue: camera_c0::cam_cci_debug_util */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_cci/cam_cci_debug_util.h"

void * __kabi_wrap_camera_c0__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_camera_c0_kstrtoul(const char * __kf_p0, unsigned int __kf_p1, unsigned long * __kf_p2) {
    return (kstrtoul)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU cam_cci_debug_util | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
