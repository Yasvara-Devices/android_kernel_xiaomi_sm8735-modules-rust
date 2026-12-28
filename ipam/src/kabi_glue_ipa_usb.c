/* Auto-generated per-TU Layer-2 Kernel ABI C glue: ipam::ipa_usb */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/mutex.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/platform_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/include/linux/ipa.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/ipa_usb.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_clients/rndis_ipa.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_clients/ecm_ipa.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_rm_i.h"

void __kabi_wrap_ipam_ecm_ipa_cleanup(void * __kf_p0) {
    (ecm_ipa_cleanup)(__kf_p0);
}

int __kabi_wrap_ipam_ecm_ipa_connect(u32 __kf_p0, u32 __kf_p1, void * __kf_p2) {
    return (ecm_ipa_connect)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_ipam_ecm_ipa_disconnect(void * __kf_p0) {
    return (ecm_ipa_disconnect)(__kf_p0);
}

int __kabi_wrap_ipam_ecm_ipa_init(struct ecm_ipa_params * __kf_p0) {
    return (ecm_ipa_init)(__kf_p0);
}

int __kabi_wrap_ipam_ipa_mpm_mhip_xdci_pipe_disable(enum ipa_usb_teth_prot __kf_p0) {
    return (ipa_mpm_mhip_xdci_pipe_disable)(__kf_p0);
}

int __kabi_wrap_ipam_ipa_mpm_mhip_xdci_pipe_enable(enum ipa_usb_teth_prot __kf_p0) {
    return (ipa_mpm_mhip_xdci_pipe_enable)(__kf_p0);
}

void __kabi_wrap_ipam_t46_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

void __kabi_asm_ipam_ipa_usb_211(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_clients/ipa_usb.c\"; .popsection; .long 14472b - .; .short 557; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_usb_212(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_clients/ipa_usb.c\"; .popsection; .long 14472b - .; .short 1051; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU ipa_usb | 7 static-inline wrappers | 2 asm helpers | tracepoints=false */
