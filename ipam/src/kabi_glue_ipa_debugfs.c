/* Auto-generated per-TU Layer-2 Kernel ABI C glue: ipam::ipa_debugfs */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_rm_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipahal/ipahal_nat.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_odl.h"

int __kabi_wrap_ipam_ipa3_get_mhip_gsi_stats(struct ipa_uc_dbg_ring_stats * __kf_p0) {
    return (ipa3_get_mhip_gsi_stats)(__kf_p0);
}

u32 __kabi_wrap_ipam_ipahal_read_reg(enum ipahal_reg_name __kf_p0) {
    return (ipahal_read_reg)(__kf_p0);
}

u32 __kabi_wrap_ipam_ipahal_read_reg_fields(enum ipahal_reg_name __kf_p0, void * __kf_p1) {
    return (ipahal_read_reg_fields)(__kf_p0, __kf_p1);
}

int __kabi_wrap_ipam_kstrtou32_from_user(const char * __kf_p0, size_t __kf_p1, unsigned int __kf_p2, u32 * __kf_p3) {
    return (kstrtou32_from_user)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

/* TU ipa_debugfs | 4 static-inline wrappers | 0 asm helpers | tracepoints=false */
