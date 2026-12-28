/* Auto-generated per-TU Layer-2 Kernel ABI C glue: ipam::ipa_utils */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/ip.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/genalloc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/interconnect.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/include/linux/msm_gsi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipahal/ipahal_nat.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_rm_i.h"

void __kabi_wrap_ipam_idr_preload_end(void) {
    (idr_preload_end)();
}

u32 __kabi_wrap_ipam_ipahal_read_reg_nk(enum ipahal_reg_name __kf_p0, u32 __kf_p1, u32 __kf_p2) {
    return (ipahal_read_reg_nk)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_ipam_ipahal_write_reg_n(enum ipahal_reg_name __kf_p0, u32 __kf_p1, u32 __kf_p2) {
    (ipahal_write_reg_n)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_ipam_kfree_skb(struct sk_buff * __kf_p0) {
    (kfree_skb)(__kf_p0);
}

unsigned int __kabi_wrap_ipam_skb_headroom(const struct sk_buff * __kf_p0) {
    return (skb_headroom)(__kf_p0);
}

void __kabi_wrap_ipam_skb_reset_tail_pointer(struct sk_buff * __kf_p0) {
    (skb_reset_tail_pointer)(__kf_p0);
}

void __kabi_wrap_ipam_writel_relaxed(u32 __kf_p0, volatile void * __kf_p1) {
    (writel_relaxed)(__kf_p0, __kf_p1);
}

void __kabi_wrap_ipam_t12_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

void __kabi_asm_ipam_ipa_utils_61(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_utils.c\"; .popsection; .long 14472b - .; .short 7183; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_utils_62(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_utils.c\"; .popsection; .long 14472b - .; .short 7242; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_utils_63(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_utils.c\"; .popsection; .long 14472b - .; .short 7654; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_utils_64(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_utils.c\"; .popsection; .long 14472b - .; .short 8230; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_utils_65(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_utils.c\"; .popsection; .long 14472b - .; .short 8362; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_utils_66(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_utils.c\"; .popsection; .long 14472b - .; .short 8979; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_utils_67(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_utils.c\"; .popsection; .long 14472b - .; .short 9082; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_utils_68(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_utils.c\"; .popsection; .long 14472b - .; .short 9279; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_utils_69(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_utils.c\"; .popsection; .long 14472b - .; .short 9335; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_utils_70(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_utils.c\"; .popsection; .long 14472b - .; .short 10939; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_utils_71(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_utils.c\"; .popsection; .long 14472b - .; .short 11894; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_utils_72(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_utils.c\"; .popsection; .long 14472b - .; .short 12092; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU ipa_utils | 8 static-inline wrappers | 12 asm helpers | tracepoints=false */
