/* Auto-generated per-TU Layer-2 Kernel ABI C glue: gsim::gsi */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/interrupt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/include/linux/msm_gsi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/platform_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/msi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/gsi/gsi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/gsi/gsi_emulation.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/gsi/gsihal/gsihal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/sched/clock.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/soc/qcom/minidump.h"
#define CREATE_TRACE_POINTS
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/gsi/gsi_trace.h"

bool __kabi_wrap_gsim_IS_ERR_OR_NULL(const void * __kf_p0) {
    return (IS_ERR_OR_NULL)(__kf_p0);
}

u64 __kabi_wrap_gsim___arch_counter_get_cntvct(void) {
    return (__arch_counter_get_cntvct)();
}

int __kabi_wrap_gsim___ilog2_u32(u32 __kf_p0) {
    return (__ilog2_u32)(__kf_p0);
}

int __kabi_wrap_gsim___ilog2_u64(u64 __kf_p0) {
    return (__ilog2_u64)(__kf_p0);
}

void __kabi_wrap_gsim___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_gsim___roundup_pow_of_two(unsigned long __kf_p0) {
    return (__roundup_pow_of_two)(__kf_p0);
}

u64 __kabi_wrap_gsim_arch_timer_read_cntpct_el0(void) {
    return (arch_timer_read_cntpct_el0)();
}

void __kabi_wrap_gsim_atomic_dec(atomic_t * __kf_p0) {
    (atomic_dec)(__kf_p0);
}

void __kabi_wrap_gsim_atomic_inc(atomic_t * __kf_p0) {
    (atomic_inc)(__kf_p0);
}

int __kabi_wrap_gsim_atomic_read(const atomic_t * __kf_p0) {
    return (atomic_read)(__kf_p0);
}

void __kabi_wrap_gsim_atomic_set(atomic_t * __kf_p0, int __kf_p1) {
    (atomic_set)(__kf_p0, __kf_p1);
}

int __kabi_wrap_gsim_atomic_xchg(atomic_t * __kf_p0, int __kf_p1) {
    return (atomic_xchg)(__kf_p0, __kf_p1);
}

