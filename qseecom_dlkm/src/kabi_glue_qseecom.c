/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qseecom_dlkm::qseecom */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/kernel.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/slab.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/reboot.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/platform_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/cdev.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/io.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/dma-buf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/uapi/linux/msm_ion.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/clk.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/firmware.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/freezer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/regulator/consumer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/soc/qcom/qseecom_scm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/dma-map-ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/cma.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_platform.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/interconnect.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_reserved_mem.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/qtee_shmbridge.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/mem-buf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/include/uapi/linux/qseecom_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/qseecom/ice.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/qseecom_kernel.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/linux/misc/qseecom_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/linux/misc/qseecomi.h"

void __kabi_wrap_qseecom_dlkm_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

bool __kabi_wrap_qseecom_dlkm_IS_ERR_OR_NULL(const void * __kf_p0) {
    return (IS_ERR_OR_NULL)(__kf_p0);
}

void __kabi_wrap_qseecom_dlkm___init_work(struct work_struct * __kf_p0, int __kf_p1) {
    (__init_work)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_qseecom_dlkm___uaccess_mask_ptr(const void * __kf_p0) {
    return (__uaccess_mask_ptr)(__kf_p0);
}

void * __kabi_wrap_qseecom_dlkm__kmalloc_array_noprof(size_t __kf_p0, size_t __kf_p1, gfp_t __kf_p2, kmalloc_token_t __kf_p3) {
    return (_kmalloc_array_noprof)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void * __kabi_wrap_qseecom_dlkm__kmalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kmalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_qseecom_dlkm__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qseecom_dlkm_access_ok(const void * __kf_p0, unsigned long __kf_p1) {
    return (access_ok)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qseecom_dlkm_atomic_dec(atomic_t * __kf_p0) {
    (atomic_dec)(__kf_p0);
}

int __kabi_wrap_qseecom_dlkm_atomic_dec_if_positive(atomic_t * __kf_p0) {
    return (atomic_dec_if_positive)(__kf_p0);
}

void __kabi_wrap_qseecom_dlkm_atomic_inc(atomic_t * __kf_p0) {
    (atomic_inc)(__kf_p0);
}

int __kabi_wrap_qseecom_dlkm_atomic_read(const atomic_t * __kf_p0) {
    return (atomic_read)(__kf_p0);
}

void __kabi_wrap_qseecom_dlkm_atomic_set(atomic_t * __kf_p0, int __kf_p1) {
    (atomic_set)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qseecom_dlkm_clk_disable_unprepare(struct clk * __kf_p0) {
    (clk_disable_unprepare)(__kf_p0);
}

int __kabi_wrap_qseecom_dlkm_clk_prepare_enable(struct clk * __kf_p0) {
    return (clk_prepare_enable)(__kf_p0);
}

unsigned long __kabi_wrap_qseecom_dlkm_copy_from_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_from_user)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_qseecom_dlkm_copy_to_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_to_user)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_qseecom_dlkm_devm_kzalloc(struct device * __kf_p0, size_t __kf_p1, gfp_t __kf_p2) {
    return (devm_kzalloc)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_qseecom_dlkm_dma_alloc_coherent(struct device * __kf_p0, size_t __kf_p1, dma_addr_t * __kf_p2, gfp_t __kf_p3) {
    return (dma_alloc_coherent)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qseecom_dlkm_dma_free_coherent(struct device * __kf_p0, size_t __kf_p1, void * __kf_p2, dma_addr_t __kf_p3) {
    (dma_free_coherent)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qseecom_dlkm_dma_set_max_seg_size(struct device * __kf_p0, unsigned int __kf_p1) {
    (dma_set_max_seg_size)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qseecom_dlkm_list_add_tail(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add_tail)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qseecom_dlkm_list_del(struct list_head * __kf_p0) {
    (list_del)(__kf_p0);
}

int __kabi_wrap_qseecom_dlkm_list_empty(const struct list_head * __kf_p0) {
    return (list_empty)(__kf_p0);
}

int __kabi_wrap_qseecom_dlkm_list_is_head(const struct list_head * __kf_p0, const struct list_head * __kf_p1) {
    return (list_is_head)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qseecom_dlkm_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

void __kabi_wrap_qseecom_dlkm_might_fault(void) {
    (might_fault)();
}

unsigned long __kabi_wrap_qseecom_dlkm_msecs_to_jiffies(const unsigned int __kf_p0) {
    return (msecs_to_jiffies)(__kf_p0);
}

struct device_node * __kabi_wrap_qseecom_dlkm_of_parse_phandle(const struct device_node * __kf_p0, const char * __kf_p1, int __kf_p2) {
    return (of_parse_phandle)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qseecom_dlkm_of_property_read_u32(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2) {
    return (of_property_read_u32)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qseecom_dlkm_of_property_read_u32_array(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2, size_t __kf_p3) {
    return (of_property_read_u32_array)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qseecom_dlkm_qcom_ice_set_fde_flag(int __kf_p0) {
    (qcom_ice_set_fde_flag)(__kf_p0);
}

int __kabi_wrap_qseecom_dlkm_qcom_ice_setup_ice_hw(const char * __kf_p0, int __kf_p1) {
    return (qcom_ice_setup_ice_hw)(__kf_p0, __kf_p1);
}

resource_size_t __kabi_wrap_qseecom_dlkm_resource_size(const struct resource * __kf_p0) {
    return (resource_size)(__kf_p0);
}

bool __kabi_wrap_qseecom_dlkm_schedule_work(struct work_struct * __kf_p0) {
    return (schedule_work)(__kf_p0);
}

struct scatterlist * __kabi_wrap_qseecom_dlkm_sg_next(struct scatterlist * __kf_p0) {
    return (sg_next)(__kf_p0);
}

dma_addr_t __kabi_wrap_qseecom_dlkm_sg_phys(struct scatterlist * __kf_p0) {
    return (sg_phys)(__kf_p0);
}

void __kabi_wrap_qseecom_dlkm_sigfillset(sigset_t * __kf_p0) {
    (sigfillset)(__kf_p0);
}

void __kabi_wrap_qseecom_dlkm_spin_unlock_irqrestore(spinlock_t * __kf_p0, unsigned long __kf_p1) {
    (spin_unlock_irqrestore)(__kf_p0, __kf_p1);
}

raw_spinlock_t * __kabi_wrap_qseecom_dlkm_spinlock_check(spinlock_t * __kf_p0) {
    return (spinlock_check)(__kf_p0);
}

bool __kabi_wrap_qseecom_dlkm_uaccess_ttbr0_disable(void) {
    return (uaccess_ttbr0_disable)();
}

bool __kabi_wrap_qseecom_dlkm_uaccess_ttbr0_enable(void) {
    return (uaccess_ttbr0_enable)();
}

phys_addr_t __kabi_wrap_qseecom_dlkm_virt_to_phys(const volatile void * __kf_p0) {
    return (virt_to_phys)(__kf_p0);
}

int __kabi_asm_goto_qseecom_dlkm_qseecom_1(unsigned int __kf_in0, void * __kf_in1) {
    __asm__ volatile goto("1:\tsttr\t%w0, [%1]\n2:\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" :  : "rZ"(__kf_in0), "r"(__kf_in1) :  : __kf_lbl0);
    return 0;
__kf_lbl0:
    return 1;
}

/* TU qseecom | 43 static-inline wrappers | 1 asm helpers | tracepoints=false */
