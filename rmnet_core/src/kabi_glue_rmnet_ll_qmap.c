/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_core::rmnet_ll_qmap */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/netlink.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/uapi/linux/rtnetlink.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/sock.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/dfc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_qmi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_qmap.h"

void * __kabi_wrap_rmnet_core_nlmsg_data(const struct nlmsghdr * __kf_p0) {
    return (nlmsg_data)(__kf_p0);
}

void __kabi_wrap_rmnet_core_nlmsg_end(struct sk_buff * __kf_p0, struct nlmsghdr * __kf_p1) {
    (nlmsg_end)(__kf_p0, __kf_p1);
}

struct sk_buff * __kabi_wrap_rmnet_core_nlmsg_new(size_t __kf_p0, gfp_t __kf_p1) {
    return (nlmsg_new)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_core_t15_trace_dfc_ll_switch(const char * __kf_p0, u8 __kf_p1, u8 __kf_p2, void * __kf_p3) {
    (trace_dfc_ll_switch)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_asm_rmnet_core_rmnet_ll_qmap_15(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"rmnet_ll_qmap.c\"; .popsection; .long 14472b - .; .short 157; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU rmnet_ll_qmap | 4 static-inline wrappers | 1 asm helpers | tracepoints=false */
