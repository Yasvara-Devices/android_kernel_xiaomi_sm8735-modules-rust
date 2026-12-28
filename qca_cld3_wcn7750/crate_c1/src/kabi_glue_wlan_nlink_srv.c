/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::wlan_nlink_srv */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/kernel.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/netdevice.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/sock.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/nlink/inc/wlan_nlink_srv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/genetlink.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/inc/cnss_nl.h"

bool __kabi_wrap_qca_cld3_wcn7750_c1_arch_irqs_disabled_flags(unsigned long __kf_p0) {
    return (arch_irqs_disabled_flags)(__kf_p0);
}

unsigned long __kabi_wrap_qca_cld3_wcn7750_c1_arch_local_save_flags(void) {
    return (arch_local_save_flags)();
}

void __kabi_wrap_qca_cld3_wcn7750_c1_genlmsg_cancel(struct sk_buff * __kf_p0, void * __kf_p1) {
    (genlmsg_cancel)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_genlmsg_end(struct sk_buff * __kf_p0, void * __kf_p1) {
    (genlmsg_end)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_genlmsg_multicast_netns(const struct genl_family * __kf_p0, struct net * __kf_p1, struct sk_buff * __kf_p2, u32 __kf_p3, unsigned int __kf_p4, gfp_t __kf_p5) {
    return (genlmsg_multicast_netns)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_nlmsg_free(struct sk_buff * __kf_p0) {
    (nlmsg_free)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_nlmsg_len(const struct nlmsghdr * __kf_p0) {
    return (nlmsg_len)(__kf_p0);
}

struct sk_buff * __kabi_wrap_qca_cld3_wcn7750_c1_nlmsg_new(size_t __kf_p0, gfp_t __kf_p1) {
    return (nlmsg_new)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_preempt_count(void) {
    return (preempt_count)();
}

/* TU wlan_nlink_srv | 9 static-inline wrappers | 0 asm helpers | tracepoints=false */
