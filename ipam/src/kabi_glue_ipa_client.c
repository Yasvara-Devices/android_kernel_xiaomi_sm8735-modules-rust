/* Auto-generated per-TU Layer-2 Kernel ABI C glue: ipam::ipa_client */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/arch/arm64/include/asm/barrier.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_i.h"

u32 __kabi_wrap_ipam_ioread32(const volatile void * __kf_p0) {
    return (ioread32)(__kf_p0);
}

struct page * __kabi_wrap_ipam_sg_page(struct scatterlist * __kf_p0) {
    return (sg_page)(__kf_p0);
}

void __kabi_wrap_ipam_udelay(unsigned long __kf_p0) {
    (udelay)(__kf_p0);
}

void __kabi_asm_ipam_ipa_client_57(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_client.c\"; .popsection; .long 14472b - .; .short 50; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_client_58(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_client.c\"; .popsection; .long 14472b - .; .short 1072; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_client_59(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_client.c\"; .popsection; .long 14472b - .; .short 1593; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_client_60(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_client.c\"; .popsection; .long 14472b - .; .short 2017; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU ipa_client | 3 static-inline wrappers | 4 asm helpers | tracepoints=false */
