/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_eva::cvp_hfi */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/arch/arm64/include/asm/memory.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/coresight-stm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/devfreq.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/io.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/iommu.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/iopoll.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/regulator/consumer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/platform_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/soc/qcom/llcc-qcom.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/firmware/qcom/qcom_scm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/soc/qcom/smem.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/dma-mapping.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/reset.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/hfi_packetization.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/msm_cvp_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/cvp_core_hfi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/cvp_hfi_helper.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/cvp_hfi_io.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/msm_cvp_dsp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/msm_cvp_clocks.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/vm/cvp_vm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/cvp_dump.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/msm_cvp_events.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/cvp_presil.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/msm_cvp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/clk/qcom.h"

void __kabi_wrap_msm_eva_add_hfi_queue_to_va_md_list(void * __kf_p0) {
    (add_hfi_queue_to_va_md_list)(__kf_p0);
}

void __kabi_wrap_msm_eva_add_queue_header_to_va_md_list(void * __kf_p0) {
    (add_queue_header_to_va_md_list)(__kf_p0);
}

void __kabi_wrap_msm_eva_add_va_node_to_list(enum cvp_dump_type __kf_p0, void * __kf_p1, u32 __kf_p2, const char * __kf_p3, bool __kf_p4) {
    (add_va_node_to_list)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

bool __kabi_wrap_msm_eva_cpu_possible(unsigned int __kf_p0) {
    return (cpu_possible)(__kf_p0);
}

void __kabi_wrap_msm_eva_cvp_free_va_md_list(void) {
    (cvp_free_va_md_list)();
}

void __kabi_wrap_msm_eva_cvp_register_va_md_region(void) {
    (cvp_register_va_md_region)();
}

int __kabi_wrap_msm_eva_dev_pm_qos_request_active(struct dev_pm_qos_request * __kf_p0) {
    return (dev_pm_qos_request_active)(__kf_p0);
}

struct reset_control * __kabi_wrap_msm_eva_devm_reset_control_get(struct device * __kf_p0, const char * __kf_p1) {
    return (devm_reset_control_get)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_msm_eva_dma_alloc_coherent(struct device * __kf_p0, size_t __kf_p1, dma_addr_t * __kf_p2, gfp_t __kf_p3) {
    return (dma_alloc_coherent)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_msm_eva_dma_free_coherent(struct device * __kf_p0, size_t __kf_p1, void * __kf_p2, dma_addr_t __kf_p3) {
    (dma_free_coherent)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_msm_eva_dma_mapping_error(struct device * __kf_p0, dma_addr_t __kf_p1) {
    return (dma_mapping_error)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_eva_idr_preload_end(void) {
    (idr_preload_end)();
}

void __kabi_wrap_msm_eva_msm_cvp_res_handle_fatal_hw_error(struct msm_cvp_platform_resources * __kf_p0, bool __kf_p1) {
    (msm_cvp_res_handle_fatal_hw_error)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_msm_eva_phys_to_virt(phys_addr_t __kf_p0) {
    return (phys_to_virt)(__kf_p0);
}

bool __kabi_wrap_msm_eva_queue_delayed_work(struct workqueue_struct * __kf_p0, struct delayed_work * __kf_p1, unsigned long __kf_p2) {
    return (queue_delayed_work)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_msm_eva_queue_work(struct workqueue_struct * __kf_p0, struct work_struct * __kf_p1) {
    return (queue_work)(__kf_p0, __kf_p1);
}

u32 __kabi_wrap_msm_eva_readl_relaxed(const volatile void * __kf_p0) {
    return (readl_relaxed)(__kf_p0);
}

struct reset_control * __kabi_wrap_msm_eva_reset_control_get_exclusive_released(struct device * __kf_p0, const char * __kf_p1) {
    return (reset_control_get_exclusive_released)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_eva_writel_relaxed(u32 __kf_p0, volatile void * __kf_p1) {
    (writel_relaxed)(__kf_p0, __kf_p1);
}

dma_addr_t __kabi_wrap_msm_eva_t10_dma_map_single_attrs(struct device * __kf_p0, void * __kf_p1, size_t __kf_p2, enum dma_data_direction __kf_p3, unsigned long __kf_p4) {
    return (dma_map_single_attrs)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_msm_eva_t10_trace_tracing_eva_frame_from_fw(char * __kf_p0) {
    (trace_tracing_eva_frame_from_fw)(__kf_p0);
}

void __kabi_wrap_msm_eva_t10_trace_tracing_eva_frame_from_sw(u64 __kf_p0, const char * __kf_p1, u32 __kf_p2, u32 __kf_p3, u32 __kf_p4, u32 __kf_p5, u64 __kf_p6) {
    (trace_tracing_eva_frame_from_sw)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

void __kabi_wrap_msm_eva_t10_trace_tracing_mark_write(int __kf_p0, const char * __kf_p1, bool __kf_p2) {
    (trace_tracing_mark_write)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_asm_msm_eva_cvp_hfi_76(unsigned long long *__kf_out0) {
    unsigned long long __kf_v0;
    __asm__ volatile("mrs %0, cntvct_el0" : "=r"(__kf_v0) :  : );
    *__kf_out0 = __kf_v0;
}

void __kabi_asm_msm_eva_cvp_hfi_77(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm/eva/cvp_hfi.c\"; .popsection; .long 14472b - .; .short 3769; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_eva_cvp_hfi_78(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm/eva/cvp_hfi.c\"; .popsection; .long 14472b - .; .short 3886; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_eva_cvp_hfi_79(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm/eva/cvp_hfi.c\"; .popsection; .long 14472b - .; .short 4126; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU cvp_hfi | 23 static-inline wrappers | 4 asm helpers | tracepoints=false */
