/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c0::dp_catalog */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/iopoll.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dp/dp_catalog.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dp/dp_reg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dp/dp_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dp/dp_lphw_hpd.h"

u8 __kabi_wrap_msm_drm_c0_dp_header_get_parity(u32 __kf_p0) {
    return (dp_header_get_parity)(__kf_p0);
}

char * __kabi_wrap_msm_drm_c0_dp_phy_aux_config_type_to_string(u32 __kf_p0) {
    return (dp_phy_aux_config_type_to_string)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_print_hex_dump_debug(const char * __kf_p0, int __kf_p1, int __kf_p2, int __kf_p3, const void * __kf_p4, size_t __kf_p5, bool __kf_p6) {
    (print_hex_dump_debug)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

/* TU dp_catalog | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
