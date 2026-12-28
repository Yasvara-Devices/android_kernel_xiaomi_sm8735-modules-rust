/* Auto-generated per-TU Layer-2 Kernel ABI C glue: smcinvoke_dlkm::smci */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/file.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/dma-buf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/mem-buf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/freezer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/cdev.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/anon_inodes.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/miscdevice.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/platform_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/qseecom_kernel.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/linux/misc/qseecom_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/include/linux/IClientEnv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/smcinvoke/si_core_xts/smci_impl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/firmware/qcom/si_core_xts.h"

void __kabi_wrap_smcinvoke_dlkm_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

void * __kabi_wrap_smcinvoke_dlkm___uaccess_mask_ptr(const void * __kf_p0) {
    return (__uaccess_mask_ptr)(__kf_p0);
}

int __kabi_wrap_smcinvoke_dlkm_access_ok(const void * __kf_p0, unsigned long __kf_p1) {
    return (access_ok)(__kf_p0, __kf_p1);
}

unsigned long __kabi_wrap_smcinvoke_dlkm_copy_from_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_from_user)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_smcinvoke_dlkm_copy_to_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_to_user)(__kf_p0, __kf_p1, __kf_p2);
}

struct task_struct * __kabi_wrap_smcinvoke_dlkm_get_current(void) {
    return (get_current)();
}

void __kabi_wrap_smcinvoke_dlkm_get_dma_buf(struct dma_buf * __kf_p0) {
    (get_dma_buf)(__kf_p0);
}

void __kabi_wrap_smcinvoke_dlkm_kref_get(struct kref * __kf_p0) {
    (kref_get)(__kf_p0);
}

int __kabi_wrap_smcinvoke_dlkm_kref_get_unless_zero(struct kref * __kf_p0) {
    return (kref_get_unless_zero)(__kf_p0);
}

void __kabi_wrap_smcinvoke_dlkm_kref_init(struct kref * __kf_p0) {
    (kref_init)(__kf_p0);
}

int __kabi_wrap_smcinvoke_dlkm_kref_put(struct kref * __kf_p0, void (*__kf_p1)(struct kref *)) {
    return (kref_put)(__kf_p0, __kf_p1);
}

unsigned int __kabi_wrap_smcinvoke_dlkm_kref_read(const struct kref * __kf_p0) {
    return (kref_read)(__kf_p0);
}

void __kabi_wrap_smcinvoke_dlkm_list_add(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add)(__kf_p0, __kf_p1);
}

void __kabi_wrap_smcinvoke_dlkm_list_del_init(struct list_head * __kf_p0) {
    (list_del_init)(__kf_p0);
}

int __kabi_wrap_smcinvoke_dlkm_list_is_head(const struct list_head * __kf_p0, const struct list_head * __kf_p1) {
    return (list_is_head)(__kf_p0, __kf_p1);
}

void __kabi_wrap_smcinvoke_dlkm_might_fault(void) {
    (might_fault)();
}

int __kabi_wrap_smcinvoke_dlkm_signal_pending(struct task_struct * __kf_p0) {
    return (signal_pending)(__kf_p0);
}

int __kabi_wrap_smcinvoke_dlkm_size_of_arg(struct si_arg *__kf_p0) {
    return (size_of_arg)(__kf_p0);
}

enum si_object_type __kabi_wrap_smcinvoke_dlkm_typeof_si_object(struct si_object * __kf_p0) {
    return (typeof_si_object)(__kf_p0);
}

bool __kabi_wrap_smcinvoke_dlkm_uaccess_ttbr0_disable(void) {
    return (uaccess_ttbr0_disable)();
}

bool __kabi_wrap_smcinvoke_dlkm_uaccess_ttbr0_enable(void) {
    return (uaccess_ttbr0_enable)();
}

void __kabi_wrap_smcinvoke_dlkm_t2_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

int __kabi_asm_goto_smcinvoke_dlkm_smci_1(unsigned int __kf_in0, void * __kf_in1) {
    __asm__ volatile goto("1:\tsttr\t%w0, [%1]\n2:\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" :  : "rZ"(__kf_in0), "r"(__kf_in1) :  : __kf_lbl0);
    return 0;
__kf_lbl0:
    return 1;
}

/* TU smci | 22 static-inline wrappers | 1 asm helpers | tracepoints=false */
