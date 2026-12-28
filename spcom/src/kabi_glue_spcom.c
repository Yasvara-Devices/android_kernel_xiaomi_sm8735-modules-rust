/* Auto-generated per-TU Layer-2 Kernel ABI C glue: spcom::spcom */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/kernel.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/cdev.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/poll.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/platform_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/dma-buf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/rpmsg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/spu-kernel/include/uapi/linux/spcom.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/remoteproc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/ipc_logging.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"

void __kabi_wrap_spcom_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

bool __kabi_wrap_spcom_IS_ERR_OR_NULL(const void * __kf_p0) {
    return (IS_ERR_OR_NULL)(__kf_p0);
}

__u32 __kabi_wrap_spcom___be32_to_cpup(const __be32 * __kf_p0) {
    return (__be32_to_cpup)(__kf_p0);
}

void __kabi_wrap_spcom___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_spcom___uaccess_mask_ptr(const void * __kf_p0) {
    return (__uaccess_mask_ptr)(__kf_p0);
}

void * __kabi_wrap_spcom__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_spcom_access_ok(const void * __kf_p0, unsigned long __kf_p1) {
    return (access_ok)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_spcom_atomic_dec_and_test(atomic_t * __kf_p0) {
    return (atomic_dec_and_test)(__kf_p0);
}

void __kabi_wrap_spcom_atomic_inc(atomic_t * __kf_p0) {
    (atomic_inc)(__kf_p0);
}

int __kabi_wrap_spcom_atomic_read(const atomic_t * __kf_p0) {
    return (atomic_read)(__kf_p0);
}

void __kabi_wrap_spcom_atomic_set(atomic_t * __kf_p0, int __kf_p1) {
    (atomic_set)(__kf_p0, __kf_p1);
}

unsigned long __kabi_wrap_spcom_copy_from_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_from_user)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_spcom_copy_to_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_to_user)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_spcom_dev_get_drvdata(const struct device * __kf_p0) {
    return (dev_get_drvdata)(__kf_p0);
}

void __kabi_wrap_spcom_dev_set_drvdata(struct device * __kf_p0, void * __kf_p1) {
    (dev_set_drvdata)(__kf_p0, __kf_p1);
}

struct task_struct * __kabi_wrap_spcom_get_current(void) {
    return (get_current)();
}

void __kabi_wrap_spcom_list_add(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add)(__kf_p0, __kf_p1);
}

void __kabi_wrap_spcom_list_del(struct list_head * __kf_p0) {
    (list_del)(__kf_p0);
}

int __kabi_wrap_spcom_list_empty(const struct list_head * __kf_p0) {
    return (list_empty)(__kf_p0);
}

bool __kabi_wrap_spcom_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

void __kabi_wrap_spcom_might_fault(void) {
    (might_fault)();
}

unsigned long __kabi_wrap_spcom_msecs_to_jiffies(const unsigned int __kf_p0) {
    return (msecs_to_jiffies)(__kf_p0);
}

int __kabi_wrap_spcom_of_property_count_strings(const struct device_node * __kf_p0, const char * __kf_p1) {
    return (of_property_count_strings)(__kf_p0, __kf_p1);
}

int __kabi_wrap_spcom_of_property_read_string_index(const struct device_node * __kf_p0, const char * __kf_p1, int __kf_p2, const char ** __kf_p3) {
    return (of_property_read_string_index)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_spcom_reinit_completion(struct completion * __kf_p0) {
    (reinit_completion)(__kf_p0);
}

bool __kabi_wrap_spcom_schedule_work(struct work_struct * __kf_p0) {
    return (schedule_work)(__kf_p0);
}

void __kabi_wrap_spcom_spin_unlock_irqrestore(spinlock_t * __kf_p0, unsigned long __kf_p1) {
    (spin_unlock_irqrestore)(__kf_p0, __kf_p1);
}

raw_spinlock_t * __kabi_wrap_spcom_spinlock_check(spinlock_t * __kf_p0) {
    return (spinlock_check)(__kf_p0);
}

bool __kabi_wrap_spcom_uaccess_ttbr0_disable(void) {
    return (uaccess_ttbr0_disable)();
}

bool __kabi_wrap_spcom_uaccess_ttbr0_enable(void) {
    return (uaccess_ttbr0_enable)();
}

void __kabi_wrap_spcom_t0_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

int __kabi_asm_goto_spcom_spcom_1(int __kf_in0, void * __kf_in1) {
    __asm__ volatile goto("1:\tsttr\t%w0, [%1]\n2:\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" :  : "rZ"(__kf_in0), "r"(__kf_in1) :  : __kf_lbl0);
    return 0;
__kf_lbl0:
    return 1;
}

int __kabi_asm_goto_spcom_spcom_2(int __kf_in0, void * __kf_in1) {
    __asm__ volatile goto("1:\tsttr\t%w0, [%1]\n2:\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" :  : "rZ"(__kf_in0), "r"(__kf_in1) :  : __kf_lbl0);
    return 0;
__kf_lbl0:
    return 1;
}

int __kabi_asm_goto_spcom_spcom_3(unsigned int __kf_in0, void * __kf_in1) {
    __asm__ volatile goto("1:\tsttr\t%w0, [%1]\n2:\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" :  : "rZ"(__kf_in0), "r"(__kf_in1) :  : __kf_lbl0);
    return 0;
__kf_lbl0:
    return 1;
}

int __kabi_asm_goto_spcom_spcom_4(unsigned int __kf_in0, void * __kf_in1) {
    __asm__ volatile goto("1:\tsttr\t%w0, [%1]\n2:\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" :  : "rZ"(__kf_in0), "r"(__kf_in1) :  : __kf_lbl0);
    return 0;
__kf_lbl0:
    return 1;
}

/* TU spcom | 31 static-inline wrappers | 4 asm helpers | tracepoints=false */
