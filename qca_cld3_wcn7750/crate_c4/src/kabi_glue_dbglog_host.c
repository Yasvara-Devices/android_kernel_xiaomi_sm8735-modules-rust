/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::dbglog_host */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/fw-api/fw/athdefs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/uapi/linux/a_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/fwlog/dbglog_host.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/fw-api/fw/wmi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/wmi/inc/wmi_unified_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/inc/qwlan_version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/inc/cnss_nl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_cfg80211.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/uapi/linux/a_debug.h"

struct sk_buff * __kabi_wrap_qca_cld3_wcn7750_c4___skb_dequeue(struct sk_buff_head * __kf_p0) {
    return (__skb_dequeue)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4___skb_queue_head(struct sk_buff_head * __kf_p0, struct sk_buff * __kf_p1) {
    (__skb_queue_head)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4___skb_queue_tail(struct sk_buff_head * __kf_p0, struct sk_buff * __kf_p1) {
    (__skb_queue_tail)(__kf_p0, __kf_p1);
}

struct sk_buff * __kabi_wrap_qca_cld3_wcn7750_c4_alloc_skb(unsigned int __kf_p0, gfp_t __kf_p1) {
    return (alloc_skb)(__kf_p0, __kf_p1);
}

unsigned long __kabi_wrap_qca_cld3_wcn7750_c4_copy_to_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_to_user)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_kfree_skb(struct sk_buff * __kf_p0) {
    (kfree_skb)(__kf_p0);
}

void * __kabi_wrap_qca_cld3_wcn7750_c4_nla_data(const struct nlattr * __kf_p0) {
    return (nla_data)(__kf_p0);
}

u16 __kabi_wrap_qca_cld3_wcn7750_c4_nla_len(const struct nlattr * __kf_p0) {
    return (nla_len)(__kf_p0);
}

void * __kabi_wrap_qca_cld3_wcn7750_c4_nlmsg_data(const struct nlmsghdr * __kf_p0) {
    return (nlmsg_data)(__kf_p0);
}

struct sk_buff * __kabi_wrap_qca_cld3_wcn7750_c4_nlmsg_new(size_t __kf_p0, gfp_t __kf_p1) {
    return (nlmsg_new)(__kf_p0, __kf_p1);
}

struct nlmsghdr * __kabi_wrap_qca_cld3_wcn7750_c4_nlmsg_put(struct sk_buff * __kf_p0, u32 __kf_p1, u32 __kf_p2, int __kf_p3, int __kf_p4, int __kf_p5) {
    return (nlmsg_put)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_skb_queue_head_init(struct sk_buff_head * __kf_p0) {
    (skb_queue_head_init)(__kf_p0);
}

__u32 __kabi_wrap_qca_cld3_wcn7750_c4_skb_queue_len(const struct sk_buff_head * __kf_p0) {
    return (skb_queue_len)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_skb_queue_purge(struct sk_buff_head * __kf_p0) {
    (skb_queue_purge)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_spin_is_locked(spinlock_t * __kf_p0) {
    return (spin_is_locked)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_spin_lock_bh(spinlock_t * __kf_p0) {
    (spin_lock_bh)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_spin_unlock_bh(spinlock_t * __kf_p0) {
    (spin_unlock_bh)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_wlan_cfg80211_nla_parse(struct nlattr ** __kf_p0, int __kf_p1, const struct nlattr * __kf_p2, int __kf_p3, const struct nla_policy * __kf_p4) {
    return (wlan_cfg80211_nla_parse)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_t47_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

void __kabi_asm_qca_cld3_wcn7750_c4_dbglog_host_1(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"cmn/utils/fwlog/dbglog_host.c\"; .popsection; .long 14472b - .; .short 1573; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_qca_cld3_wcn7750_c4_dbglog_host_2(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"cmn/utils/fwlog/dbglog_host.c\"; .popsection; .long 14472b - .; .short 1605; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_qca_cld3_wcn7750_c4_dbglog_host_3(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"cmn/utils/fwlog/dbglog_host.c\"; .popsection; .long 14472b - .; .short 1647; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_qca_cld3_wcn7750_c4_dbglog_host_4(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"cmn/utils/fwlog/dbglog_host.c\"; .popsection; .long 14472b - .; .short 1744; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_qca_cld3_wcn7750_c4_dbglog_host_5(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"cmn/utils/fwlog/dbglog_host.c\"; .popsection; .long 14472b - .; .short 1810; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU dbglog_host | 19 static-inline wrappers | 5 asm helpers | tracepoints=false */
