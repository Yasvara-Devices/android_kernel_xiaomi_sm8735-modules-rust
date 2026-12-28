/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_eva::msm_cvp_buf */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pid.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/fdtable.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/dma-buf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/msm_cvp_common.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/msm_cvp_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/msm_cvp_dsp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/eva_shared_def.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/cvp_presil.h"

bool __kabi_wrap_msm_eva_atomic_dec_and_test(atomic_t * __kf_p0) {
    return (atomic_dec_and_test)(__kf_p0);
}

void __kabi_wrap_msm_eva_clear_bit(long __kf_p0, volatile unsigned long * __kf_p1) {
    (clear_bit)(__kf_p0, __kf_p1);
}

unsigned long __kabi_wrap_msm_eva_find_first_zero_bit(const unsigned long * __kf_p0, unsigned long __kf_p1) {
    return (find_first_zero_bit)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_eva_iosys_map_set_vaddr(struct iosys_map * __kf_p0, void * __kf_p1) {
    (iosys_map_set_vaddr)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_eva_is_params_pkt(int __kf_p0) {
    return (is_params_pkt)(__kf_p0);
}

void __kabi_wrap_msm_eva_rcu_read_lock(void) {
    (rcu_read_lock)();
}

int __kabi_wrap_msm_eva_rcu_read_lock_held(void) {
    return (rcu_read_lock_held)();
}

void __kabi_wrap_msm_eva_rcu_read_unlock(void) {
    (rcu_read_unlock)();
}

void __kabi_wrap_msm_eva_set_bit(long __kf_p0, volatile unsigned long * __kf_p1) {
    (set_bit)(__kf_p0, __kf_p1);
}

int __kabi_asm_goto_msm_eva_msm_cvp_buf_82(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_buf_83(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_buf_84(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_buf_85(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

/* TU msm_cvp_buf | 9 static-inline wrappers | 4 asm helpers | tracepoints=false */
