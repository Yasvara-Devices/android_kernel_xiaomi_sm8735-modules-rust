/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_kgsl::adreno */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/component.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/firmware.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/input.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/interconnect.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_fdt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/include/linux/msm_kgsl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/regulator/consumer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/nvmem-consumer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pm_domain.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/reset.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/units.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/soc/qcom/dcvs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/soc/qcom/socinfo.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_a5xx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_a6xx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_compat.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_pm4types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_bus.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_power_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_reclaim.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno-gpulist.h"

int __kabi_wrap_msm_kgsl_adreno_allocate_global(struct kgsl_device * __kf_p0, struct kgsl_memdesc ** __kf_p1, u64 __kf_p2, u32 __kf_p3, u64 __kf_p4, u32 __kf_p5, const char * __kf_p6) {
    return (adreno_allocate_global)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

bool __kabi_wrap_msm_kgsl_adreno_checkreg_off(struct adreno_device * __kf_p0, enum adreno_regs __kf_p1) {
    return (adreno_checkreg_off)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_adreno_clear_gpu_fault(struct adreno_device * __kf_p0) {
    (adreno_clear_gpu_fault)(__kf_p0);
}

long __kabi_wrap_msm_kgsl_adreno_compat_ioctl(struct kgsl_device_private * __kf_p0, unsigned int __kf_p1, unsigned long __kf_p2) {
    return (adreno_compat_ioctl)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_msm_kgsl_adreno_coresight_remove(struct adreno_device * __kf_p0) {
    (adreno_coresight_remove)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_adreno_coresight_start(struct adreno_device * __kf_p0) {
    (adreno_coresight_start)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_adreno_coresight_stop(struct adreno_device * __kf_p0) {
    (adreno_coresight_stop)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_adreno_fence_trace_array_init(struct kgsl_device * __kf_p0) {
    (adreno_fence_trace_array_init)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_adreno_get_gpu_halt(struct adreno_device * __kf_p0) {
    (adreno_get_gpu_halt)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_getproperty_compat(struct kgsl_device * __kf_p0, struct kgsl_device_getproperty * __kf_p1) {
    return (adreno_getproperty_compat)(__kf_p0, __kf_p1);
}

unsigned int __kabi_wrap_msm_kgsl_adreno_gpu_fault(struct adreno_device * __kf_p0) {
    return (adreno_gpu_fault)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_is_a5xx(struct adreno_device * __kf_p0) {
    return (adreno_is_a5xx)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_is_a630(struct adreno_device * __kf_p0) {
    return (adreno_is_a630)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_is_a650(struct adreno_device * __kf_p0) {
    return (adreno_is_a650)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_is_a6xx(struct adreno_device * __kf_p0) {
    return (adreno_is_a6xx)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_is_gen7(struct adreno_device * __kf_p0) {
    return (adreno_is_gen7)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_is_gen7_14_0_family(struct adreno_device * __kf_p0) {
    return (adreno_is_gen7_14_0_family)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_is_gen7_9_x(struct adreno_device * __kf_p0) {
    return (adreno_is_gen7_9_x)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_is_gen8(struct adreno_device * __kf_p0) {
    return (adreno_is_gen8)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_adreno_llcc_slice_deactivate(struct adreno_device * __kf_p0) {
    (adreno_llcc_slice_deactivate)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_perfcounter_kernel_get(struct adreno_device * __kf_p0, int __kf_p1, int __kf_p2, u32 * __kf_p3, u32 * __kf_p4) {
    return (adreno_perfcounter_kernel_get)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_msm_kgsl_adreno_put_gpu_halt(struct adreno_device * __kf_p0) {
    (adreno_put_gpu_halt)(__kf_p0);
}

bool __kabi_wrap_msm_kgsl_adreno_rb_empty(struct adreno_ringbuffer * __kf_p0) {
    return (adreno_rb_empty)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_adreno_readreg(struct adreno_device * __kf_p0, enum adreno_regs __kf_p1, unsigned int * __kf_p2) {
    (adreno_readreg)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_msm_kgsl_adreno_scheduler_fault(struct adreno_device * __kf_p0, u32 __kf_p1) {
    (adreno_scheduler_fault)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_adreno_scheduler_queue(struct adreno_device * __kf_p0) {
    (adreno_scheduler_queue)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_setproperty_compat(struct kgsl_device_private * __kf_p0, unsigned int __kf_p1, void * __kf_p2, unsigned int __kf_p3) {
    return (adreno_setproperty_compat)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

bool __kabi_wrap_msm_kgsl_adreno_support_64bit(struct adreno_device * __kf_p0) {
    return (adreno_support_64bit)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_adreno_writereg(struct adreno_device * __kf_p0, enum adreno_regs __kf_p1, unsigned int __kf_p2) {
    (adreno_writereg)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_msm_kgsl_atomic_dec_and_test(atomic_t * __kf_p0) {
    return (atomic_dec_and_test)(__kf_p0);
}

struct reset_control * __kabi_wrap_msm_kgsl_devm_reset_control_get(struct device * __kf_p0, const char * __kf_p1) {
    return (devm_reset_control_get)(__kf_p0, __kf_p1);
}

int __kabi_wrap_msm_kgsl_fls(unsigned int __kf_p0) {
    return (fls)(__kf_p0);
}

bool __kabi_wrap_msm_kgsl_is_power_of_2(unsigned long __kf_p0) {
    return (is_power_of_2)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_kgsl_check_context_state(struct kgsl_context * __kf_p0) {
    return (kgsl_check_context_state)(__kf_p0);
}

void * __kabi_wrap_msm_kgsl_kgsl_gpuaddr_to_vaddr(struct kgsl_memdesc * __kf_p0, uint64_t __kf_p1) {
    return (kgsl_gpuaddr_to_vaddr)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_kgsl_mmu_clear_fsr(struct kgsl_mmu * __kf_p0) {
    (kgsl_mmu_clear_fsr)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_kgsl_mmu_set_feature(struct kgsl_device * __kf_p0, enum kgsl_mmu_feature __kf_p1) {
    (kgsl_mmu_set_feature)(__kf_p0, __kf_p1);
}

struct device_node * __kabi_wrap_msm_kgsl_of_find_matching_node(struct device_node * __kf_p0, const struct of_device_id * __kf_p1) {
    return (of_find_matching_node)(__kf_p0, __kf_p1);
}

struct device_node * __kabi_wrap_msm_kgsl_of_node_get(struct device_node * __kf_p0) {
    return (of_node_get)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_task_nice(const struct task_struct * __kf_p0) {
    return (task_nice)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t20_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t20_trace_gpu_frequency(u32 __kf_p0, u32 __kf_p1) {
    (trace_gpu_frequency)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t20_trace_kgsl_active_count(struct kgsl_device * __kf_p0, unsigned long __kf_p1) {
    (trace_kgsl_active_count)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t20_trace_kgsl_buslevel(struct kgsl_device * __kf_p0, u32 __kf_p1, u32 __kf_p2, u32 __kf_p3) {
    (trace_kgsl_buslevel)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_msm_kgsl_t20_trace_kgsl_constraint(struct kgsl_device * __kf_p0, unsigned int __kf_p1, unsigned int __kf_p2, unsigned int __kf_p3) {
    (trace_kgsl_constraint)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_msm_kgsl_t20_trace_kgsl_gpu_frequency(unsigned int __kf_p0, unsigned int __kf_p1) {
    (trace_kgsl_gpu_frequency)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t20_trace_kgsl_pwrlevel(struct kgsl_device * __kf_p0, unsigned int __kf_p1, unsigned int __kf_p2, unsigned int __kf_p3, unsigned int __kf_p4) {
    (trace_kgsl_pwrlevel)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_msm_kgsl_t20_trace_kgsl_user_pwrlevel_constraint(struct kgsl_device * __kf_p0, unsigned int __kf_p1, unsigned int __kf_p2, unsigned int __kf_p3) {
    (trace_kgsl_user_pwrlevel_constraint)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_asm_msm_kgsl_adreno_74(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno.c\"; .popsection; .long 14472b - .; .short 709; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_75(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno.c\"; .popsection; .long 14472b - .; .short 1472; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_76(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno.c\"; .popsection; .long 14472b - .; .short 1905; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_77(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno.c\"; .popsection; .long 14472b - .; .short 1927; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_78(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno.c\"; .popsection; .long 14472b - .; .short 1931; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_79(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno.c\"; .popsection; .long 14472b - .; .short 2063; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_80(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno.c\"; .popsection; .long 14472b - .; .short 2846; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_81(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno.c\"; .popsection; .long 14472b - .; .short 2954; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_82(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno.c\"; .popsection; .long 14472b - .; .short 3191; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_83(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno.c\"; .popsection; .long 14472b - .; .short 3361; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_84(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno.c\"; .popsection; .long 14472b - .; .short 3574; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU adreno | 48 static-inline wrappers | 11 asm helpers | tracepoints=false */
