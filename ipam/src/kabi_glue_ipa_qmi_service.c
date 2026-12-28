/* Auto-generated per-TU Layer-2 Kernel ABI C glue: ipam::ipa_qmi_service */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/include/linux/ipa.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/vmalloc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_qmi_service.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_mhi_proxy.h"

struct ipa_mhi_alloc_channel_resp_msg_v01 * __kabi_wrap_ipam_imp_handle_allocate_channel_req(struct ipa_mhi_alloc_channel_req_msg_v01 * __kf_p0) {
    return (imp_handle_allocate_channel_req)(__kf_p0);
}

struct ipa_mhi_clk_vote_resp_msg_v01 * __kabi_wrap_ipam_imp_handle_vote_req(bool __kf_p0) {
    return (imp_handle_vote_req)(__kf_p0);
}

void __kabi_asm_ipam_ipa_qmi_service_210(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_qmi_service.c\"; .popsection; .long 14472b - .; .short 2122; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU ipa_qmi_service | 2 static-inline wrappers | 1 asm helpers | tracepoints=false */
