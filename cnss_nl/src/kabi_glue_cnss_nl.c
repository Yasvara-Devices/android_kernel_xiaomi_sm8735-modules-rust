/* Auto-generated per-TU Layer-2 Kernel ABI C glue: cnss_nl::cnss_nl */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/genetlink.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/inc/cnss_nl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"

void * __kabi_wrap_cnss_nl_nla_data(const struct nlattr * __kf_p0) {
    return (nla_data)(__kf_p0);
}

u16 __kabi_wrap_cnss_nl_nla_len(const struct nlattr * __kf_p0) {
    return (nla_len)(__kf_p0);
}

/* TU cnss_nl | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
