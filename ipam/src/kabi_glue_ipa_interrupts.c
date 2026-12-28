/* Auto-generated per-TU Layer-2 Kernel ABI C glue: ipam::ipa_interrupts */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/interrupt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_i.h"

int __kabi_wrap_ipam_disable_irq_wake(unsigned int __kf_p0) {
    return (disable_irq_wake)(__kf_p0);
}

int __kabi_wrap_ipam_enable_irq_wake(unsigned int __kf_p0) {
    return (enable_irq_wake)(__kf_p0);
}

void __kabi_wrap_ipam_ipahal_write_reg_nk(enum ipahal_reg_name __kf_p0, u32 __kf_p1, u32 __kf_p2, u32 __kf_p3) {
    (ipahal_write_reg_nk)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_ipam_request_irq(unsigned int __kf_p0, enum irqreturn (*__kf_p1)(int, void *), unsigned long __kf_p2, const char * __kf_p3, void * __kf_p4) {
    return (request_irq)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_asm_ipam_ipa_interrupts_74(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_interrupts.c\"; .popsection; .long 14472b - .; .short 232; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_interrupts_75(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_interrupts.c\"; .popsection; .long 14472b - .; .short 266; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_interrupts_76(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_interrupts.c\"; .popsection; .long 14472b - .; .short 456; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_interrupts_77(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_interrupts.c\"; .popsection; .long 14472b - .; .short 546; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU ipa_interrupts | 4 static-inline wrappers | 4 asm helpers | tracepoints=false */