void __kabi_wrap_gsim_clear_bit(long __kf_p0, volatile unsigned long * __kf_p1) {
    (clear_bit)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_gsim_const_test_bit(unsigned long __kf_p0, const volatile unsigned long * __kf_p1) {
    return (const_test_bit)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_gsim_devm_kzalloc(struct device * __kf_p0, size_t __kf_p1, gfp_t __kf_p2) {
    return (devm_kzalloc)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_gsim_devm_request_irq(struct device * __kf_p0, unsigned int __kf_p1, enum irqreturn (*__kf_p2)(int, void *), unsigned long __kf_p3, const char * __kf_p4, void * __kf_p5) {
    return (devm_request_irq)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

irqreturn_t __kabi_wrap_gsim_emulator_hard_irq_isr(int __kf_p0, void * __kf_p1) {
    return (emulator_hard_irq_isr)(__kf_p0, __kf_p1);
}

irqreturn_t __kabi_wrap_gsim_emulator_soft_irq_isr(int __kf_p0, void * __kf_p1) {
    return (emulator_soft_irq_isr)(__kf_p0, __kf_p1);
}

int __kabi_wrap_gsim_enable_irq_wake(unsigned int __kf_p0) {
    return (enable_irq_wake)(__kf_p0);
}

unsigned long __kabi_wrap_gsim_find_first_zero_bit(const unsigned long * __kf_p0, unsigned long __kf_p1) {
    return (find_first_zero_bit)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_gsim_generic_test_bit(unsigned long __kf_p0, const volatile unsigned long * __kf_p1) {
    return (generic_test_bit)(__kf_p0, __kf_p1);
}

u32 __kabi_wrap_gsim_gsihal_get_reg_n_ofst(enum gsihal_reg_name __kf_p0, u32 __kf_p1) {
    return (gsihal_get_reg_n_ofst)(__kf_p0, __kf_p1);
}

u32 __kabi_wrap_gsim_gsihal_read_reg(enum gsihal_reg_name __kf_p0) {
    return (gsihal_read_reg)(__kf_p0);
}

u32 __kabi_wrap_gsim_gsihal_read_reg_n(enum gsihal_reg_name __kf_p0, u32 __kf_p1) {
    return (gsihal_read_reg_n)(__kf_p0, __kf_p1);
}

void __kabi_wrap_gsim_gsihal_write_reg(enum gsihal_reg_name __kf_p0, u32 __kf_p1) {
    (gsihal_write_reg)(__kf_p0, __kf_p1);
}

void __kabi_wrap_gsim_gsihal_write_reg_n(enum gsihal_reg_name __kf_p0, u32 __kf_p1, u32 __kf_p2) {
    (gsihal_write_reg_n)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_gsim_msecs_to_jiffies(const unsigned int __kf_p0) {
    return (msecs_to_jiffies)(__kf_p0);
}

unsigned int __kabi_wrap_gsim_msi_get_virq(struct device * __kf_p0, unsigned int __kf_p1) {
    return (msi_get_virq)(__kf_p0, __kf_p1);
}

int __kabi_wrap_gsim_of_property_read_u32(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2) {
    return (of_property_read_u32)(__kf_p0, __kf_p1, __kf_p2);
}

struct platform_device * __kabi_wrap_gsim_platform_device_register_simple(const char * __kf_p0, int __kf_p1, const struct resource * __kf_p2, unsigned int __kf_p3) {
    return (platform_device_register_simple)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

u32 __kabi_wrap_gsim_readl_relaxed(const volatile void * __kf_p0) {
    return (readl_relaxed)(__kf_p0);
}

void __kabi_wrap_gsim_reinit_completion(struct completion * __kf_p0) {
    (reinit_completion)(__kf_p0);
}

void __kabi_wrap_gsim_set_bit(long __kf_p0, volatile unsigned long * __kf_p1) {
    (set_bit)(__kf_p0, __kf_p1);
}

int __kabi_wrap_gsim_setup_emulator_cntrlr(void * __kf_p0, u32 __kf_p1) {
    return (setup_emulator_cntrlr)(__kf_p0, __kf_p1);
}

void __kabi_wrap_gsim_spin_unlock_irqrestore(spinlock_t * __kf_p0, unsigned long __kf_p1) {
    (spin_unlock_irqrestore)(__kf_p0, __kf_p1);
}

raw_spinlock_t * __kabi_wrap_gsim_spinlock_check(spinlock_t * __kf_p0) {
    return (spinlock_check)(__kf_p0);
}

void __kabi_wrap_gsim_usleep_range(unsigned long __kf_p0, unsigned long __kf_p1) {
    (usleep_range)(__kf_p0, __kf_p1);
}

void __kabi_wrap_gsim_t0_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

void __kabi_wrap_gsim_t0_trace_gsi_qtimer(u64 __kf_p0, bool __kf_p1, uint8_t __kf_p2, uint32_t __kf_p3, uint32_t __kf_p4) {
    (trace_gsi_qtimer)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

bool __kabi_wrap_gsim_t0_trace_gsi_qtimer_enabled(void) {
    return (trace_gsi_qtimer_enabled)();
}

void __kabi_asm_gsim_gsi_1(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 489; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_2(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 500; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_3(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 512; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_4(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 518; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_5(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 524; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_6(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 534; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_7(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 541; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_8(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 546; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_9(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 551; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_10(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 562; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_11(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 568; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_12(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 577; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_13(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 582; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_14(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 647; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_15(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 661; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_16(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 666; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_17(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 685; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_18(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 692; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_19(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 723; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_20(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 745; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_21(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 871; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_22(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 926; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_23(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 1161; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_24(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 1205; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_25(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 1240; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_26(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 1351; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_27(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 1361; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_28(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 2133; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_29(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 2188; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_30(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 2216; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_31(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 2484; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_32(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 2644; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_33(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 2794; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_34(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 3033; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_35(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 3487; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_36(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 3509; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_37(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 3655; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_38(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 3674; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_39(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 3839; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_40(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 3913; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_41(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 3970; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_42(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 4241; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_43(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 5189; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_44(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 5302; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_gsim_gsi_45(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsi.c\"; .popsection; .long 14472b - .; .short 5311; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU gsi | 40 static-inline wrappers | 45 asm helpers | tracepoints=true */
