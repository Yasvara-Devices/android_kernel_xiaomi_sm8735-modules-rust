/* Auto-generated per-TU Layer-2 Kernel ABI C glue: ipam::ipa_reg_dump */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/dump/ipa5.5/ipa_reg_dump.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/dump/ipa5.5/ipa_access_control.h"

u32 __kabi_wrap_ipam_act_read(void * __kf_p0) {
    return (act_read)(__kf_p0);
}

void __kabi_wrap_ipam_act_write(void * __kf_p0, u32 __kf_p1) {
    (act_write)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_ipam_alloc_and_init(u32 __kf_p0, u32 __kf_p1) {
    return (alloc_and_init)(__kf_p0, __kf_p1);
}

u32 __kabi_wrap_ipam_nop_read(void * __kf_p0) {
    return (nop_read)(__kf_p0);
}

void __kabi_wrap_ipam_nop_write(void * __kf_p0, u32 __kf_p1) {
    (nop_write)(__kf_p0, __kf_p1);
}

/* TU ipa_reg_dump | 5 static-inline wrappers | 0 asm helpers | tracepoints=false */
