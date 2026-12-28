/* Auto-generated per-TU Layer-2 Kernel ABI C glue: ipam::rndis_ipa */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/atomic.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/errno.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/etherdevice.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/if_vlan.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/ip.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/ipv6.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/include/uapi/linux/msm_ipa.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/include/linux/ipa.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_clients/rndis_ipa.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_common_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_pm.h"
#define CREATE_TRACE_POINTS
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_clients/rndis_ipa_trace.h"

void __kabi_wrap_ipam_dev_addr_set(struct net_device * __kf_p0, const u8 * __kf_p1) {
    (dev_addr_set)(__kf_p0, __kf_p1);
}

struct iphdr * __kabi_wrap_ipam_ip_hdr(const struct sk_buff * __kf_p0) {
    return (ip_hdr)(__kf_p0);
}

bool __kabi_wrap_ipam_is_valid_ether_addr(const u8 * __kf_p0) {
    return (is_valid_ether_addr)(__kf_p0);
}

bool __kabi_wrap_ipam_netif_carrier_ok(const struct net_device * __kf_p0) {
    return (netif_carrier_ok)(__kf_p0);
}

void __kabi_wrap_ipam_t53_trace_rndis_netif_ni(unsigned long __kf_p0) {
    (trace_rndis_netif_ni)(__kf_p0);
}

void __kabi_wrap_ipam_t53_trace_rndis_status_rcvd(unsigned long __kf_p0) {
    (trace_rndis_status_rcvd)(__kf_p0);
}

void __kabi_wrap_ipam_t53_trace_rndis_tx_dp(unsigned long __kf_p0) {
    (trace_rndis_tx_dp)(__kf_p0);
}

void __kabi_asm_ipam_rndis_ipa_225(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_clients/rndis_ipa.c\"; .popsection; .long 14472b - .; .short 1975; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU rndis_ipa | 7 static-inline wrappers | 1 asm helpers | tracepoints=true */
